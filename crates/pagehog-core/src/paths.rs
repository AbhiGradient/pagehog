use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{AppError, Result};

const APP_DIR: &str = "Pagehog";

#[derive(Debug, Clone)]
pub struct AppPaths {
    pub data_dir: PathBuf,
    pub log_dir: PathBuf,
    pub temp_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub db_path: PathBuf,
}

impl AppPaths {
    pub fn from_roots(roaming_root: &Path, local_root: &Path) -> Self {
        let data_dir = roaming_root.join(APP_DIR);
        let local = local_root.join(APP_DIR);
        Self {
            db_path: data_dir.join("pagehog.db"),
            log_dir: local.join("logs"),
            temp_dir: local.join("tmp"),
            cache_dir: local.join("cache"),
            data_dir,
        }
    }

    pub fn resolve_default() -> Result<Self> {
        let roaming = dirs::data_dir()
            .ok_or_else(|| AppError::Internal("no per-user data directory".into()))?;
        let local = dirs::data_local_dir()
            .ok_or_else(|| AppError::Internal("no per-user local data directory".into()))?;
        Ok(Self::from_roots(&roaming, &local))
    }

    pub fn ensure_created(&self) -> Result<()> {
        for dir in [
            &self.data_dir,
            &self.log_dir,
            &self.temp_dir,
            &self.cache_dir,
        ] {
            fs::create_dir_all(dir)?;
        }
        Ok(())
    }

    pub fn clear_temp(&self) -> Result<()> {
        if !self.temp_dir.exists() {
            return Ok(());
        }
        for entry in fs::read_dir(&self.temp_dir)? {
            let path = entry?.path();
            if path.is_dir() {
                fs::remove_dir_all(&path)?;
            } else {
                fs::remove_file(&path)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_matches_documented_structure() {
        let paths = AppPaths::from_roots(Path::new("/r"), Path::new("/l"));
        assert_eq!(paths.db_path, Path::new("/r/Pagehog/pagehog.db"));
        assert_eq!(paths.log_dir, Path::new("/l/Pagehog/logs"));
        assert_eq!(paths.temp_dir, Path::new("/l/Pagehog/tmp"));
        assert_eq!(paths.cache_dir, Path::new("/l/Pagehog/cache"));
    }

    #[test]
    fn ensure_created_and_clear_temp() {
        let root = tempfile::tempdir().unwrap();
        let paths = AppPaths::from_roots(&root.path().join("a"), &root.path().join("b"));
        paths.ensure_created().unwrap();
        fs::write(paths.temp_dir.join("leftover.tmp"), b"x").unwrap();
        fs::create_dir(paths.temp_dir.join("nested")).unwrap();
        fs::write(paths.temp_dir.join("nested").join("f"), b"x").unwrap();
        paths.clear_temp().unwrap();
        assert_eq!(fs::read_dir(&paths.temp_dir).unwrap().count(), 0);
        assert!(paths.data_dir.is_dir() && paths.log_dir.is_dir() && paths.cache_dir.is_dir());
    }
}
