#![no_main]

use dashmap::DashMap;
use arbitrary::Arbitrary;
use libfuzzer_sys::fuzz_target;
use std::collections::HashMap;

#[derive(Arbitrary, Debug, Clone, Copy)]
enum Op {
    Insert(u8, u8),
    Remove(u8),
    Get(u8),
    Entry(u8, u8),
    TryGet(u8),
    Iterate,
}

const THREADS: usize = 3;

// Each thread owns the keys k with k % THREADS == thread id (disjoint partitions), so the final
// content is deterministic and checkable against a per-thread model, while the threads still
// contend on the same shards, locks and iterators.
fn key(t: usize, k: u8) -> u16 {
    (k as u16) * THREADS as u16 + t as u16
}

fuzz_target!(|lists: [Vec<Op>; THREADS]| {
    let map: DashMap<u16, u8> = DashMap::new();
    let models: Vec<HashMap<u16, u8>> = std::thread::scope(|s| {
        let handles: Vec<_> = lists
            .iter()
            .enumerate()
            .map(|(t, ops)| {
                let map = &map;
                s.spawn(move || {
                    let mut model = HashMap::new();
                    for op in ops {
                        match *op {
                            Op::Insert(k, v) => {
                                assert_eq!(map.insert(key(t, k), v), model.insert(key(t, k), v))
                            }
                            Op::Remove(k) => assert_eq!(
                                map.remove(&key(t, k)),
                                model.remove(&key(t, k)).map(|v| (key(t, k), v))
                            ),
                            Op::Get(k) => assert_eq!(
                                map.get(&key(t, k)).map(|r| *r),
                                model.get(&key(t, k)).copied()
                            ),
                            Op::Entry(k, v) => {
                                let got = *map.entry(key(t, k)).or_insert(v);
                                assert_eq!(got, *model.entry(key(t, k)).or_insert(v));
                            }
                            Op::TryGet(k) => {
                                // May be Locked under contention; only check when it answers.
                                if let Some(r) = map.try_get(&key(t, k)).try_unwrap() {
                                    assert_eq!(Some(*r), model.get(&key(t, k)).copied());
                                }
                            }
                            Op::Iterate => {
                                for r in map.iter() {
                                    if *r.key() as usize % THREADS == t {
                                        assert_eq!(model.get(r.key()), Some(r.value()));
                                    }
                                }
                            }
                        }
                    }
                    model
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut want: Vec<(u16, u8)> = models.into_iter().flatten().collect();
    let mut got: Vec<(u16, u8)> = map.iter().map(|r| (*r.key(), *r.value())).collect();
    want.sort();
    got.sort();
    assert_eq!(got, want);
});
