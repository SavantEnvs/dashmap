#![no_main]

use dashmap::{DashMap, DashSet};
use libfuzzer_sys::fuzz_target;
use std::collections::{BTreeMap, BTreeSet};

fn sorted_map(m: &DashMap<String, u32>) -> BTreeMap<String, u32> {
    m.iter().map(|r| (r.key().clone(), *r.value())).collect()
}

fuzz_target!(|data: &[u8]| {
    // Untrusted bytes through the serde Deserialize impls (src/serde.rs).
    if let Ok(map) = serde_json::from_slice::<DashMap<String, u32>>(data) {
        // Round trip: serialize and parse again, contents must be identical.
        let json = serde_json::to_vec(&map).expect("serialize DashMap");
        let again: DashMap<String, u32> =
            serde_json::from_slice(&json).expect("re-deserialize DashMap");
        assert_eq!(sorted_map(&map), sorted_map(&again));
        assert_eq!(map.len(), again.len());
    }
    if let Ok(set) = serde_json::from_slice::<DashSet<String>>(data) {
        let json = serde_json::to_vec(&set).expect("serialize DashSet");
        let again: DashSet<String> = serde_json::from_slice(&json).expect("re-deserialize DashSet");
        let a: BTreeSet<String> = set.iter().map(|r| r.key().clone()).collect();
        let b: BTreeSet<String> = again.iter().map(|r| r.key().clone()).collect();
        assert_eq!(a, b);
    }
});
