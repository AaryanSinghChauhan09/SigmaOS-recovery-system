// Property-based tests for SigmaOS recovery system (tasks P1–P4)
use proptest::prelude::*;
use sigmaos_recovery_system::{generate_snapshot_id, RecoveryManager, RecoveryStatus, Snapshot};

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    // P1 — Snapshot JSON round-trip
    #[test]
    fn prop_snapshot_json_roundtrip(
        id in "[a-z][a-z0-9-]{1,20}",
        name in "[a-zA-Z][a-zA-Z0-9 ]{0,30}",
        description in proptest::option::of("[a-zA-Z ]{0,50}"),
        created_at in "2[0-9]{3}-[01][0-9]-[0-3][0-9]T[0-2][0-9]:[0-5][0-9]:[0-5][0-9]Z",
        size in 0u64..=10_000_000u64,
        include_user_data in any::<bool>(),
        include_packages in any::<bool>(),
    ) {
        let snap = Snapshot {
            id: id.clone(),
            name: name.clone(),
            description: description.clone(),
            created_at: created_at.clone(),
            size,
            include_user_data,
            include_packages,
        };
        let json = serde_json::to_string(&snap).unwrap();
        let snap2: Snapshot = serde_json::from_str(&json).unwrap();
        prop_assert_eq!(&snap2.id, &id);
        prop_assert_eq!(&snap2.name, &name);
        prop_assert_eq!(snap2.size, size);
        prop_assert_eq!(snap2.include_user_data, include_user_data);
        prop_assert_eq!(snap2.include_packages, include_packages);
    }

    // P2 — parse_package_list never panics
    #[test]
    fn prop_parse_package_list_never_panics(raw in ".*") {
        let _ = RecoveryManager::parse_package_list(&raw);
    }

    // P4 — RecoveryStatus JSON round-trip
    #[test]
    fn prop_recovery_status_json_roundtrip(
        snapshot_count in 0usize..=100,
        total_size in 0u64..=1_000_000_000u64,
        last_snapshot in "[a-zA-Z0-9T:Z-]{0,30}",
    ) {
        let status = RecoveryStatus {
            snapshot_count,
            total_size,
            last_snapshot: last_snapshot.clone(),
            snapshots: vec![],
        };
        let json = serde_json::to_string(&status).unwrap();
        let status2: RecoveryStatus = serde_json::from_str(&json).unwrap();
        prop_assert_eq!(status2.snapshot_count, snapshot_count);
        prop_assert_eq!(status2.total_size, total_size);
        prop_assert_eq!(&status2.last_snapshot, &last_snapshot);
    }
}

// P3 — generate_snapshot_id format: regex ^snapshot-\d+-[0-9a-f]{8}$
// Run as a regular test (calling it 256 times manually) since proptest
// can't control the return value of a pure id-generator.
#[test]
fn prop_generate_snapshot_id_format() {
    let re = regex::Regex::new(r"^snapshot-\d+-[0-9a-f]{8}$").unwrap();
    for _ in 0..256 {
        let id = generate_snapshot_id();
        assert!(
            re.is_match(&id),
            "id '{}' did not match expected format",
            id
        );
    }
}
