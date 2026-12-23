// Copyright 2026 The phf-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer: the hashes of the keys,
// the tables that the generator makes, and the lookups in a `Map` and an `OrderedMap`. The first lines of tests/oracle
// say how to read it.

use phf::generator::{generate_hash, HashState};
use phf::shared::{hash, PhfHash};
use phf::{Map, OrderedMap};

struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn number(&mut self) -> u64 {
        while self.at < self.data.len() && (self.data[self.at] == b' ' || self.data[self.at] == b'\n') {
            self.at += 1;
        }
        let mut value: u64 = 0;
        while self.at < self.data.len() && self.data[self.at] != b' ' && self.data[self.at] != b'\n' {
            value = value * 10 + (self.data[self.at] - b'0') as u64;
            self.at += 1;
        }
        value
    }

    fn bytes(&mut self) -> Vec<u8> {
        let n = self.number() as usize;
        let mut out = Vec::new();
        for _ in 0..n {
            out.push(self.number() as u8);
        }
        out
    }
}

struct Tally {
    passed: usize,
    failed: usize,
}

impl Tally {
    fn check(&mut self, ok: bool, what: &str, case: usize) {
        if ok {
            self.passed += 1;
        } else {
            self.failed += 1;
            if self.failed < 20 {
                println!("wrong: {} in case {}", what, case);
            }
        }
    }
}

// Compares the hashes of the keys and the tables that the generator makes.
fn tables<K: PhfHash>(r: &mut Reader, keys: &[K], t: &mut Tally, case: usize) -> HashState {
    for k in keys {
        let h = hash(k, &0x0123_4567_89ab_cdef);
        let g = r.number();
        let f1 = r.number();
        let f2 = r.number();
        t.check(h.g as u64 == g && h.f1 as u64 == f1 && h.f2 as u64 == f2, "hash", case);
    }
    let key = r.number();
    let mut disps = Vec::new();
    let count = r.number() as usize;
    for _ in 0..count {
        let d1 = r.number() as u32;
        let d2 = r.number() as u32;
        disps.push((d1, d2));
    }
    let mut map = Vec::new();
    let places = r.number() as usize;
    for _ in 0..places {
        map.push(r.number() as usize);
    }
    let state: HashState = generate_hash(keys);
    t.check(state.key == key && state.disps == disps && state.map == map, "tables", case);
    state
}

// Compares the lookups, each with 1 + the value or 0 for the `Map`, and the same for the `OrderedMap`.
fn lookups<K: PhfHash + Copy>(keys: &[K], state: &HashState, queries: &[(K, usize, usize)], t: &mut Tally, case: usize) {
    let entries: Vec<(K, usize)> = state.map.iter().map(|&i| (keys[i], i)).collect();
    let numbered: Vec<(K, usize)> = keys.iter().enumerate().map(|(i, &k)| (k, i)).collect();
    let m = Map { key: state.key, disps: &state.disps, entries: &entries };
    let o = OrderedMap { key: state.key, disps: &state.disps, idxs: &state.map, entries: &numbered };
    t.check(m.check() && o.check(), "check", case);
    for &(q, want_map, want_ordered) in queries {
        let got_map = match m.get(&q) {
            Some(v) => v + 1,
            None => 0,
        };
        let got_ordered = match o.get_index(&q) {
            Some(i) => i + 1,
            None => 0,
        };
        t.check(got_map == want_map && got_ordered == want_ordered, "lookup", case);
        t.check(m.contains_key(&q) == (want_map != 0), "contains_key", case);
    }
}

// The queries of a case: each key, then the two answers
fn queries<K>(r: &mut Reader, read: &mut dyn FnMut(&mut Reader) -> K) -> Vec<(K, usize, usize)> {
    let n = r.number() as usize;
    let mut out = Vec::new();
    for _ in 0..n {
        let q = read(r);
        let a = r.number() as usize;
        let b = r.number() as usize;
        out.push((q, a, b));
    }
    out
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(p) => p,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(d) => d,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut r = Reader { data: &data, at: 0 };
    let mut t = Tally { passed: 0, failed: 0 };
    let mut case = 0;
    loop {
        let kind = r.number() as u8;
        if r.at >= data.len() {
            break;
        }
        let n = r.number() as usize;
        match kind {
            b's' | b'b' => {
                let mut lists: Vec<Vec<u8>> = Vec::new();
                for _ in 0..n {
                    lists.push(r.bytes());
                }
                if kind == b's' {
                    let texts: Vec<String> = lists.into_iter().map(|b| String::from_utf8(b).unwrap()).collect();
                    let keys: Vec<&str> = texts.iter().map(|s| s.as_str()).collect();
                    let state = tables(&mut r, &keys, &mut t, case);
                    let read: Vec<(Vec<u8>, usize, usize)> = queries(&mut r, &mut |r: &mut Reader| r.bytes());
                    let held: Vec<(String, usize, usize)> =
                        read.into_iter().map(|(q, a, b)| (String::from_utf8(q).unwrap(), a, b)).collect();
                    let qs: Vec<(&str, usize, usize)> = held.iter().map(|(q, a, b)| (q.as_str(), *a, *b)).collect();
                    lookups(&keys, &state, &qs, &mut t, case);
                } else {
                    let keys: Vec<&[u8]> = lists.iter().map(|s| s.as_slice()).collect();
                    let state = tables(&mut r, &keys, &mut t, case);
                    let held: Vec<(Vec<u8>, usize, usize)> = queries(&mut r, &mut |r: &mut Reader| r.bytes());
                    let qs: Vec<(&[u8], usize, usize)> = held.iter().map(|(q, a, b)| (q.as_slice(), *a, *b)).collect();
                    lookups(&keys, &state, &qs, &mut t, case);
                }
            }
            b'u' => {
                let keys: Vec<u64> = (0..n).map(|_| r.number()).collect();
                let state = tables(&mut r, &keys, &mut t, case);
                let qs = queries(&mut r, &mut |r: &mut Reader| r.number());
                lookups(&keys, &state, &qs, &mut t, case);
            }
            b'i' => {
                let keys: Vec<i32> = (0..n).map(|_| r.number() as u32 as i32).collect();
                let state = tables(&mut r, &keys, &mut t, case);
                let qs = queries(&mut r, &mut |r: &mut Reader| r.number() as u32 as i32);
                lookups(&keys, &state, &qs, &mut t, case);
            }
            _ => {
                let keys: Vec<char> = (0..n).map(|_| char::from_u32(r.number() as u32).unwrap()).collect();
                let state = tables(&mut r, &keys, &mut t, case);
                let qs = queries(&mut r, &mut |r: &mut Reader| char::from_u32(r.number() as u32).unwrap());
                lookups(&keys, &state, &qs, &mut t, case);
            }
        }
        case += 1;
    }
    println!("vector_test: {} cases, {} passed, {} failed", case, t.passed, t.failed);
    if t.failed > 0 {
        std::process::exit(1);
    }
}
