//! Composing the authored catalogues and cluster, and projecting one node's Horizon.

use std::collections::{BTreeMap, BTreeSet};

use super::error::Error;
use super::node::{NodeCatalogue, NodeDefinitions, NodeGraph, NodeProjection};
use super::synchronization::SynchronizationsValidating;
use super::trust::TrustResolving;
use super::user::{UserProjection, Viewpoint};
use super::viewpoint::NodeDeriving;
use super::views::Projection;
use crate::*;

/// The cluster membership an authored definition actually resolves to.
#[derive(Clone, Debug)]
pub struct ResolvedCluster {
    pub name: String,
    pub nodes: NodeDefinitions,
    pub users_by_node: BTreeMap<String, Vec<User>>,
}

/// Combining the generic nodes, one cluster, and its selected hardware policy.
pub trait Composing {
    /// Combines the three explicit source documents and validates the
    /// membership seam before a consumer can receive the resulting
    /// single-file document.
    fn compose(
        self,
        cluster: ClusterDefinition,
        hardware_library: HardwareLibrary,
    ) -> Result<HorizonDefinition, Error>;
}

impl Composing for HorizonConfiguration {
    fn compose(
        self,
        cluster: ClusterDefinition,
        hardware_library: HardwareLibrary,
    ) -> Result<HorizonDefinition, Error> {
        let definition = HorizonDefinition {
            horizon_configuration: self,
            cluster_definition: cluster,
            hardware_library,
        };
        definition.resolve()?;
        Ok(definition)
    }
}

/// Resolving a Horizon definition's membership, and projecting the viewpoint
/// of one of its nodes.
pub trait Projecting {
    /// Resolves only explicitly selected generic names; catalogue presence
    /// does not imply cluster membership.
    fn resolve(&self) -> Result<ResolvedCluster, Error>;

    /// The whole Horizon as the named node sees it.
    fn project(&self, node: &str) -> Result<Horizon, Error>;
}

impl Projecting for HorizonDefinition {
    fn resolve(&self) -> Result<ResolvedCluster, Error> {
        self.hardware_library.validate_identities()?;
        let generic = self
            .horizon_configuration
            .generic_nodes
            .0
            .catalogue(Error::DuplicateGenericNode)?;
        let mut nodes = self
            .cluster_definition
            .cluster_nodes
            .0
            .catalogue(Error::DuplicateClusterNode)?;
        let mut selected = BTreeSet::new();
        for name in &self.cluster_definition.generic_node_names.0 {
            let name = name.0.clone();
            if !selected.insert(name.clone()) {
                return Err(Error::DuplicateGenericSelection(name));
            }
            let definition = generic
                .get(&name)
                .ok_or_else(|| Error::UnknownGenericNode(name.clone()))?;
            if nodes.insert(name.clone(), definition.clone()).is_some() {
                return Err(Error::NodeCollision(name));
            }
        }
        nodes.validate_headroom()?;
        nodes.validate_memory_ceiling()?;
        nodes.validate_battery_care()?;
        nodes.validate_media_center()?;
        let trust = &self.cluster_definition.cluster_trust;
        nodes.retain(|name, definition| {
            !matches!(
                trust.node_trust(name, &definition.second_magnitude),
                Magnitude::Zero
            )
        });
        nodes.validate_tailnet_controller()?;
        nodes.validate_router_usb_parent_power_on()?;
        nodes.validate_preferred_wired_internet()?;
        nodes.validate_machines()?;
        nodes.validate_battery_power_policies()?;
        let public_domain = self
            .horizon_configuration
            .domain_configuration
            .domain_name_vector
            .first()
            .map(|domain| domain.0.clone())
            .unwrap_or_else(|| format!("{}.criome.net", self.cluster_definition.cluster_name.0));
        let mut users_by_node = BTreeMap::new();
        for (name, definition) in &nodes {
            let mut node = definition.project_in(&nodes, &self.hardware_library)?;
            node.derive(
                &self.cluster_definition.cluster_name.0,
                &self.horizon_configuration.domain_configuration.string,
                trust.node_trust(name, &definition.second_magnitude),
            );
            let viewpoint = Viewpoint {
                node: name,
                public_domain: &public_domain,
                center: node.behaves_as.center,
                size: &node.size,
            };
            let users = self
                .cluster_definition
                .users
                .0
                .iter()
                .filter_map(|user| {
                    let granted = trust.user_trust(&user.user_name.0);
                    (!matches!(granted, Magnitude::Zero))
                        .then(|| user.project_from(granted, &viewpoint))
                })
                .collect::<Vec<User>>();
            users_by_node.insert(name.clone(), users);
        }
        self.cluster_definition
            .users
            .0
            .validate_synchronizations(&nodes, &users_by_node)?;
        Ok(ResolvedCluster {
            name: self.cluster_definition.cluster_name.0.clone(),
            nodes,
            users_by_node,
        })
    }

    fn project(&self, node: &str) -> Result<Horizon, Error> {
        let mut resolved = self.resolve()?;
        let trust = &self.cluster_definition.cluster_trust;
        let definition = resolved
            .nodes
            .get(node)
            .ok_or_else(|| Error::UnknownNode(node.to_owned()))?;
        let mut ex_nodes: BTreeMap<String, Node> = resolved
            .nodes
            .iter()
            .filter(|(name, _)| name.as_str() != node)
            .map(|(name, definition)| {
                Ok((
                    name.clone(),
                    definition.project_in(&resolved.nodes, &self.hardware_library)?,
                ))
            })
            .collect::<Result<_, Error>>()?;
        let mut projected_node = definition.project_in(&resolved.nodes, &self.hardware_library)?;
        let internal_suffix = self
            .horizon_configuration
            .domain_configuration
            .string
            .as_str();
        for (name, projected) in &mut ex_nodes {
            let peer = resolved.nodes.get(name).expect("resolved node exists");
            projected.derive(
                &resolved.name,
                internal_suffix,
                trust.node_trust(name, &peer.second_magnitude),
            );
        }
        projected_node.derive(
            &resolved.name,
            internal_suffix,
            trust.node_trust(node, &definition.second_magnitude),
        );
        let trusted_build_public_keys = std::iter::once(&projected_node)
            .chain(ex_nodes.values())
            .filter_map(|node| node.nix_public_key_line.clone())
            .collect::<Vec<String>>();
        let users = resolved
            .users_by_node
            .remove(node)
            .expect("resolved node has projected users");
        projected_node.fill_viewpoint(&ex_nodes, &users);
        Ok(Horizon {
            cluster: resolved.name,
            tailnet_base_domain: format!(
                "tailnet.{}.{}",
                self.cluster_definition.cluster_name.0, internal_suffix
            ),
            trusted_build_public_keys,
            node: projected_node,
            ex_nodes,
            users,
            domains: self
                .cluster_definition
                .domains
                .0
                .iter()
                .map(Projection::project)
                .collect(),
            trust: trust.project(),
            domain_configuration: DomainConfigurationView {
                internal_suffix: self
                    .horizon_configuration
                    .domain_configuration
                    .string
                    .clone(),
                public_cluster_domains: self
                    .horizon_configuration
                    .domain_configuration
                    .domain_name_vector
                    .iter()
                    .map(|domain| domain.0.clone())
                    .collect(),
            },
        })
    }
}
