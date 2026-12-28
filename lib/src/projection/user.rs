//! A cluster user seen from one node.

use std::collections::BTreeMap;

use super::names::{MagnitudeName, MagnitudeRanking, Named};
use super::{Error, home::HomeLocating};
use crate::*;

/// The node a Horizon is projected for, as far as a user projection cares.
pub(crate) struct Viewpoint<'a> {
    /// The viewpoint node's name.
    pub node: &'a str,
    /// The cluster's first public domain, which addresses users.
    pub public_domain: &'a str,
    /// Whether the viewpoint node behaves as the cluster centre.
    pub center: bool,
    /// The viewpoint node's size, which caps every user's size.
    pub size: &'a str,
    pub home_root: Option<&'a HomeRoot>,
}

/// A user's entry for one node, as the names a projection carries.
pub(crate) trait UserPubKeyNaming {
    /// The entry's capabilities, by variant name.
    fn capability_names(&self) -> Vec<String>;

    /// The entry's capabilities, one boolean each.
    fn enabled_capabilities(&self) -> EnabledUserCapabilities;
}

impl UserPubKeyNaming for UserPubKey {
    fn capability_names(&self) -> Vec<String> {
        self.user_capability_vector
            .iter()
            .map(|capability| capability.name().to_owned())
            .collect()
    }

    fn enabled_capabilities(&self) -> EnabledUserCapabilities {
        let has = |wanted: UserCapability| self.user_capability_vector.contains(&wanted);
        EnabledUserCapabilities {
            agent_stack: has(UserCapability::AgentStack),
            codex_candidate: has(UserCapability::CodexCandidate),
            stable_codex: has(UserCapability::StableCodex),
            nexus_development: has(UserCapability::NexusDevelopment),
            usage_beat: has(UserCapability::UsageBeat),
        }
    }
}

/// A usage beat is authored once per user, on a key that also enables AgentStack.
pub(crate) trait UsageBeatsValidating {
    fn validate_usage_beats(&self) -> Result<(), Error>;
}

impl UsageBeatsValidating for [UserDefinition] {
    fn validate_usage_beats(&self) -> Result<(), Error> {
        let mut usage_nodes = BTreeMap::new();
        for user in self {
            let user_name = user.user_name.0.as_str();
            for key in &user.user_pub_key_vector {
                let capabilities = &key.user_capability_vector;
                if !capabilities.contains(&UserCapability::UsageBeat) {
                    continue;
                }
                let node = key.node_name.0.as_str();
                if !capabilities.contains(&UserCapability::AgentStack) {
                    return Err(Error::UsageBeatWithoutAgentStack {
                        user: user_name.to_owned(),
                        node: node.to_owned(),
                    });
                }
                let first = *usage_nodes.entry(user_name).or_insert(node);
                if first != node {
                    return Err(Error::UsageBeatMultipleNodes {
                        user: user_name.to_owned(),
                        first: first.to_owned(),
                        second: node.to_owned(),
                    });
                }
            }
        }
        Ok(())
    }
}

/// An authored user seen from one node of the cluster.
pub(crate) trait UserProjection {
    fn project_from(&self, trust: Magnitude, viewpoint: &Viewpoint<'_>) -> Result<User, Error>;
}

impl UserProjection for UserDefinition {
    fn project_from(&self, trust: Magnitude, viewpoint: &Viewpoint<'_>) -> Result<User, Error> {
        let viewpoint_key = self
            .user_pub_key_vector
            .iter()
            .find(|key| key.node_name.0 == viewpoint.node);
        let is_code_dev = matches!(self.user_role, UserRole::Code | UserRole::Unlimited);
        let is_multimedia_dev =
            matches!(self.user_role, UserRole::Multimedia | UserRole::Unlimited);
        let is_max_trusted = matches!(trust, Magnitude::Max);
        let mut extra_groups = vec!["audio".to_owned()];
        if matches!(trust, Magnitude::Medium | Magnitude::Large | Magnitude::Max) {
            extra_groups.push("video".to_owned());
        }
        if is_max_trusted {
            extra_groups.extend(
                [
                    "adbusers",
                    "nixdev",
                    "systemd-journal",
                    "dialout",
                    "plugdev",
                    "power",
                    "storage",
                    "libvirtd",
                ]
                .map(str::to_owned),
            );
        }
        let size = if self.magnitude.rank() <= viewpoint.size.magnitude_rank() {
            self.magnitude.name().to_owned()
        } else {
            viewpoint.size.to_owned()
        };
        let size_at_least = size.at_least();
        Ok(User {
            name: self.user_name.0.clone(),
            home: viewpoint
                .home_root
                .map(|root| root.home_of(&self.user_name))
                .transpose()?
                .map(|home| home.display().to_string()),
            synchronizations: self
                .synchronization_vector
                .iter()
                .map(|synchronization| SynchronizationView {
                    master: synchronization.master.0.0.clone(),
                    replica: synchronization.replica.0.0.clone(),
                    tree: synchronization.tree.0.clone(),
                })
                .collect(),
            microphone_volume_setters: self
                .microphone_volume_setters
                .0
                .iter()
                .map(|program| program.0.clone())
                .collect(),
            local_mounts: Vec::new(),
            role: self.user_role.name().into(),
            size,
            trust: trust.name().into(),
            keyboard: self.keyboard.name().into(),
            style: self.style.name().into(),
            github_id: Some(
                self.github_id_option
                    .as_ref()
                    .map(|identity| identity.0.clone())
                    .unwrap_or_else(|| self.user_name.0.clone()),
            ),
            fast_repeat: self.boolean_option,
            public_keys: self
                .user_pub_key_vector
                .iter()
                .map(|key| UserPubKeyView {
                    node: key.node_name.0.clone(),
                    ssh: key.ssh_pub_key.0.clone(),
                    keygrip: key.keygrip.0.clone(),
                    capabilities: key.capability_names(),
                })
                .collect(),
            editor: self
                .editor_option
                .as_ref()
                .map(|editor| editor.name().to_owned()),
            text_size: self
                .text_size_option
                .as_ref()
                .map(|size| size.name().to_owned()),
            has_public_key: viewpoint_key.is_some(),
            capabilities: viewpoint_key.map_or_else(Vec::new, UserPubKeyNaming::capability_names),
            has_enabled: viewpoint_key
                .map(UserPubKeyNaming::enabled_capabilities)
                .unwrap_or_default(),
            size_at_least,
            email_address: format!("{}@{}", self.user_name.0, viewpoint.public_domain),
            matrix_id: format!("@{}:{}", self.user_name.0, viewpoint.public_domain),
            git_signing_key: viewpoint_key.map(|key| format!("&{}", key.keygrip.0)),
            use_colemak: matches!(self.keyboard, Keyboard::Colemak),
            use_fast_repeat: self.boolean_option.unwrap_or(true),
            is_multimedia_dev,
            is_code_dev,
            preferred_editor: self
                .editor_option
                .as_ref()
                .map(Named::name)
                .unwrap_or(if is_code_dev { "Emacs" } else { "Codium" })
                .to_owned(),
            resolved_text_size: self
                .text_size_option
                .as_ref()
                .map(Named::name)
                .unwrap_or("Medium")
                .to_owned(),
            ssh_public_keys: self
                .user_pub_key_vector
                .iter()
                .map(|key| format!("ssh-ed25519 {}", key.ssh_pub_key.0))
                .collect(),
            ssh_public_key: viewpoint_key.map(|key| format!("ssh-ed25519 {}", key.ssh_pub_key.0)),
            extra_groups,
            enable_linger: is_max_trusted && viewpoint.center,
        })
    }
}
