# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crates `phf`, `phf_shared` and `phf_generator`

Copyright (c) 2014-2022 Steven Fackler and Yuki Okushi, under the [MIT](licenses/phf/LICENSE) license.

| Files | Follow |
|:--|:--|
| `phf/src/map.rt`, `set.rt`, `ordered_map.rt` | The interface of `phf` 0.14.0: the names of the types, their fields and their methods |
| `phf/src/shared.rt` | `phf_shared` 0.14.0: how a key is hashed, `displace` and `get_index` |
| `phf/src/generator.rt` | `phf_generator` 0.14.0: the search for displacements, with its constants, its order of buckets and its seeds |

`tests/oracle` and `bench/rust` depend on the crates, and `cargo` downloads them. No copy of them is in this repository.

## The Rust crate `fastrand`

The seeds of the generator come from wyrand, as `fastrand` 2.5.0 draws them, by Stjepan Glavina and its other authors,
under the MIT or Apache-2.0 license. The constants and the steps are in `next_key` of `phf/src/generator.rt`. wyrand is
by Wang Yi, under the Unlicense.

## siphasher-rattle

The folder [`siphasher`](siphasher) is a copy of siphasher-rattle, a port of the Rust crate `siphasher` 1.0.5 by Frank
Denis, under the [MIT or Apache-2.0](licenses/siphasher) license. SipHash is by Jean-Philippe Aumasson and Daniel J.
Bernstein.

## The algorithm

CHD, "hash, displace and compress", is by Djamal Belazzougui, Fabiano C. Botelho and Martin Dietzfelbinger (ESA 2009).
The crate's version of it is followed here.

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
