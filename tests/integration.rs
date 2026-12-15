// Integration tests for SigmaOS recovery system (tasks 8.1–8.6)
use sigmaos_recovery_system::{RecoveryManager, RestoreManager};
use std::fs;
use tempfile::TempDir;

fn manager_in(tmp: &TempDir) -> RecoveryManager {
    RecoveryManager::with_snapshot_dir(tmp.path().join("snapshots")).unwrap()
}

// 8.1 — create_snapshot: size > 0, metadata.json on disk has correct non-zero size
#[test]
fn test_create_snapshot_size_nonzero_and_metadata_correct_integration() {
    // Seed an XDG config home so the snapshot has content on hosts
    // without ~/.config/sigmaos (e.g. CI runners).
    let xdg = TempDir::new().unwrap();
    let cfg = xdg.path().join("sigmaos");
    fs::create_dir_all(&cfg).unwrap();
    fs::write(cfg.join("settings.conf"), b"seed\n").unwrap();
    let prev_xdg = std::env::var_os("XDG_CONFIG_HOME");
    std::env::set_var("XDG_CONFIG_HOME", xdg.path());

    let tmp = TempDir::new().unwrap();
    let mgr = manager_in(&tmp);

    let snap = mgr.create_snapshot("int-test", None, false, false).unwrap();

    match prev_xdg {
        Some(v) => std::env::set_var("XDG_CONFIG_HOME", v),
        None => std::env::remove_var("XDG_CONFIG_HOME"),
    }

    assert!(snap.size > 0, "size must be > 0");

    let meta_path = tmp
        .path()
        .join("snapshots")
        .join(&snap.id)
        .join("metadata.json");
    assert!(meta_path.exists(), "metadata.json must exist on disk");

    let raw = fs::read_to_string(&meta_path).unwrap();
    let stored: sigmaos_recovery_system::Snapshot = serde_json::from_str(&raw).unwrap();
    assert_eq!(
        stored.size, snap.size,
        "stored size must match returned size"
    );
    assert!(stored.size > 0, "stored size must be > 0");
}

// 8.2 — list_snapshots after two creates: both returned, ordered newest-first
#[test]
fn test_list_snapshots_two_ordered_newest_first_integration() {
    let tmp = TempDir::new().unwrap();
    let mgr = manager_in(&tmp);

    let s1 = mgr.create_snapshot("alpha", None, false, false).unwrap();
    // Brief sleep to ensure different timestamps
    std::thread::sleep(std::time::Duration::from_millis(10));
    let s2 = mgr.create_snapshot("beta", None, false, false).unwrap();

    let list = mgr.list_snapshots().unwrap();
    assert_eq!(list.len(), 2, "should have 2 snapshots");
    // newest-first by created_at
    assert!(
        list[0].created_at >= list[1].created_at,
        "list should be newest-first"
    );
    // Both snapshots present
    let ids: Vec<&str> = list.iter().map(|s| s.id.as_str()).collect();
    assert!(ids.contains(&s1.id.as_str()), "s1 should be in list");
    assert!(ids.contains(&s2.id.as_str()), "s2 should be in list");
}

// 8.3 — restore_snapshot with SIGMA_PKG_INSTALL_BIN=tests/mock_pkg_install.sh
#[test]
fn test_restore_snapshot_mock_pkg_install_integration() {
    let tmp = TempDir::new().unwrap();
    let snap_dir = tmp.path().join("snapshots");
    let mgr = RecoveryManager::with_snapshot_dir(snap_dir.clone()).unwrap();

    // Create a snapshot dir manually with a known packages.txt
    let snap_id = "snapshot-int-restore";
    let snap_path = snap_dir.join(snap_id);
    fs::create_dir_all(&snap_path).unwrap();
    fs::write(snap_path.join("packages.txt"), "sigma-pkg\nsigma-sh\n").unwrap();

    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let mock = format!("{}/tests/mock_pkg_install.sh", manifest_dir);

    std::env::set_var("SIGMA_PKG_INSTALL_BIN", &mock);
    let result = mgr.restore_packages_path(&snap_path);
    std::env::remove_var("SIGMA_PKG_INSTALL_BIN");

    assert!(
        result.is_ok(),
        "restore_packages should succeed: {:?}",
        result
    );
}

// 8.4 — delete_snapshot without force: moved to trash, no longer in snapshot dir
#[test]
fn test_delete_snapshot_moves_to_trash_integration() {
    let tmp = TempDir::new().unwrap();
    let mgr = manager_in(&tmp);

    let snap = mgr.create_snapshot("to-trash", None, false, false).unwrap();
    let snap_path = tmp.path().join("snapshots").join(&snap.id);
    assert!(snap_path.exists(), "snapshot dir must exist before delete");

    mgr.delete_snapshot(&snap.id, false).unwrap();

    assert!(
        !snap_path.exists(),
        "snapshot dir must be gone after soft delete"
    );
    let trash_path = tmp.path().join("trash").join(&snap.id);
    assert!(trash_path.exists(), "snapshot dir must be in trash");
}

// 8.5 — purge_trash: trash one snapshot, call purge_trash, assert trash empty and return 1
#[test]
fn test_purge_trash_one_snapshot_integration() {
    let tmp = TempDir::new().unwrap();
    let mgr = manager_in(&tmp);

    let snap = mgr
        .create_snapshot("for-purge", None, false, false)
        .unwrap();
    // soft-delete to move to trash
    mgr.delete_snapshot(&snap.id, false).unwrap();

    let trash_dir = tmp.path().join("trash");
    assert!(trash_dir.exists(), "trash dir should exist");

    let count = mgr.purge_trash().unwrap();
    assert_eq!(count, 1, "purge_trash should return 1");
    assert!(
        !trash_dir.join(&snap.id).exists(),
        "trash dir should be empty after purge"
    );
}

// 8.6 — verify_snapshot on a valid snapshot dir
#[test]
fn test_verify_valid_snapshot_returns_true_integration() {
    let tmp = TempDir::new().unwrap();
    let mgr = manager_in(&tmp);

    let snap = mgr
        .create_snapshot("valid-snap", None, false, false)
        .unwrap();
    let snap_path = tmp.path().join("snapshots").join(&snap.id);

    let rm = RestoreManager::new().unwrap();
    let valid = rm.verify_snapshot(&snap_path).unwrap();

    // create_snapshot only writes metadata.json + config/ subdirectory
    // verify_snapshot requires at least one entry other than metadata.json
    // config/ counts as payload
    assert!(valid, "valid snapshot must verify as true");
}
