<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">phf-rattle</h1>

<p align="center">
  <strong>Perfect hash maps, proved correct</strong>
  <br />
  The Rust crates <a href="https://github.com/rust-phf/rust-phf"><code>phf</code>, <code>phf_shared</code> and <code>phf_generator</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20phf%200.14.0-129%2C702%20checks-blue" alt="tested against phf 0.14.0: 129,702 checks" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/rust-phf/rust-phf"><img src="https://img.shields.io/badge/port%20of-phf-dea584?logo=rust&amp;logoColor=white" alt="port of: phf" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **Proved:** a lookup gives only an entry with the key that was asked for, in every map, also one with wrong tables.
> In a map that is right, it finds each key that the map has, so it gives `None` exactly when no entry has the key.
> `check` says that a map is right only if it is. What the generator gives is right: each key's place names that key.
> The hash is SipHash-1-3 with 128 bits of each key's bytes, as the definition says. Nothing reads out of bounds or
> overflows, and every function ends without a panic, except `generate_hash`.
>
> **Not proved:** that the search for displacements finds some. It can't be for every set of keys, and for two keys
> with the same bytes it never does. `generate_hash` tries one seed after another, as the crate does, and may run for
> ever; `try_generate_hash` stops after a number of seeds. That the tables are the same as the crate's is
> [tested](#tests) only.
>
> **Missing:** the macros `phf_map!` and `phf_set!`, and the build scripts of `phf_codegen`, since Rattle has neither.
> [`codegen`](codegen) prints a map as Rattle source instead, or a program calls the generator when it starts.
> `OrderedSet`, the iterators by key or by value, `Debug` and `Index` are missing too.

A perfect hash map is made for keys that are known ahead, such as keywords or the names of a protocol's fields. Each key
gets a place of its own, so a lookup hashes the key once, looks at one entry, and compares one key. There are no
collisions to walk through. This library looks up such maps and makes their tables, with the crate's algorithm, its
seeds and its hash, so the tables are the same as those that the Rust crate makes for the same keys.

```rust
use phf::generator::generate_hash;
use phf::Map;

let keys = ["red", "green", "blue"];
let state = generate_hash(&keys);                  // key, disps, and for each place the number of its key
let mut entries: Vec<(&str, usize)> = Vec::new();
for &i in state.map.iter() {
    entries.push((keys[i], i));
}
let colors = Map { key: state.key, disps: state.disps.as_slice(), entries: entries.as_slice() };

assert!(colors.get(&"green") == Some(&1));
assert!(colors.get(&"pink") == None);
assert!(colors.check());
```

| Claim | Basis |
|:--|:--|
| A lookup gives exactly the entry with that key, or `None` if there is none, in a map that is right; the generator makes only maps that are right | **Proved**, for every input |
| Every function ends, nothing panics or overflows, and no index is out of bounds, except that `generate_hash` may not end (`#![total]` at the crate root) | **Proved** |
| The hashes, the tables and the lookups are those of the Rust crates, in 129,702 checks | **Tested** |
| A lookup takes 0.64 to 0.9 times the time of the Rust crate's, and making the tables 1.25 to 1.5 times as long | **Measured**, on one machine |

**Related work.** As far as we know, nobody else has a perfect hash map in Rattle. Rattle's own compiler finds its
keywords in a fixed table, which isn't CHD.

## Features

- **Lookups** in a `Map`, a `Set` and an `OrderedMap`: `get`, `get_key`, `get_entry`, `contains_key` and `contains`,
  `len`, `is_empty`, `entries`, and for an `OrderedMap` also `get_index` and `index`.
- **The generator** of `phf_generator`: `generate_hash`, the search of CHD with displacements, the same seeds and the
  same order. `try_generate_hash` stops after a number of seeds.
- **The hash** of `phf_shared`: `hash`, `displace` and `get_index`, with SipHash-1-3 from [siphasher-rattle](siphasher).
- **Keys** of every kind that the crate hashes: `&str`, `&[u8]`, every integer type and `char`. A type of your own
  implements `PhfHash`, with a proof that `phf_eq` is equality.
- **`check`**, which says whether a map from outside is right.
- **[`codegen`](codegen)**, which prints a map as Rattle source with `static` tables.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`, and Rust 1.85 or later for the comparison with the crates. Rattle has no package manager and no binary
release, so build its compiler from source first. That takes four to six hours, needs [rustup](https://rustup.rs) and
32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/phf-rattle.git
cd phf-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crates, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release > ../vectors/phf.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/phf.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take a few minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "phf_rattle")
local_path_override(module_name = "phf_rattle", path = "../phf-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@phf_rattle//phf",
    ],
)
```

To write a map ahead, as `phf_map!` would, print it and put it in a module of your project:

```bash
bazel run @phf_rattle//codegen -- colors red green blue > src/colors.rt
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. This is the definition that the
contracts rest on, from [`phf/specs/Lib.antt`](phf/specs/Lib.antt). A key is the list of its bytes, as its type's
`encoding` gives it, and every number is taken in 32 bits as in the crate:

```
sip key bytes = SipHash-1-3, 128 bits, of the bytes, keyed by (0, key)

hashes_of key bytes = g  = (sip key bytes).h1 / 2 ^ 32 % 2 ^ 32
                      f1 = (sip key bytes).h1 % 2 ^ 32
                      f2 = (sip key bytes).h2 % 2 ^ 32

displace f1 f2 d1 d2 = d2 + f1 * d1 + f2                       -- in 32 bits

place h disps len = displace h.f1 h.f2 (disps at h.g % length disps) % len

Valid enc key disps entries =                                   -- each entry stands at the place of its key
    for each entry j with key k:  place (hashes_of key (enc k)) disps (length entries) ≡ j

Generated enc keys key disps map =                              -- what the generator gives
    length map ≡ length keys,  and for each key i:  map at (place of key i) ≡ i
```

```mermaid
flowchart LR
    src["<b>phf/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>phf/specs</b><br/>the hash, and a right map"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>phf/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `hash` | `g`, `f1` and `f2` of SipHash-1-3 of the key's bytes |
| `PhfHash::phf_hash` | Writes the key's `encoding` into the hasher: a text or a slice as its length in 8 bytes and then its bytes, an integer in little endian, a `usize` or an `isize` in 8 bytes, a `char` in 4 |
| `PhfHash::phf_eq` | True exactly when the keys are equal |
| `displace`, `get_index` | `displace` and `place` of the definition |
| `Map::get_entry`, `get`, `get_key`, `contains_key` | Whatever they give is an entry of the map with that key. If the map is `Valid`, they give the entry of each key that it has. So in such a map, `None` means that no entry has the key |
| `Set::get_key`, `contains` | The same |
| `OrderedMap::get_index`, `get_entry`, `get`, `get_key`, `contains_key` | The same, where `get_index` gives the number of the entry, for a map that is `OrderedValid` |
| `OrderedMap::index` | The entry with that number, or `None` past the end |
| `Map::check`, `Set::check`, `OrderedMap::check` | True only if the map is right |
| `generate_hash`, `try_generate_hash` | What they give is `Generated` for the keys |

Nothing reads out of bounds, also for tables that are wrong, and a map without displacements or entries finds nothing.
Every function ends and nothing panics, except `generate_hash`, which may not end. The crate root has `#![total]`.
[`phf/specs/Lemmas/Maps.antt`](phf/specs/Lemmas/Maps.antt) has laws for callers:

| Lemma | Says |
|:--|:--|
| `valid-distinct` | In a `Valid` map, two entries with the same key are one |
| `ordered-distinct` | The same for an `OrderedValid` map |
| `generated-ordered` | What the generator gives is an `OrderedValid` map of the keys in their order |

[`example`](example) uses the first one for a function that tells whether two entries have the same key.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the ones in [`phf/src`](phf/src), and the definition above.
- **SipHash**, as [siphasher-rattle](siphasher) defines it, and the tests compare with the crate.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes or what can be learnt from its timing. A program can still end
because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 565 | 190 | 320 |

The search for displacements is most of the code and needs no proof beyond its bounds, since what it finds is checked.
Most of the proofs are about hashing: that each kind of key writes the bytes of its `encoding`. The lookups needed a few
lemmas each, that an entry at a place is the one that `Valid` puts there.

## Design

**Looking up.** The key's hash picks a pair of displacements, which move it to its place. One entry is read there, and
its key is compared:

```mermaid
flowchart LR
    key["key"] --> sip["<b>SipHash-1-3</b><br/>g, f1, f2"]
    sip -- "g % buckets" --> d["displacements<br/>(d1, d2)"]
    d --> place["<b>d2 + f1 · d1 + f2</b><br/>% entries"]
    sip --> place
    place --> entry["the entry there"]
    entry --> eq{"same key?"}
    eq -- "yes" --> some["Some(entry)"]
    eq -- "no" --> none["None"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class sip,place step
    class some done
```

**Making the tables.** The keys go into buckets of about three, by `g`. The largest buckets come first, and each takes
the first `(d1, d2)` that put all its keys on places that are still free. If a bucket finds none, the next seed of the
hash is tried. When all buckets have their places, the whole result is checked once more, and the proof is about that
check, so the search can be as clever as it likes:

```mermaid
flowchart LR
    keys["keys"] --> seed["<b>next seed</b><br/>wyrand"]
    seed --> buckets["buckets by g,<br/>largest first"]
    buckets --> try["<b>try d1, d2</b><br/>until all its keys are free"]
    try -- "a bucket finds none" --> seed
    try -- "all placed" --> check{"<b>checked</b>"}
    check -- "right" --> out["key, disps, map"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class seed,try,check step
    class out done
```

The fields of the maps are public, as in the crate, so that tables can be written as constant data. A lookup therefore
can't assume that they are right, and it reads only places that it has tested against the lengths. Its contract still
holds for such a map: what it gives has the key.

## API

| Part | Available |
|:--|:--|
| `Map<'a, K, V>` | Fields `key`, `disps`, `entries`; `new`, `len`, `is_empty`, `get`, `get_key`, `get_entry`, `contains_key`, `entries`, `check` |
| `Set<'a, T>` | Field `map`; `len`, `is_empty`, `get_key`, `contains`, `entries`, `check` |
| `OrderedMap<'a, K, V>` | Fields `key`, `disps`, `idxs`, `entries`; `len`, `is_empty`, `get_index`, `index`, `get`, `get_key`, `get_entry`, `contains_key`, `entries`, `check` |
| `phf::shared` | `PhfHash`, `Hashes`, `HashKey`, `hash`, `displace`, `get_index` |
| `phf::generator` | `HashState`, `generate_hash`, `try_generate_hash` |

The paths follow the crates: `phf_shared::hash` is `phf::shared::hash`, and `phf_generator::generate_hash` is
`phf::generator::generate_hash`. A lookup takes the key's own type, so `map.get(&"red")` for a map of `&str`.

### What is missing

- The macros `phf_map!`, `phf_set!`, `phf_ordered_map!` and `phf_ordered_set!`, and `phf_codegen`. Use
  [`codegen`](codegen), or the generator when the program starts.
- `OrderedSet`.
- `PhfBorrow`: a map of `&str` can't be looked up with a `String` but with its `as_str()`.
- The iterators: `entries` gives the slice of entries, and a `for` loop goes through it. `keys` and `values` are missing.
- `Debug`, `Index`, `IntoIterator`, and keys of `bool`, arrays, tuples and `UniCase`.
- `generate_hash_with_hash_fn`.

## Use it with an AI model

[`skills/phf-rattle`](skills/phf-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/phf-rattle
/plugin install phf-rattle@phf-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/phf-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Map the names of HTTP methods to their numbers with a table written ahead, and prove that an unknown name gives none.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`phf/src`](phf/src) | The code, with its contracts |
| [`phf/specs`](phf/specs) | The definitions of the hash and of a right map, and laws for callers |
| [`phf/proofs`](phf/proofs) | The proofs |
| [`siphasher`](siphasher) | SipHash, from siphasher-rattle |
| [`codegen`](codegen) | A program that prints a map as Rattle source |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crates |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 600 sets of keys, with 59,592 keys and 34,455 lookups in all, and compares each answer with
what the Rust crates 0.14.0 gave: the three numbers of each key's hash, the key, the displacements and the places that
`generate_hash` makes, and what `Map::get`, `contains_key` and `OrderedMap::get_index` give. That is 129,702 checks.
The keys are texts of up to 12 characters with some of two and three bytes, slices of bytes of up to 19, `u64`, `i32`
and `char`, in sets of 0, 1, up to 80, 700 and 3,000 keys. Half the lookups are of keys that the map doesn't have. The
[quickstart](#quickstart) has the commands.

<details>
<summary><b>Eleven planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- `get_entry` always gives `None`
- `get_entry` gives the entry at the key's place without comparing the key
- the hash takes its two keys the other way round
- `g` is the low half of the hash, like `f1`
- `displace` multiplies `d1` by `f2`, and adds `f1`
- `phf_eq` of two texts compares only their lengths
- `Set::contains` says the opposite
- `OrderedMap::get_index` gives the place, not the number of the entry
- `Map::check` doesn't look at the last entry
- the generator's check doesn't look at the last key
- `get_index` picks the displacements by `g % len`, not by the number of displacements

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it. Taking away the test that a place is below the number of entries
was accepted, and rightly: the place is proved to be below it.

</details>

## Benchmarks

One call, and the lower the better. `Rust` is `phf` and `phf_generator` 0.14.0, compiled by rustc 1.97 with LTO. The
keys are texts such as `key-17-5501934`, and half of the lookups are of keys that the map doesn't have.

| Call | Keys | This crate | Rust |
|:--|--:|--:|--:|
| `generate_hash` | 100 | 53 µs | **35 µs** |
| | 1,000 | 757 µs | **573 µs** |
| | 10,000 | 12.9 ms | **10.3 ms** |
| `Map::get`, texts | 100 | **68.7 ns** | 108 ns |
| | 1,000 | **72.8 ns** | 86.3 ns |
| | 10,000 | **96.7 ns** | 118 ns |
| `Map::get`, `u64` | 1,000 | **35.8 ns** | 40.0 ns |

These are the best of 5 runs on a shared cloud machine (Intel Xeon at 2.2 GHz) that was busy with other builds, so
small differences mean little. The generator is most likely slower because each read is tested against its length, and the tables
are checked once more at the end. `bazel run //bench` and `cargo run --release` in `bench/rust` run the same loops.

## FAQ

### Can I use it for keys and other secrets?

No. The hash has a key that is written in the map, and SipHash with a known key protects against nothing. The time of a
lookup depends on the key that is looked up and on the keys in the map. Nothing is proved about timing.

### Can someone make my map slow?

No. A lookup hashes the key once and compares one entry, whatever the key. Making the map is another matter: the keys
are chosen by you, ahead.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `phf` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //phf:phf.dev` is faster than a build and lists the goals that
are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/phf-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

phf-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change and
share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The interface and the algorithm follow [`phf`, `phf_shared` and `phf_generator`](https://github.com/rust-phf/rust-phf),
copyright (c) 2014-2022 Steven Fackler and Yuki Okushi, which are under the MIT license. Its authors have no part in
this port. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
