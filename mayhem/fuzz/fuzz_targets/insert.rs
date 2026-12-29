#![no_main]

use dashmap::DashMap;
use libfuzzer_sys::fuzz_target;

// Ported from the legacy integration; `array_chunks` (nightly-only) is replaced by `chunks_exact(2)`.
fuzz_target!(|data: &[u8]| {
    let mapping = DashMap::with_capacity(128);
    let mut count = 0;
    for chunk in data.chunks_exact(2) {
        let (key, val) = (&chunk[0], &chunk[1]);
        if !mapping.contains_key(key) {
            count += 1;
        }
        mapping.insert(key, val);
    }
    assert_eq!(mapping.iter().count(), count);
    assert_eq!(mapping.len(), count);
});
