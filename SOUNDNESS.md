# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**The hashers give SipHash-1-3 and SipHash-2-4.** This holds for every key, every message and every way to cut the
message into pieces. The contracts are in [`siphasher/src`](siphasher/src), and the hash is defined in
[`siphasher/specs/SipHash.antt`](siphasher/specs/SipHash.antt), which follows the paper. The hashes of 128 bits aren't
in the paper, and that definition follows the program of its authors.

**A map with `BuildHasherDefault<SipHasher13>` is a map.** Rattle's standard library proves that, for each kind of
hasher that gives a key the same number every time. [`siphasher/specs/Lemmas.antt`](siphasher/specs/Lemmas.antt) proves
that this one does.

**The functions never panic, and always end.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate uses `unsafe` or calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is SipHash hard to break without the key? | Nothing. Its authors claim it, and others have studied it. It isn't proved here or in the paper |
| Does the time depend on the key or the message? | Nothing is proved. The code has no branch on either, but the compiler may add one |
| Is the key erased from memory? | No, and the Rust crate doesn't do it either |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does it behave as the Rust crate does? | 36,080 cases give the same results. The contracts say nothing of the crate |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition of the hash.** It is about a page.
  [`siphasher/proofs/Examples.antt`](siphasher/proofs/Examples.antt) has known hashes that the proof checker computes
  from it, among them the one of the paper.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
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
