#![no_main]

use dashmap::DashSet;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let set = DashSet::with_capacity(128);
    let mut count = 0;
    for byte in data {
        if !set.contains(byte) {
            count += 1;
        }
        set.insert(byte);
    }
    assert_eq!(set.iter().count(), count);
    assert_eq!(set.len(), count);
});
