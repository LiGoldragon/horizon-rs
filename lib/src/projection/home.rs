//! The paths projected from the authored HomeRoot.

use std::path::{Component, Path, PathBuf};

use super::Error;
use crate::{HomePath, HomeRoot, UserName};

pub(crate) trait HomePathValidating {
    fn relative_path(&self) -> Option<&Path>;
}

impl HomePathValidating for HomePath {
    fn relative_path(&self) -> Option<&Path> {
        let path = Path::new(&self.0);
        (!self.0.contains('\0')
            && path
                .components()
                .any(|part| matches!(part, Component::Normal(_)))
            && path
                .components()
                .all(|part| matches!(part, Component::Normal(_) | Component::CurDir)))
        .then_some(path)
    }
}

pub(crate) trait HomeLocating {
    fn validate(&self) -> Result<(), Error>;
    fn home_of(&self, user: &UserName) -> Result<PathBuf, Error>;
}

impl HomeLocating for HomeRoot {
    fn validate(&self) -> Result<(), Error> {
        let root = Path::new(&self.0);
        if root.is_absolute()
            && !self.0.contains('\0')
            && !root.components().any(|part| part == Component::ParentDir)
        {
            Ok(())
        } else {
            Err(Error::InvalidHomeRoot(self.0.clone()))
        }
    }

    fn home_of(&self, user: &UserName) -> Result<PathBuf, Error> {
        let path = Path::new(&user.0);
        if user.0.contains(['/', '\0'])
            || !matches!(path.components().next(), Some(Component::Normal(_)))
        {
            return Err(Error::InvalidUserHome(user.0.clone()));
        }
        Ok(Path::new(&self.0).join(path))
    }
}
