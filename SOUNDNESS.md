# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**The hash is SipHash-1-3 with 128 bits, keyed as the crate keys it.** `hash` gives the three numbers `g`, `f1` and `f2`
of the digest of the key's bytes, and each kind of key is hashed as the definition in
[`phf/specs/Lib.antt`](phf/specs/Lib.antt) says. SipHash itself is the one of
[siphasher-rattle](siphasher), and its definition is in [`siphasher/specs`](siphasher/specs).

**A lookup never gives a wrong entry.** Whatever `get_entry`, `get`, `get_key`, `contains_key`, `Set::contains` and the
lookups of `OrderedMap` give is an entry of that map with the key that was asked for. That holds for any map, also one
whose tables were made by hand and are wrong.

**In a map that is right, a lookup finds every key that it has.** A map is right if each entry stands at the place of
its key, which `Valid` and `OrderedValid` define. `check` says whether a map is right, and is proved to say so only if it
is.

**What the generator gives is right.** `generate_hash` and `try_generate_hash` check the tables of each try before they
give them, and the check is proved: each key's place names that key.

**No index is out of bounds, and nothing overflows**, in every function, also for wrong tables from outside. A map with no
displacements or no entries finds nothing.

**Every function ends and nothing panics, except `generate_hash`.** The crate root has `#![total]`, and each loop has a
measure that shrinks. `generate_hash` tries one seed after another until one works, as the crate does, so it is
marked `total_if { ⊥ }`: it may run for ever. `try_generate_hash` takes a number of tries and always ends.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `codegen`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised
memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate has an `unsafe` block, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Does the search for displacements end? | Not proved, and not provable for every set of keys. Its result is checked, so a wrong one is never given |
| Does the generator give the same tables as the crate? | The tests compare them for 600 sets of keys. The contracts say only that they are right |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does the time depend on the data? | Yes. The keys are compared byte by byte, and SipHash with a key of 0 and a known seed is no secret |
| What if two keys have the same bytes? | The generator never finds tables for them, as in the crate. `try_generate_hash` gives `None` then |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definitions of the hash and of a right map.** They are about 60 lines in
  [`phf/specs/Lib.antt`](phf/specs/Lib.antt).
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **The equality of keys.** `PhfHash::phf_eq` has to be true exactly for equal keys, and the trait asks for a proof.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
