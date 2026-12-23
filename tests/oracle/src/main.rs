// Copyright 2026 The phf-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crates `phf`, `phf_shared` and `phf_generator`
//! 0.14.0.
//!
//! The file is numbers in base 10, apart by spaces and line breaks. A case is `KIND COUNT`, then each key, then for each
//! key `g f1 f2` of `phf_shared::hash` with the key 0x0123456789abcdef, then what `generate_hash` gives: the key, the
//! number of displacements and each pair, and the number of places and each one. Then come `QUERIES` lookups: a key,
//! then 1 + its value in a `phf::Map` whose entries are in the order of `map` (with the number of the key as its value),
//! or 0, and then 1 + what `phf::OrderedMap::get_index` gives, or 0.
//!
//! A key of the kinds `s` (text) and `b` (bytes) is its length and its bytes; of `u` (`u64`), `i` (`i32`, as its
//! bits in a `u32`) and `c` (`char`) it is one number. The keys of a case differ.

use phf_shared::PhfHash;
use std::collections::HashSet;
use std::io::Write;

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

#[derive(Clone, PartialEq, Eq, Hash)]
enum Key {
    S(String),
    B(Vec<u8>),
    U(u64),
    I(i32),
    C(char),
}

fn make(r: &mut Random, kind: u8) -> Key {
    match kind {
        b's' => {
            let len = r.below(13) as usize;
            let text: String = (0..len)
                .map(|_| match r.below(8) {
                    0 => '\u{e9}',
                    1 => '\u{4e2d}',
                    _ => (b'a' + r.below(26) as u8) as char,
                })
                .collect();
            Key::S(text)
        }
        b'b' => {
            let len = r.below(20) as usize;
            Key::B((0..len).map(|_| r.below(256) as u8).collect())
        }
        b'u' => Key::U(if r.below(2) == 0 { r.below(1000) } else { r.next() }),
        b'i' => Key::I(if r.below(2) == 0 { r.below(2000) as i32 - 1000 } else { r.next() as i32 }),
        _ => loop {
            if let Some(c) = char::from_u32(r.below(0x11_0000) as u32) {
                break Key::C(c);
            }
        },
    }
}

fn write_key(out: &mut Vec<u8>, key: &Key) {
    match key {
        Key::S(text) => {
            write!(out, "{}", text.len()).unwrap();
            for b in text.as_bytes() {
                write!(out, " {}", b).unwrap();
            }
        }
        Key::B(bytes) => {
            write!(out, "{}", bytes.len()).unwrap();
            for b in bytes {
                write!(out, " {}", b).unwrap();
            }
        }
        Key::U(n) => write!(out, "{}", n).unwrap(),
        Key::I(n) => write!(out, "{}", *n as u32).unwrap(),
        Key::C(c) => write!(out, "{}", *c as u32).unwrap(),
    }
    out.push(b'\n');
}

fn hashes(key: &Key, k: u64) -> phf_shared::Hashes {
    match key {
        Key::S(text) => phf_shared::hash(text.as_str(), &k),
        Key::B(bytes) => phf_shared::hash(bytes.as_slice(), &k),
        Key::U(n) => phf_shared::hash(n, &k),
        Key::I(n) => phf_shared::hash(n, &k),
        Key::C(c) => phf_shared::hash(c, &k),
    }
}

fn generate(keys: &[Key]) -> phf_generator::HashState {
    fn of<T: PhfHash>(list: Vec<T>) -> phf_generator::HashState {
        phf_generator::generate_hash(&list)
    }
    let first = match keys.first() {
        Some(k) => k.clone(),
        None => return of::<u64>(Vec::new()),
    };
    match first {
        Key::S(_) => of(keys.iter().map(|k| if let Key::S(t) = k { t.clone() } else { unreachable!() }).collect()),
        Key::B(_) => of(keys.iter().map(|k| if let Key::B(t) = k { t.clone() } else { unreachable!() }).collect()),
        Key::U(_) => of(keys.iter().map(|k| if let Key::U(t) = k { *t } else { unreachable!() }).collect()),
        Key::I(_) => of(keys.iter().map(|k| if let Key::I(t) = k { *t } else { unreachable!() }).collect()),
        Key::C(_) => of(keys.iter().map(|k| if let Key::C(t) = k { *t } else { unreachable!() }).collect()),
    }
}

// The lookups in a `phf::Map` and a `phf::OrderedMap` made of the state, each value the key's number
fn lookups<K: 'static + Clone, Q: ?Sized + Eq + PhfHash>(
    list: &[K],
    state: &phf_generator::HashState,
    queries: &[K],
    view: fn(&K) -> &Q,
) -> Vec<(usize, usize)>
where
    K: phf_shared::PhfEq<Q>,
{
    let entries: Vec<(K, usize)> = state.map.iter().map(|&i| (list[i].clone(), i)).collect();
    let map: phf::Map<K, usize> = phf::Map {
        key: state.key,
        disps: Box::leak(state.disps.clone().into_boxed_slice()),
        entries: Box::leak(entries.into_boxed_slice()),
    };
    let ordered_entries: Vec<(K, usize)> = list.iter().cloned().enumerate().map(|(i, k)| (k, i)).collect();
    let ordered: phf::OrderedMap<K, usize> = phf::OrderedMap {
        key: state.key,
        disps: Box::leak(state.disps.clone().into_boxed_slice()),
        idxs: Box::leak(state.map.clone().into_boxed_slice()),
        entries: Box::leak(ordered_entries.into_boxed_slice()),
    };
    queries
        .iter()
        .map(|q| (map.get(view(q)).map(|v| v + 1).unwrap_or(0), ordered.get_index(view(q)).map(|v| v + 1).unwrap_or(0)))
        .collect()
}

fn answers(keys: &[Key], state: &phf_generator::HashState, queries: &[Key]) -> Vec<(usize, usize)> {
    macro_rules! of {
        ($v:ident, $map:expr, $view:expr) => {{
            let list: Vec<_> = keys.iter().map(|k| if let Key::$v(t) = k { $map(t) } else { unreachable!() }).collect();
            let qs: Vec<_> = queries.iter().map(|k| if let Key::$v(t) = k { $map(t) } else { unreachable!() }).collect();
            lookups(&list, state, &qs, $view)
        }};
    }
    match keys.first().or(queries.first()) {
        None => Vec::new(),
        Some(Key::S(_)) => {
            let leak = |t: &String| -> &'static str { Box::leak(t.clone().into_boxed_str()) };
            of!(S, leak, |t: &&'static str| -> &str { *t })
        }
        Some(Key::B(_)) => {
            let leak = |t: &Vec<u8>| -> &'static [u8] { Box::leak(t.clone().into_boxed_slice()) };
            of!(B, leak, |t: &&'static [u8]| -> &[u8] { *t })
        }
        Some(Key::U(_)) => of!(U, |t: &u64| *t, |t: &u64| t),
        Some(Key::I(_)) => of!(I, |t: &i32| *t, |t: &i32| t),
        Some(Key::C(_)) => of!(C, |t: &char| *t, |t: &char| t),
    }
}

fn main() {
    let mut r = Random { state: 6330 };
    let mut out: Vec<u8> = Vec::new();
    let mut cases = 0;
    let mut lookups_count = 0;
    let mut keys_count = 0;
    let kinds = [b's', b'b', b'u', b'i', b'c'];
    for round in 0..600 {
        let kind = kinds[round % 5];
        let n = match round % 60 {
            59 => 3000,
            58 => 700,
            57 => 0,
            56 => 1,
            _ => r.below(80) as usize,
        };
        let mut seen = HashSet::new();
        let mut keys = Vec::new();
        while keys.len() < n {
            let k = make(&mut r, kind);
            if seen.insert(k.clone()) {
                keys.push(k);
            }
        }
        let mut queries = Vec::new();
        for _ in 0..(n / 2 + 8) {
            if !keys.is_empty() && r.below(2) == 0 {
                queries.push(keys[r.below(keys.len() as u64) as usize].clone());
            } else {
                queries.push(make(&mut r, kind));
            }
        }
        let state = generate(&keys);
        write!(out, "{} {}\n", kind, n).unwrap();
        for k in &keys {
            write_key(&mut out, k);
        }
        for k in &keys {
            let h = hashes(k, 0x0123_4567_89ab_cdef);
            write!(out, "{} {} {}\n", h.g, h.f1, h.f2).unwrap();
        }
        write!(out, "{} {}", state.key, state.disps.len()).unwrap();
        for &(d1, d2) in &state.disps {
            write!(out, " {} {}", d1, d2).unwrap();
        }
        write!(out, "\n{}", state.map.len()).unwrap();
        for &m in &state.map {
            write!(out, " {}", m).unwrap();
        }
        write!(out, "\n{}\n", queries.len()).unwrap();
        let found = answers(&keys, &state, &queries);
        for (q, (a, b)) in queries.iter().zip(found.iter()) {
            write_key(&mut out, q);
            write!(out, "{} {}\n", a, b).unwrap();
        }
        cases += 1;
        keys_count += n;
        lookups_count += queries.len();
    }
    std::io::stdout().write_all(&out).unwrap();
    eprintln!("{} cases, {} keys, {} lookups", cases, keys_count, lookups_count);
}
