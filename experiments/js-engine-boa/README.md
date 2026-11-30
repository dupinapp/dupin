# Boa against QuickJS-ng

Should extensions run on [Boa](https://github.com/boa-dev/boa), a JavaScript engine
written in Rust, instead of QuickJS-ng? **No.** At every compiler level tried, Boa is
larger and slower, and it lacks the limits and the bytecode Dupin's runtime is built on.
Dupin does not depend on Boa after this experiment.

```sh
nix develop -c nu experiments/js-engine-boa/measure.nu
```

Run it on an Apple silicon Mac. It builds nine variants, then measures them one at a
time, in about a quarter of an hour. `--samples` (default 2,000) sets the calls per mode
and `--cold-runs` (default 200) the fresh processes per mode.

## Method

[`bench`](bench) is a standalone crate with one binary per engine and a baseline without
one, so an engine's size is its stripped binary less the baseline built at the same
level. It pins `boa_engine` 0.22.0 without default features and `rquickjs` 0.14.0, which
Dupin ships. QuickJS-ng varies the level of its C code alone; Boa is Rust, so the whole
profile's level varies.

The workload and the containment cases are those of
[the QuickJS-ng experiment](../js-runtime/README.md): a module that scores 400
candidates and returns 50 rows. As in Dupin, each call has a fresh engine, with
QuickJS-ng limited to a 16 MiB heap, a 512 KiB stack and 100 ms. The total covers
setup, loading the module, the call, reading the rows and teardown.

Boa has none of those three limits, so it runs with what it does offer: 1,000,000 loop
iterations, its default recursion limit and a 16 MiB buffer limit. Both engines stop
after 10,000 promise jobs. A containment case passes when it ends without a crash within
110 ms, with a peak footprint at most 24 MiB over idle. The parent kills a child after
10 s or above 2 GiB.

Two choices help Boa. `Module::namespace` in 0.22.0 kept about
250 KiB per dropped context alive through a forced collection, so the bench reads
`search` from a global instead, which does not. One variant uses mimalloc.

## Results

The run is in [`results/2026-11-30-aarch64-darwin.json`](results/2026-11-30-aarch64-darwin.json),
on an M5 Max with macOS 27.2.1 and a one-minute load average of 4.5–6.4. Times are in
milliseconds, p50 unless stated.

| Variant, module                          | Binary increase | ZIP increase | Total p50 / p95 | Load | Call | Call, reused engine | Cold start to rows |
| ---------------------------------------- | --------------: | -----------: | --------------: | ---: | ---: | ------------------: | -----------------: |
| QuickJS-ng `-Oz`, bytecode               |       671,440 B |    390,488 B |     1.41 / 1.54 | 0.52 | 0.73 |                0.72 |               1.64 |
| QuickJS-ng `-Os`, bytecode               |       817,712 B |    418,929 B |     0.83 / 1.53 | 0.32 | 0.38 |                0.37 |               1.07 |
| QuickJS-ng `-O2`, bytecode               |     1,098,192 B |    531,415 B |     0.69 / 0.73 | 0.28 | 0.32 |                0.32 |               0.95 |
| **QuickJS-ng `-O3`, bytecode** (shipped) |     1,147,728 B |    553,249 B |     0.72 / 1.09 | 0.29 | 0.34 |                0.33 |               1.02 |
| QuickJS-ng `-O3`, source                 |     1,147,728 B |    553,249 B |     1.31 / 1.44 | 0.88 | 0.34 |                0.34 |               1.73 |
| Boa `-Oz`, source                        |     3,259,552 B |  1,576,986 B |    8.55 / 11.38 | 4.62 | 3.48 |                3.65 |               9.25 |
| Boa `-Os`, source                        |     4,815,552 B |  1,936,779 B |     4.11 / 4.42 | 2.38 | 1.47 |                1.62 |               4.97 |
| Boa `-O2`, source                        |     6,186,896 B |  2,560,412 B |     3.85 / 4.92 | 2.25 | 1.33 |                1.37 |               4.63 |
| Boa `-O3`, source                        |     6,748,384 B |  2,755,380 B |     3.59 / 3.94 | 2.15 | 1.21 |                1.32 |               4.41 |
| Boa `-O3` and mimalloc, source           |     6,933,088 B |  2,831,610 B |     3.47 / 4.09 | 2.05 | 1.21 |                1.34 |               3.98 |

- **Size**: Boa's smallest build adds 2.8 times what shipped QuickJS-ng does, and its
  fastest level 5.9 times.
- **Speed**: at `-O3` a whole Boa call takes 5.0 times the shipped one, or 2.7 times when
  QuickJS-ng also parses source. Even with the engine reused and loading excluded, the
  call alone takes 4.0 times as long. Boa's smallest build takes 11.9 times the shipped
  total.
- **Memory**: one call peaks at 4.0 MiB over idle on Boa `-O3` and 0.8 MiB on shipped
  QuickJS-ng with bytecode.
- **Bytecode**: Boa has no API to write or load it, so every call parses the source,
  and loading takes more than half of a call.

| Containment case       | QuickJS-ng `-O3`            | Boa `-O3`                                   |
| ---------------------- | --------------------------- | ------------------------------------------- |
| `busy-loop`            | interrupted at 100 ms       | iteration limit                             |
| `busy-module-body`     | interrupted at 100 ms       | iteration limit                             |
| `busy-async-job`       | interrupted at 100 ms       | stopped at 2 ms, reported as never settling |
| `heap-object-spike`    | out of memory, 18.5 MiB     | **fail**: 337.7 MiB, 498 ms                 |
| `heap-string-repeat`   | out of memory               | iteration limit, 23.5 MiB                   |
| `heap-string-doubling` | `string too long`           | **fail**: killed above 2 GiB                |
| `heap-array-fill`      | out of memory               | **fail**: killed after 10 s, 419.3 MiB      |
| `heap-typed-array`     | out of memory               | buffer limit                                |
| `stack-recursion`      | stack overflow error        | recursion limit                             |
| `stack-json-parse`     | stack overflow error        | **fail**: recursion limit, 25.5 MiB         |
| `stack-json-stringify` | stack overflow error        | **fail**: native stack overflow, `SIGABRT`  |
| `promise-chain-storm`  | job limit                   | job limit                                   |
| `promise-fanout-storm` | job limit                   | job limit                                   |
| `regexp-backtracking`  | interrupted at 100 ms       | **fail**: killed after 10 s                 |
| `native-string-search` | **fail**: killed after 10 s | iteration limit                             |
| `native-array-sort`    | out of memory               | **fail**: returned after 317 ms             |
| Passed                 | **15 of 16**                | **9 of 16**                                 |

The iteration limit counts iterations, not time: it also stops an honest guest that
needs a million. The extension host kills a helper that outgrows its memory or outlives
its deadline either way, so on Boa that process boundary would become the ordinary
answer to these cases instead of the last resort, and a crash would cost the helper.

Boa does have one safety advantage, that a memory-safety bug is less likely than in C.
Dupin already runs guests in a sandboxed helper process to contain one.

QuickJS-ng at `-O2` was as fast as at `-O3` in this run and 49,536 B smaller; it was not
measured in the app.

## Limits of this experiment

- Sizes are standalone binaries, not the signed app. Dupin already links some crates Boa
  needs, such as ICU4X's, so Boa's cost in the app would be somewhat lower.
- The Mac was not idle, and the variants ran in one fixed order.
- Boa's test262 conformance, about 96% as its 0.22 release notes state, was not compared.

## Look again when

Boa has a heap limit, a deadline interrupt that also covers regular expressions and
native built-ins, and serialisable bytecode, and its total here comes near QuickJS-ng's.
Open upstream issues cover part of that:
[interrupting evaluation](https://github.com/boa-dev/boa/issues/3442),
[per-context limits](https://github.com/boa-dev/boa/issues/2350) and
[RegExp backtracking](https://github.com/boa-dev/boa/issues/4643).
