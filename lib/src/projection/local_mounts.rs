//! Validate home-relative declarations and project complete local bind paths.

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

use super::Error;
use crate::{Access, HomePath, HomeRoot, LocalMountView, UserDefinition};

trait HomePathValidating {
    fn relative_path(&self) -> Option<PathBuf>;
}

impl HomePathValidating for HomePath {
    fn relative_path(&self) -> Option<PathBuf> {
        let mut relative = PathBuf::new();
        for component in Path::new(self).components() {
            match component {
                Component::CurDir => (),
                Component::Normal(segment) => relative.push(segment),
                _ => return None,
            }
        }
        (!self.contains('\0') && !relative.as_os_str().is_empty()).then_some(relative)
    }
}

trait HomeLocating {
    fn home_of(&self, user: &str) -> Result<PathBuf, Error>;
}

impl HomeLocating for HomeRoot {
    fn home_of(&self, user: &str) -> Result<PathBuf, Error> {
        let root = Path::new(self);
        if !root.is_absolute()
            || self.contains('\0')
            || root.components().any(|part| part == Component::ParentDir)
        {
            return Err(Error::InvalidLocalMountHomeRoot(self.clone()));
        }
        if user.contains(['/', '\0'])
            || !matches!(
                Path::new(user).components().next(),
                Some(Component::Normal(_))
            )
        {
            return Err(Error::InvalidLocalMountUserHome(user.into()));
        }
        Ok(root.join(user))
    }
}

pub(crate) trait LocalMountsProjecting {
    fn project_local_mounts(&self, root: Option<&HomeRoot>) -> Result<Vec<LocalMountView>, Error>;
}

impl LocalMountsProjecting for UserDefinition {
    fn project_local_mounts(&self, root: Option<&HomeRoot>) -> Result<Vec<LocalMountView>, Error> {
        if self.local_mounts.is_empty() {
            return Ok(Vec::new());
        }
        let user = &self.user_name;
        let home = root
            .ok_or_else(|| Error::MissingLocalMountHomeRoot(user.clone()))?
            .home_of(user)?;
        let mut destinations = BTreeSet::new();
        let relative = |path: &HomePath| {
            path.relative_path()
                .ok_or_else(|| Error::InvalidLocalMountPath {
                    user: user.clone(),
                    path: path.clone(),
                })
        };
        self.local_mounts
            .iter()
            .map(|mount| {
                let source = relative(&mount.source)?;
                let destination = relative(&mount.destination)?;
                if destination.starts_with(&source) || source.starts_with(&destination) {
                    return Err(Error::LocalMountOverlap {
                        user: user.clone(),
                        source_path: source,
                        destination,
                    });
                }
                if !destinations.insert(destination.clone()) {
                    return Err(Error::DuplicateLocalMountDestination {
                        user: user.clone(),
                        destination,
                    });
                }
                if let Some(sync) = self
                    .synchronization_vector
                    .iter()
                    .find(|sync| destination.starts_with(Path::new(&sync.tree)))
                {
                    return Err(Error::SynchronizedLocalMountDestination {
                        user: user.clone(),
                        destination,
                        tree: sync.tree.clone(),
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
