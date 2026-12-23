// Copyright 2026 The phf-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Prints Rattle source for a map of the keys on the command line, as constant data: the crate builds it with a macro
// or a build script, and Rattle has neither, so this program writes it ahead. The first argument names the function,
// and each key's value is its place on the command line, from 0.
//
//     bazel run //codegen -- colors red green blue > colors.rt

use phf::generator::generate_hash;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        println!("usage: codegen NAME KEY...");
        std::process::exit(2);
    }
    let name = args[1].as_str();
    let keys: Vec<&str> = args[2..].iter().map(|s| s.as_str()).collect();
    let state = generate_hash(&keys);
    let upper = name.to_uppercase();
    println!("// Written by phf-rattle's codegen: `codegen {}`.", args[1..].join(" "));
    println!("// Each value is the key's place on the command line.");
    println!();
    println!("use phf::Map;");
    println!();
    println!("static {}_DISPS: [(u32, u32); {}] = [", upper, state.disps.len());
    for &(d1, d2) in &state.disps {
        println!("    ({}, {}),", d1, d2);
    }
    println!("];");
    println!();
    println!("static {}_ENTRIES: [(&str, usize); {}] = [", upper, state.map.len());
    for &i in &state.map {
        println!("    ({:?}, {}),", keys[i], i);
    }
    println!("];");
    println!();
    println!("/// The map, with its tables in the order of their places");
    println!("pub fn {}() -> Map<'static, &'static str, usize> {{", name);
    println!("    Map {{ key: {}, disps: &{}_DISPS, entries: &{}_ENTRIES }}", state.key, upper, upper);
    println!("}}");
}
