---
name: phf-rattle
description: "Use phf-rattle, proved perfect hash maps for Rattle. Use when Rattle code (.rt files) needs a fixed table of keys, such as keywords, names or codes, that is looked up without collisions, when porting Rust code that uses `phf`, `phf_shared` or `phf_generator`, or when a proof has to say what a lookup in such a table gives."
license: GPL-3.0-only
---

# phf-rattle

Perfect hash maps: the keys are known ahead, and each has a place of its own, so a lookup hashes the key once and looks
at one entry. The hash is SipHash-1-3 with 128 bits, and the tables come from the CHD search of `phf_generator`, so they
are the same as the Rust crate's. Its contracts are proved, so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `phf-rattle`. If there is none, clone `https://github.com/jiayaoqijia/phf-rattle.git` beside
   the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "phf_rattle")
   local_path_override(module_name = "phf_rattle", path = "../phf-rattle")
   ```

3. Add `"@phf_rattle//phf"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Make a map

Rattle has no macros like `phf_map!` and no build scripts. There are two ways instead:

- **Ahead.** `bazel run @phf_rattle//codegen -- NAME KEY...` prints Rattle source with two `static` tables and a
  function `NAME()` that gives the `Map`, each value the key's place on the command line. Put it in a module of the
  project, as [`example/src/colors.rt`](../../example/src/colors.rt) is. Change the printed values, or print the source
  yourself from what `generate_hash` gives, for other values.
- **When the program starts.** Call `generate_hash` on the keys and build the map from its fields:

```rattle
use phf::generator::generate_hash;
use phf::{Map, OrderedMap};

let days = ["mon", "tue", "wed"];
let state = generate_hash(&days);                 // key, disps, and map: for each place, the number of its key
let mut numbered: Vec<(&str, usize)> = Vec::new();
for i in 0..days.len() {
    numbered.push((days[i], i));
}
let week = OrderedMap { key: state.key, disps: state.disps.as_slice(), idxs: state.map.as_slice(), entries: numbered.as_slice() };
let fri = week.get_index(&"wed");                // Some(2)
```

For a `Map`, the entries go in the order of their places: entry `j` is the key `state.map[j]`.

- **Keys** are `&str`, `&[u8]`, all integer types and `char`, hashed as the crate hashes them. A type of your own needs
  `PhfHash`: `phf_hash` writes its bytes as `encoding` says, and `phf_eq` is true exactly for equal keys.
- **The keys have to differ.** For two with the same bytes, `generate_hash` never ends, as in the crate. Use
  `try_generate_hash(keys, tries)` if the keys come from outside: it gives `None` after that many seeds.
- **A map from outside**, with tables of unknown origin, is safe to look up: nothing reads out of bounds, and a lookup
  never gives an entry with another key. It may miss keys that it has, unless `check()` is true.

## Prove with it

`Rattle.phf.specs` has the definitions. `enc` is a key type's `encoding`, such as `K-PhfHash.encoding` in a contract:

| Word | Meaning |
|:--|:--|
| `hashes_of key bytes` | `g`, `f1` and `f2` of SipHash-1-3 of the bytes, keyed by `(0, key)` |
| `place_of key disps len bytes` | The place of the bytes in a table of `len` |
| `Valid enc key disps entries` | Each entry of a `Map` stands at the place of its key |
| `OrderedValid enc key disps idxs entries` | For each entry `i` of an `OrderedMap`, its key's place in `idxs` names `i` |
| `Generated enc keys key disps map` | What the generator gives: the place of each key `i` holds `i` |

After `let r = map.get(&k)`, the facts are `known.get.ensures.entry` (whatever it gives is the value of an entry with
the key `k`) and `known.get.ensures.found` (if the map is `Valid`, it gives the value of each entry with that key). The
same two come with `get_entry`, `get_key`, `contains_key`, `Set::contains` and the lookups of `OrderedMap`.
`known.check.ensures.value` turns a `true` from `check()` into `Valid` or `OrderedValid`.

`Rattle.phf.specs.Lemmas.Maps` has laws for callers:

| Lemma | Says |
|:--|:--|
| `valid-distinct enc key disps entries i j a b valid at_a at_b same` | In a `Valid` map, two entries with the same key are one: `i ≡ j` |
| `ordered-distinct …` | The same for an `OrderedMap` |
| `generated-ordered …` | What the generator gives is an `OrderedValid` map of the keys in their order |

[`example/proofs/Lib.antt`](../../example/proofs/Lib.antt) uses `valid-distinct`.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
