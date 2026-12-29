#![no_main]

use dashmap::DashMap;
use arbitrary::Arbitrary;
use libfuzzer_sys::fuzz_target;
use std::collections::HashMap;

#[derive(Arbitrary, Debug)]
enum Op {
    Insert(u8, u8),
    Remove(u8),
    Get(u8),
    GetMut(u8, u8),
    EntryOrInsert(u8, u8),
    EntryAndModify(u8, u8),
    Alter(u8, u8),
    RemoveIf(u8, u8),
    Retain(u8),
    Clear,
    ShrinkToFit,
}

fuzz_target!(|ops: Vec<Op>| {
    let map: DashMap<u8, u8> = DashMap::new();
    let mut model: HashMap<u8, u8> = HashMap::new();
    for op in ops {
        match op {
            Op::Insert(k, v) => assert_eq!(map.insert(k, v), model.insert(k, v)),
            Op::Remove(k) => assert_eq!(map.remove(&k), model.remove(&k).map(|v| (k, v))),
            Op::Get(k) => assert_eq!(map.get(&k).map(|r| *r), model.get(&k).copied()),
            Op::GetMut(k, v) => {
                if let Some(mut r) = map.get_mut(&k) {
                    *r = v;
                }
                if let Some(m) = model.get_mut(&k) {
                    *m = v;
                }
            }
            Op::EntryOrInsert(k, v) => {
                let got = *map.entry(k).or_insert(v);
                assert_eq!(got, *model.entry(k).or_insert(v));
            }
            Op::EntryAndModify(k, v) => {
                let got = *map.entry(k).and_modify(|x| *x = x.wrapping_add(v)).or_insert(v);
                let want = *model
                    .entry(k)
                    .and_modify(|x| *x = x.wrapping_add(v))
                    .or_insert(v);
                assert_eq!(got, want);
            }
            Op::Alter(k, d) => {
                map.alter(&k, |_, v| v.wrapping_add(d));
                if let Some(m) = model.get_mut(&k) {
                    *m = m.wrapping_add(d);
                }
            }
            Op::RemoveIf(k, t) => {
                let got = map.remove_if(&k, |_, v| *v >= t);
                let want = match model.get(&k) {
                    Some(v) if *v >= t => model.remove(&k).map(|v| (k, v)),
                    _ => None,
                };
                assert_eq!(got, want);
            }
            Op::Retain(m) => {
                let m = m | 1;
                map.retain(|k, _| k % m != 0);
                model.retain(|k, _| k % m != 0);
            }
            Op::Clear => {
                map.clear();
                model.clear();
            }
            Op::ShrinkToFit => map.shrink_to_fit(),
        }
        assert_eq!(map.len(), model.len());
    }
    let mut got: Vec<(u8, u8)> = map.iter().map(|r| (*r.key(), *r.value())).collect();
    let mut want: Vec<(u8, u8)> = model.into_iter().collect();
    got.sort();
    want.sort();
    assert_eq!(got, want);
});
