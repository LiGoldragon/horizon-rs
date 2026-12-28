//! The session of the system user that owns a node's media center.

use std::collections::BTreeMap;

use super::home::{HomeLocating, HomePathValidating};
use super::names::Named;
use super::{Error, NodeDefinitions};
use crate::{HomeRoot, HorizonConfiguration, MediaCenter, MediaCenterView, NodeCapability, Users};

pub(crate) trait MediaCentersProjecting {
    fn media_centers(
        &self,
        nodes: &NodeDefinitions,
        users: &Users,
        home_root: Option<&HomeRoot>,
    ) -> Result<BTreeMap<String, MediaCenterView>, Error>;
}

impl MediaCentersProjecting for HorizonConfiguration {
    fn media_centers(
        &self,
        nodes: &NodeDefinitions,
        users: &Users,
        home_root: Option<&HomeRoot>,
    ) -> Result<BTreeMap<String, MediaCenterView>, Error> {
        let mut centers = BTreeMap::new();
        let directory = self
            .media_center_configuration_option
            .as_ref()
            .map(|settings| {
                settings.media_directory.0.relative_path().ok_or_else(|| {
                    Error::InvalidMediaDirectory(settings.media_directory.0.0.clone())
                })
            })
            .transpose()?;
        for (name, node) in nodes {
            let mut policies =
                node.capabilities
                    .0
                    .iter()
                    .filter_map(|capability| match capability {
                        NodeCapability::MediaCenter(policy) => Some(policy),
                        _ => None,
                    });
            let Some(policy) = policies.next() else {
                continue;
            };
            if policies.next().is_some() {
                return Err(Error::DuplicateMediaCenter { node: name.clone() });
            }
            let (Some(settings), Some(home_root), Some(directory)) = (
                self.media_center_configuration_option.as_ref(),
                home_root,
                directory,
            ) else {
                return Err(Error::UnconfiguredMediaCenter { node: name.clone() });
            };
            let user = &settings.user_name;
            if users.0.iter().any(|account| account.user_name == *user) {
                return Err(Error::MediaCenterUserCollision(user.0.clone()));
            }
            let home = home_root.home_of(user)?;
            let terminal = match policy {
                MediaCenter::Resident => settings.resident_terminal.0,
                MediaCenter::Auxiliary => settings.auxiliary_terminal.0,
            };
            centers.insert(
                name.clone(),
                MediaCenterView {
                    startup: policy.name().to_owned(),
                    user_name: user.0.clone(),
                    terminal,
                    home: home.display().to_string(),
                    media_directory: home.join(directory).display().to_string(),
                },
            );
        }
        Ok(centers)
    }
}
