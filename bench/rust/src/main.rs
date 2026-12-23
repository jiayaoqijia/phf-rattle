// Copyright 2026 The phf-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the generator and lookups. This one runs the Rust crates; bench/src runs the same loops with the port.

use std::hint::black_box;
use std::time::Instant;

use phf::Map;
use phf_generator::{generate_hash, HashState};

fn generate(keys: &[&str]) -> HashState {
    generate_hash(keys)
}

fn leak<T>(v: Vec<T>) -> &'static [T] {
    Box::leak(v.into_boxed_slice())
}

fn lookups(keys: &[&str], queries: &[&str], rounds: usize) -> (u64, usize) {
    let state = generate_hash(keys);
    let entries: Vec<(&'static str, usize)> =
        state.map.iter().map(|&i| (&*Box::leak(keys[i].to_string().into_boxed_str()), i)).collect();
    let map: Map<&'static str, usize> = Map { key: state.key, disps: leak(state.disps.clone()), entries: leak(entries) };
    let mut best = u64::MAX;
    let mut found = 0;
    for _ in 0..RUNS {
        let start = Instant::now();
        found = 0;
        for _ in 0..rounds {
            for q in queries {
                if black_box(map.get(black_box(*q))).is_some() {
                    found += 1;
                }
            }
        }
        let took = start.elapsed().as_nanos() as u64 * 10 / (rounds * queries.len()) as u64;
        if took < best {
            best = took;
        }
    }
    (best, found / rounds)
}

fn lookups_u64(keys: &[u64], queries: &[u64], rounds: usize) -> (u64, usize) {
    let state = generate_hash(keys);
    let entries: Vec<(u64, usize)> = state.map.iter().map(|&i| (keys[i], i)).collect();
    let map: Map<u64, usize> = Map { key: state.key, disps: leak(state.disps.clone()), entries: leak(entries) };
    let mut best = u64::MAX;
    let mut found = 0;
    for _ in 0..RUNS {
        let start = Instant::now();
        found = 0;
        for _ in 0..rounds {
            for q in queries {
                if black_box(map.get(black_box(q))).is_some() {
                    found += 1;
                }
            }
        }
        let took = start.elapsed().as_nanos() as u64 * 10 / (rounds * queries.len()) as u64;
        if took < best {
            best = took;
        }
    }
    (best, found / rounds)
}

fn texts(n: usize, seed: u64) -> Vec<String> {
    let mut state = seed;
    let mut out = Vec::new();
    for i in 0..n {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        out.push(format!("key-{}-{}", i, state >> 40));
    }
    out
}

const RUNS: usize = 5;

fn strings(n: usize) {
    let held = texts(n, 20261223);
    let keys: Vec<&str> = held.iter().map(|s| s.as_str()).collect();
    let misses_held = texts(n, 6330);
    let mut queries: Vec<&str> = Vec::new();
    for i in 0..n {
        queries.push(keys[i]);
        queries.push(misses_held[i].as_str());
    }
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        let state = black_box(generate(&keys));
        let took = start.elapsed().as_nanos() as u64;
        black_box(&state);
        if took < best {
            best = took;
        }
    }
    println!("generate {:>6} strings              {:>10} us", n, best / 1000);
    let rounds = 2_000_000 / queries.len() + 1;
    let found = lookups(&keys, &queries, rounds);
    println!("lookup in {:>6} strings, half found {:>10}.{} ns ({} found)", n, found.0 / 10, found.0 % 10, found.1);
}

fn numbers(n: usize) {
    let mut keys: Vec<u64> = Vec::new();
    let mut state: u64 = 42;
    for _ in 0..n {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        keys.push(state);
    }
    let mut queries: Vec<u64> = Vec::new();
    for i in 0..n {
        queries.push(keys[i]);
        queries.push(keys[i] ^ 1);
    }
    let rounds = 2_000_000 / queries.len() + 1;
    let found = lookups_u64(&keys, &queries, rounds);
    println!("lookup in {:>6} u64s, half found    {:>10}.{} ns ({} found)", n, found.0 / 10, found.0 % 10, found.1);
}

pub fn all() {
    strings(100);
    strings(1000);
    strings(10000);
    numbers(1000);
}

fn main() {
    all();
}
