#![no_main]

use dashmap::DashSet;
use arbitrary::Arbitrary;
use libfuzzer_sys::fuzz_target;
use std::collections::HashSet;

#[derive(Arbitrary, Debug)]
enum Op {
    Insert(u16),
    Remove(u16),
    Contains(u16),
    Get(u16),
    RemoveIf(u16, u16),
    Retain(u16),
    Clear,
    ShrinkToFit,
}

fuzz_target!(|ops: Vec<Op>| {
    let set: DashSet<u16> = DashSet::new();
    let mut model: HashSet<u16> = HashSet::new();
    for op in ops {
        match op {
            Op::Insert(k) => assert_eq!(set.insert(k), model.insert(k)),
            Op::Remove(k) => assert_eq!(set.remove(&k), model.take(&k)),
            Op::Contains(k) => assert_eq!(set.contains(&k), model.contains(&k)),
            Op::Get(k) => assert_eq!(set.get(&k).map(|r| *r), model.get(&k).copied()),
            Op::RemoveIf(k, t) => {
                let got = set.remove_if(&k, |x| *x >= t);
                let want = if model.contains(&k) && k >= t { model.take(&k) } else { None };
                assert_eq!(got, want);
            }
            Op::Retain(m) => {
                let m = m | 1;
                set.retain(|k| k % m != 0);
                model.retain(|k| k % m != 0);
            }
            Op::Clear => {
                set.clear();
                model.clear();
            }
            Op::ShrinkToFit => set.shrink_to_fit(),
        }
        assert_eq!(set.len(), model.len());
        assert_eq!(set.is_empty(), model.is_empty());
    }
    let mut got: Vec<u16> = set.iter().map(|r| *r).collect();
    let mut want: Vec<u16> = model.into_iter().collect();
    got.sort();
    want.sort();
    assert_eq!(got, want);
});
