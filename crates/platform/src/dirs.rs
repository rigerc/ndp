//! Per-user application directories.

use std::path::{Path, PathBuf};

use directories::ProjectDirs;

use crate::{Error, Result};

/// Qualifier, organization and application of Segue's `ProjectDirs`.
///
/// `ndp-library` derives its database and artwork paths from the same triple,
/// so both crates agree on the data and cache directories.
pub const QUALIFIER: &str = "nl";
/// See [`QUALIFIER`].
pub const ORGANIZATION: &str = "bsgb";
/// See [`QUALIFIER`].
pub const APPLICATION: &str = "segue";

/// The config, data and cache directories of the app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppDirs {
    config: PathBuf,
    data: PathBuf,
    cache: PathBuf,
}

impl AppDirs {
    /// The platform's directories. Nothing is created yet; see
    /// [`AppDirs::ensure`] and the `*_dir` accessors.
    pub fn new() -> Result<Self> {
        let dirs = ProjectDirs::from(QUALIFIER, ORGANIZATION, APPLICATION).ok_or(Error::NoHome)?;
        Ok(Self {
            config: dirs.config_dir().to_path_buf(),
            data: dirs.data_dir().to_path_buf(),
            cache: dirs.cache_dir().to_path_buf(),
        })
    }

    /// Directories under `root` (`config/`, `data/`, `cache/`), for tests and
    /// portable installs.
    pub fn under(root: impl AsRef<Path>) -> Self {
        let root = root.as_ref();
        Self {
            config: root.join("config"),
            data: root.join("data"),
            cache: root.join("cache"),
        }
    }

    /// Where settings live, without creating it.
    pub fn config_path(&self) -> &Path {
        &self.config
    }

    /// Where the library database lives, without creating it.
    pub fn data_path(&self) -> &Path {
        &self.data
    }

    /// Where artwork and other disposable files live, without creating it.
    pub fn cache_path(&self) -> &Path {
        &self.cache
    }

    /// The config directory, created if missing.
    pub fn config_dir(&self) -> Result<&Path> {
        create(&self.config)
    }

    /// The data directory, created if missing.
    pub fn data_dir(&self) -> Result<&Path> {
        create(&self.data)
    }

    /// The cache directory, created if missing.
    pub fn cache_dir(&self) -> Result<&Path> {
        create(&self.cache)
    }

    /// Creates all three directories.
    pub fn ensure(&self) -> Result<()> {
        self.config_dir()?;
        self.data_dir()?;
        self.cache_dir()?;
        Ok(())
    }
}

fn create(p: &Path) -> Result<&Path> {
    std::fs::create_dir_all(p)?;
    Ok(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_on_demand() {
        let tmp = tempfile::tempdir().unwrap();
        let d = AppDirs::under(tmp.path());
        assert!(!d.config_path().exists());
        d.config_dir().unwrap();
        assert!(d.config_path().is_dir());
        assert!(!d.data_path().exists());
        d.ensure().unwrap();
        assert!(d.data_path().is_dir() && d.cache_path().is_dir());
    }

    #[test]
    fn matches_the_library_triple() {
        if let Ok(d) = AppDirs::new() {
            let expect = ProjectDirs::from("nl", "bsgb", "segue").unwrap();
            assert_eq!(d.cache_path(), expect.cache_dir());
            assert_eq!(d.data_path(), expect.data_dir());
        }
    }
}
