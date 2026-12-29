#![no_main]

use dashmap::DashMap;
use arbitrary::{Arbitrary, Unstructured};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    // The `arbitrary` impls in src/arbitrary.rs build a map/set from raw bytes.
    let mut u = Unstructured::new(data);
    if let Ok(map) = DashMap::<u8, u16>::arbitrary(&mut u) {
        let n = map.iter().count();
        assert_eq!(n, map.len());
        let copy = map.clone();
        assert_eq!(copy.len(), n);
        for r in map.iter() {
            assert_eq!(copy.get(r.key()).map(|x| *x), Some(*r.value()));
        }
        let ro = map.into_read_only();
        assert_eq!(ro.len(), n);
        assert_eq!(ro.iter().count(), n);
    }
    if let Ok(map) = DashMap::<String, Vec<u8>>::arbitrary(&mut u) {
        let total: usize = map.iter().map(|r| r.value().len()).sum();
        let ro = map.into_read_only();
        let again: usize = ro.values().map(|v| v.len()).sum();
        assert_eq!(total, again);
    }
});
