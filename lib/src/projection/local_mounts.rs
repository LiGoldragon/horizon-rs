//! Project the local bind paths that follow a user's declared Home.

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

use super::Error;
use super::home::{HomeLocating, HomePathValidating};
use crate::{Access, HomePath, HomeRoot, LocalMountView, UserDefinition};

pub(crate) trait LocalMountsProjecting {
    fn project_local_mounts(&self, root: Option<&HomeRoot>) -> Result<Vec<LocalMountView>, Error>;
}

impl LocalMountsProjecting for UserDefinition {
    fn project_local_mounts(&self, root: Option<&HomeRoot>) -> Result<Vec<LocalMountView>, Error> {
        if self.local_mounts.0.is_empty() {
            return Ok(Vec::new());
        }
        let user = &self.user_name;
        let home = root
            .ok_or_else(|| Error::MissingLocalMountHomeRoot(user.0.clone()))?
            .home_of(user)?;
        let mut destinations = BTreeSet::new();
        let relative = |path: &HomePath| -> Result<PathBuf, Error> {
            let validated = path
                .relative_path()
                .ok_or_else(|| Error::InvalidLocalMountPath {
                    user: user.0.clone(),
                    path: path.0.clone(),
                })?;
            Ok(validated
                .components()
                .filter_map(|component| match component {
                    Component::Normal(part) => Some(part),
                    _ => None,
                })
                .collect())
        };
        self.local_mounts
            .0
            .iter()
            .map(|mount| {
                let source = relative(&mount.source.0)?;
                let destination = relative(&mount.destination.0)?;
                if destination.starts_with(&source) || source.starts_with(&destination) {
                    return Err(Error::LocalMountOverlap {
                        user: user.0.clone(),
                        source_path: source,
                        destination,
                    });
                }
                if !destinations.insert(destination.clone()) {
                    return Err(Error::DuplicateLocalMountDestination {
                        user: user.0.clone(),
                        destination,
                    });
                }
                if let Some(sync) = self
                    .synchronization_vector
                    .iter()
                    .find(|sync| destination.starts_with(Path::new(&sync.tree.0)))
                {
                    return Err(Error::SynchronizedLocalMountDestination {
                        user: user.0.clone(),
                        destination,
                        tree: sync.tree.0.clone(),
                    });
                }
                Ok(LocalMountView {
                    source: home.join(source).display().to_string(),
                    destination: home.join(destination).display().to_string(),
                    writable: matches!(mount.access, Access::ReadWrite),
                })
            })
            .collect()
    }
}
