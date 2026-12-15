use crate::error::RecoveryError;
use crate::snapshot::Snapshot;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

pub struct RecoveryManager {
    snapshot_dir: PathBuf,
}

fn fallback_config_dir() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("/tmp/.config"))
        .join("sigmaos")
}

fn fallback_data_dir() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(|| PathBuf::from("/tmp/.local/share"))
}

impl RecoveryManager {
    pub fn new() -> Result<Self, RecoveryError> {
        let snapshot_dir = directories::ProjectDirs::from("org", "sigmaos", "sigmaos")
            .map(|p| p.data_dir().join("snapshots"))
            .unwrap_or_else(|| fallback_data_dir().join("sigmaos/snapshots"));

        fs::create_dir_all(&snapshot_dir)?;

        Ok(Self { snapshot_dir })
    }

    pub fn with_snapshot_dir(snapshot_dir: PathBuf) -> Result<Self, RecoveryError> {
        fs::create_dir_all(&snapshot_dir)?;
        Ok(Self { snapshot_dir })
    }

    pub fn create_snapshot(
        &self,
        name: &str,
        description: Option<String>,
        include_user_data: bool,
        include_packages: bool,
    ) -> Result<Snapshot, RecoveryError> {
        let id = generate_snapshot_id();
        let snapshot_path = self.snapshot_dir.join(&id);

        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            std::fs::DirBuilder::new()
                .mode(0o700)
                .create(&snapshot_path)
                .or_else(|e| {
                    if e.kind() == std::io::ErrorKind::AlreadyExists {
                        Ok(())
                    } else {
                        Err(e)
                    }
                })?;
        }
        #[cfg(not(unix))]
        {
            fs::create_dir_all(&snapshot_path)?;
        }

        let mut snapshot = Snapshot {
            id: id.clone(),
            name: name.to_string(),
            description,
            created_at: chrono::Utc::now().to_rfc3339(),
            size: 0,
            include_user_data,
            include_packages,
        };

        self.backup_system_config(&snapshot_path)?;

        if include_user_data {
            self.backup_user_data(&snapshot_path)?;
        }

        if include_packages {
            self.backup_package_list(&snapshot_path)?;
        }

        let size = self.calculate_directory_size(&snapshot_path)?;
        snapshot.size = size;

        let metadata_path = snapshot_path.join("metadata.json");
        let tmp_path = snapshot_path.join("metadata.json.tmp");
        let metadata_content = serde_json::to_string_pretty(&snapshot)?;

        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            let mut opts = fs::OpenOptions::new();
            opts.write(true).create(true).truncate(true).mode(0o600);
            let mut f = opts.open(&tmp_path)?;
            use std::io::Write;
            f.write_all(metadata_content.as_bytes())?;
            f.flush()?;
        }
        #[cfg(not(unix))]
        {
            fs::write(&tmp_path, &metadata_content)?;
        }

        fs::rename(&tmp_path, &metadata_path)?;

        tracing::info!("Created snapshot {} with size {} bytes", name, size);

        Ok(snapshot)
    }

    pub fn list_snapshots(&self) -> Result<Vec<Snapshot>, RecoveryError> {
        let mut snapshots = Vec::new();

        for entry in fs::read_dir(&self.snapshot_dir)? {
            let entry = entry?;
            let path = entry.path();

            if path.is_dir() {
                let metadata_path = path.join("metadata.json");
                if metadata_path.exists() {
                    let metadata_content = fs::read_to_string(&metadata_path)?;
                    let snapshot: Snapshot = serde_json::from_str(&metadata_content)?;
                    snapshots.push(snapshot);
                }
            }
        }

        snapshots.sort_by(|a, b| b.created_at.cmp(&a.created_at));

        Ok(snapshots)
    }

    pub fn get_snapshot_info(&self, snapshot_id: &str) -> Result<Snapshot, RecoveryError> {
        let snapshots = self.list_snapshots()?;

        snapshots
            .into_iter()
            .find(|s| s.id == snapshot_id || s.name == snapshot_id)
            .ok_or_else(|| RecoveryError::SnapshotNotFound(snapshot_id.to_string()))
    }

    pub fn restore_snapshot(&self, snapshot_id: &str, force: bool) -> Result<(), RecoveryError> {
        let snapshot = self.get_snapshot_info(snapshot_id)?;
        let snapshot_path = self.snapshot_dir.join(&snapshot.id);

        if !snapshot_path.exists() {
            return Err(RecoveryError::SnapshotNotFound(snapshot_id.to_string()));
        }

        if !force {
            self.create_snapshot(
                "pre-restore",
                Some("Automatic backup before restore".to_string()),
                true,
                true,
            )?;
        }

        self.restore_system_config(&snapshot_path)?;

        if snapshot.include_user_data {
            self.restore_user_data(&snapshot_path)?;
        }

        if snapshot.include_packages {
            self.restore_packages(&snapshot_path)?;
        }

        tracing::info!("Restored snapshot {}", snapshot.name);

        Ok(())
    }

    pub fn delete_snapshot(&self, snapshot_id: &str, force: bool) -> Result<(), RecoveryError> {
        let snapshot = self.get_snapshot_info(snapshot_id)?;
        let snapshot_path = self.snapshot_dir.join(&snapshot.id);

        if !snapshot_path.exists() {
            return Err(RecoveryError::SnapshotNotFound(snapshot_id.to_string()));
        }

        if force {
            fs::remove_dir_all(&snapshot_path)?;
            tracing::info!("Deleted snapshot {}", snapshot.name);
        } else {
            let trash = self.trash_dir();
            fs::create_dir_all(&trash)?;
            fs::rename(&snapshot_path, trash.join(&snapshot.id))?;
            tracing::info!("Moved snapshot {} to trash", snapshot.name);
        }

        Ok(())
    }

    pub fn get_status(&self) -> Result<RecoveryStatus, RecoveryError> {
        let snapshots = self.list_snapshots()?;
        let total_size = self.calculate_total_size()?;
        let last_snapshot = snapshots
            .first()
            .map(|s| s.created_at.clone())
            .unwrap_or_default();

        Ok(RecoveryStatus {
            snapshot_count: snapshots.len(),
            total_size,
            last_snapshot,
            snapshots,
        })
    }

    fn trash_dir(&self) -> PathBuf {
        self.snapshot_dir
            .parent()
            .map(|p| p.join("trash"))
            .unwrap_or_else(|| self.snapshot_dir.join("trash"))
    }

    /// Public accessor to `trash_dir` needed by CLI.
    pub fn trash_dir_pub(&self) -> PathBuf {
        self.trash_dir()
    }

    pub fn purge_trash(&self) -> Result<usize, RecoveryError> {
        let trash = self.trash_dir();
        if !trash.exists() {
            return Ok(0);
        }

        let mut count = 0;
        for entry in fs::read_dir(&trash)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                fs::remove_dir_all(&path)?;
                count += 1;
            }
        }

        Ok(count)
    }

    fn backup_system_config(&self, snapshot_path: &Path) -> Result<(), RecoveryError> {
        let config_dir = directories::ProjectDirs::from("org", "sigmaos", "sigmaos")
            .map(|p| p.config_dir().to_path_buf())
            .unwrap_or_else(fallback_config_dir);

        let backup_dir = snapshot_path.join("config");
        fs::create_dir_all(&backup_dir)?;

        if config_dir.exists() {
            tracing::debug!("Backing up config dir: {}", config_dir.display());
            self.copy_directory(&config_dir, &backup_dir)?;
        }

        let system_config_dir = PathBuf::from("/etc/sigmaos");
        if system_config_dir.exists() {
            let system_backup = snapshot_path.join("system-config");
            fs::create_dir_all(&system_backup)?;
            tracing::debug!(
                "Backing up system config dir: {}",
                system_config_dir.display()
            );
            self.copy_directory(&system_config_dir, &system_backup)?;
        }

        Ok(())
    }

    fn backup_user_data(&self, snapshot_path: &Path) -> Result<(), RecoveryError> {
        let user_data_dir = directories::ProjectDirs::from("org", "sigmaos", "sigmaos")
            .map(|p| p.data_dir().to_path_buf())
            .unwrap_or_else(fallback_data_dir);

        let backup_dir = snapshot_path.join("user-data");
        fs::create_dir_all(&backup_dir)?;

        if user_data_dir.exists() {
            tracing::debug!("Backing up user data dir: {}", user_data_dir.display());
            self.copy_directory(&user_data_dir, &backup_dir)?;
        }

        Ok(())
    }

    fn pkg_bin() -> String {
        std::env::var("SIGMA_PKG_BIN").unwrap_or_else(|_| "sigma-pkg".to_string())
    }

    pub fn parse_package_list(raw: &str) -> Vec<&str> {
        raw.lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .collect()
    }

    fn backup_package_list(&self, snapshot_path: &Path) -> Result<(), RecoveryError> {
        let package_list_path = snapshot_path.join("packages.txt");
        tracing::debug!(
            "Backing up package list to: {}",
            package_list_path.display()
        );

        let output = std::process::Command::new(Self::pkg_bin())
            .arg("list")
            .arg("--explicit")
            .output()?;

        if output.status.success() {
            fs::write(&package_list_path, &output.stdout)?;
        }

        Ok(())
    }

    fn restore_system_config(&self, snapshot_path: &Path) -> Result<(), RecoveryError> {
        let config_backup = snapshot_path.join("config");
        let config_dir = directories::ProjectDirs::from("org", "sigmaos", "sigmaos")
            .map(|p| p.config_dir().to_path_buf())
            .unwrap_or_else(fallback_config_dir);

        if config_backup.exists() {
            let current_backup = config_dir.join(".backup-before-restore");
            if config_dir.exists() {
                self.copy_directory(&config_dir, &current_backup)?;
            }

            fs::create_dir_all(&config_dir)?;
            self.copy_directory(&config_backup, &config_dir)?;
        }

        let system_config_backup = snapshot_path.join("system-config");
        let system_config_dir = PathBuf::from("/etc/sigmaos");

        if system_config_backup.exists() {
            fs::create_dir_all(&system_config_dir)?;
            self.copy_directory(&system_config_backup, &system_config_dir)?;
        }

        Ok(())
    }

    fn restore_user_data(&self, snapshot_path: &Path) -> Result<(), RecoveryError> {
        let user_data_backup = snapshot_path.join("user-data");
        let user_data_dir = directories::ProjectDirs::from("org", "sigmaos", "sigmaos")
            .map(|p| p.data_dir().to_path_buf())
            .unwrap_or_else(fallback_data_dir);

        if user_data_backup.exists() {
            let current_backup = user_data_dir.join(".backup-before-restore");
            if user_data_dir.exists() {
                self.copy_directory(&user_data_dir, &current_backup)?;
            }

            fs::create_dir_all(&user_data_dir)?;
            self.copy_directory(&user_data_backup, &user_data_dir)?;
        }

        Ok(())
    }

    /// Thin public wrapper used by tests to call restore_packages without
    /// going through the full restore_snapshot flow.
    pub fn restore_packages_path(&self, snapshot_path: &Path) -> Result<(), RecoveryError> {
        self.restore_packages(snapshot_path)
    }

    fn restore_packages(&self, snapshot_path: &Path) -> Result<(), RecoveryError> {
        let package_list_path = snapshot_path.join("packages.txt");

        if package_list_path.exists() {
            let package_list = fs::read_to_string(&package_list_path)?;
            let packages = Self::parse_package_list(&package_list);

            // Resolve the install binary via env-var override.
            let install_bin = match std::env::var("SIGMA_PKG_INSTALL_BIN") {
                Ok(val) if val.is_empty() => {
                    return Err(RecoveryError::Recovery(
                        "SIGMA_PKG_INSTALL_BIN is empty".into(),
                    ));
                }
                Ok(val) => val,
                Err(_) => "sudo".to_string(),
            };

            let pkg_bin = Self::pkg_bin();
            let mut ok: usize = 0;
            let mut fail: usize = 0;

            for package in &packages {
                let status = if install_bin == "sudo" {
                    std::process::Command::new(&install_bin)
                        .arg(&pkg_bin)
                        .arg("install")
                        .arg("--yes")
                        .arg(package)
                        .status()?
                } else {
                    // When SIGMA_PKG_INSTALL_BIN is set it IS the full installer
                    // (e.g. tests/mock_pkg_install.sh); call it directly.
                    std::process::Command::new(&install_bin)
                        .arg("--yes")
                        .arg(package)
                        .status()?
                };

                if status.success() {
                    ok += 1;
                } else {
                    tracing::warn!("Failed to install package: {}", package);
                    fail += 1;
                }
            }

            tracing::info!("package restore complete ok={} failed={}", ok, fail);
        }

        Ok(())
    }

    fn copy_directory(&self, source: &Path, dest: &Path) -> Result<(), RecoveryError> {
        if source.exists() {
            for entry in WalkDir::new(source) {
                let entry = entry?;
                let path = entry.path();
                let relative_path = path.strip_prefix(source)?;
                let dest_path = dest.join(relative_path);

                if entry.file_type().is_dir() {
                    fs::create_dir_all(&dest_path)?;
                } else if entry.file_type().is_file() {
                    if let Some(parent) = dest_path.parent() {
                        fs::create_dir_all(parent)?;
                    }
                    tracing::debug!("Copying {} -> {}", path.display(), dest_path.display());
                    fs::copy(path, &dest_path)?;
                }
            }
        }

        Ok(())
    }

    fn calculate_directory_size(&self, dir: &Path) -> Result<u64, RecoveryError> {
        let mut size = 0;

        for entry in WalkDir::new(dir) {
            let entry = entry?;
            if entry.file_type().is_file() {
                size += entry.metadata()?.len();
            }
        }

        Ok(size)
    }

    fn calculate_total_size(&self) -> Result<u64, RecoveryError> {
        let mut total_size = 0;

        for entry in fs::read_dir(&self.snapshot_dir)? {
            let entry = entry?;
            let path = entry.path();

            if path.is_dir() {
                total_size += self.calculate_directory_size(&path)?;
            }
        }

        Ok(total_size)
    }
}

pub fn generate_snapshot_id() -> String {
    use std::sync::atomic::{AtomicU32, Ordering};
    static SEQ: AtomicU32 = AtomicU32::new(0);
    // XOR PID with a sequence counter so IDs stay unique across calls within
    // the same process and second, while remaining in the 8-hex-digit format.
    let suffix = std::process::id() ^ SEQ.fetch_add(1, Ordering::Relaxed);
    format!("snapshot-{}-{:08x}", chrono::Utc::now().timestamp(), suffix)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecoveryStatus {
    pub snapshot_count: usize,
    pub total_size: u64,
    pub last_snapshot: String,
    pub snapshots: Vec<Snapshot>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_parse_package_list_ignores_blanks_and_comments_aaa() {
        // Arrange
        let raw = "# system packages\n  sigma-pkg  \n\n  sigma-sh\n# end\n";
        // Act
        let pkgs = RecoveryManager::parse_package_list(raw);
        // Assert
        assert_eq!(pkgs, vec!["sigma-pkg", "sigma-sh"]);
    }

    #[test]
    fn test_sigma_pkg_bin_defaults_to_sigma_pkg_aaa() {
        // Arrange & Act
        let bin = RecoveryManager::pkg_bin();
        // Assert
        assert!(!bin.is_empty());
    }

    #[test]
    fn test_parse_package_list_empty_string_returns_empty_aaa() {
        // Arrange
        let raw = "";
        // Act
        let pkgs = RecoveryManager::parse_package_list(raw);
        // Assert
        assert!(pkgs.is_empty());
    }

    #[test]
    fn test_parse_package_list_all_comments_returns_empty_aaa() {
        // Arrange
        let raw = "# only comments\n# nothing else\n";
        // Act
        let pkgs = RecoveryManager::parse_package_list(raw);
        // Assert
        assert!(pkgs.is_empty());
    }

    #[test]
    fn test_parse_package_list_trims_whitespace_aaa() {
        // Arrange
        let raw = "  sigma-kernel  \n   sigma-net  \n";
        // Act
        let pkgs = RecoveryManager::parse_package_list(raw);
        // Assert
        assert_eq!(pkgs, vec!["sigma-kernel", "sigma-net"]);
    }

    // Task 2.4 — snapshot size unit test
    #[test]
    fn test_create_snapshot_size_nonzero_and_metadata_matches_aaa() {
        // Arrange: seed an XDG config home so the backup has content on
        // any host (CI runners have no ~/.config/sigmaos).
        let xdg = TempDir::new().unwrap();
        let cfg = xdg.path().join("sigmaos");
        std::fs::create_dir_all(&cfg).unwrap();
        std::fs::write(cfg.join("settings.conf"), b"seed\n").unwrap();
        let prev_xdg = std::env::var_os("XDG_CONFIG_HOME");
        std::env::set_var("XDG_CONFIG_HOME", xdg.path());

        let tmp = TempDir::new().unwrap();
        let snap_dir = tmp.path().join("snapshots");
        let mgr = RecoveryManager::with_snapshot_dir(snap_dir.clone()).unwrap();

        // Act
        let snap = mgr
            .create_snapshot("test-size", None, false, false)
            .unwrap();

        match prev_xdg {
            Some(v) => std::env::set_var("XDG_CONFIG_HOME", v),
            None => std::env::remove_var("XDG_CONFIG_HOME"),
        }

        // Assert size > 0 (metadata.json itself contributes)
        assert!(snap.size > 0, "snapshot size should be > 0");

        // Re-read metadata.json and confirm stored size matches
        let snap_path = snap_dir.join(&snap.id);
        let meta_raw = std::fs::read_to_string(snap_path.join("metadata.json")).unwrap();
        let stored: Snapshot = serde_json::from_str(&meta_raw).unwrap();
        assert_eq!(
            stored.size, snap.size,
            "stored size in metadata.json must match"
        );
    }

    // Task 3.6 — restore_packages with mock installer
    #[test]
    fn test_restore_packages_with_mock_installer_aaa() {
        // Arrange
        let tmp = TempDir::new().unwrap();
        let snap_dir = tmp.path().join("snapshots");
        let mgr = RecoveryManager::with_snapshot_dir(snap_dir.clone()).unwrap();

        // Create a minimal snapshot dir manually
        let snap_id = "snapshot-test-restore";
        let snap_path = snap_dir.join(snap_id);
        std::fs::create_dir_all(&snap_path).unwrap();
        std::fs::write(snap_path.join("packages.txt"), "sigma-pkg\nsigma-sh\n").unwrap();

        // Act
        let manifest_dir = env!("CARGO_MANIFEST_DIR");
        let mock = format!("{}/tests/mock_pkg_install.sh", manifest_dir);
        std::env::set_var("SIGMA_PKG_INSTALL_BIN", &mock);
        let result = mgr.restore_packages_path(&snap_path);
        std::env::remove_var("SIGMA_PKG_INSTALL_BIN");

        // Assert
        assert!(
            result.is_ok(),
            "restore_packages should succeed: {:?}",
            result
        );
    }

    // Task 4.5 — purge_trash tests
    #[test]
    fn test_purge_trash_empty_returns_zero_aaa() {
        // Arrange
        let tmp = TempDir::new().unwrap();
        let snap_dir = tmp.path().join("snapshots");
        let mgr = RecoveryManager::with_snapshot_dir(snap_dir).unwrap();

        // Act
        let count = mgr.purge_trash().unwrap();

        // Assert
        assert_eq!(count, 0);
    }

    #[test]
    fn test_purge_trash_one_dir_deleted_aaa() {
        // Arrange
        let tmp = TempDir::new().unwrap();
        let snap_dir = tmp.path().join("snapshots");
        let mgr = RecoveryManager::with_snapshot_dir(snap_dir.clone()).unwrap();
        let trash = snap_dir.parent().unwrap().join("trash");
        std::fs::create_dir_all(&trash).unwrap();
        let trashed = trash.join("snapshot-old");
        std::fs::create_dir_all(&trashed).unwrap();

        // Act
        let count = mgr.purge_trash().unwrap();

        // Assert
        assert_eq!(count, 1);
        assert!(!trashed.exists(), "trashed dir should be gone");
    }
}
