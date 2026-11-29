# Third-party notices

`puzzlith` has **6 direct dependencies**, which pull in 18 crates in
total. Each is licensed MIT, Apache-2.0 or Unlicense, or offers a choice
among them, and `cargo deny` checks every licence in the gate against the
permissive list in [`deny.toml`](../deny.toml).

## Why these

| Crate | For |
| --- | --- |
| `num-bigint`, `num-integer`, `num-traits` | exact rationals that never overflow |
| `serde_json` | the JSON wire to allowlisted measure processes, and nowhere else |
| `sha2` | the content hash an allowlisted executable must match |
| `libc` | `setpriority`, so measure processes run at background priority |

## The full set

Every crate reachable from a normal (non-dev, non-build) dependency edge,
as `cargo tree -e normal` resolves it from `Cargo.lock`:

| Crate | Version | Licence |
| --- | --- | --- |
| block-buffer | 0.12.1 | MIT OR Apache-2.0 |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 |
| const-oid | 0.10.3 | Apache-2.0 OR MIT |
| cpufeatures | 0.3.1 | MIT OR Apache-2.0 |
| crypto-common | 0.2.2 | MIT OR Apache-2.0 |
| digest | 0.11.3 | MIT OR Apache-2.0 |
| hybrid-array | 0.4.15 | MIT OR Apache-2.0 |
| itoa | 1.0.19 | MIT OR Apache-2.0 |
| libc | 0.2.191 | MIT OR Apache-2.0 |
| memchr | 2.8.3 | Unlicense OR MIT |
| num-bigint | 0.4.8 | MIT OR Apache-2.0 |
| num-integer | 0.1.47 | MIT OR Apache-2.0 |
| num-traits | 0.2.19 | MIT OR Apache-2.0 |
| serde_core | 1.0.229 | MIT OR Apache-2.0 |
| serde_json | 1.0.154 | MIT OR Apache-2.0 |
| sha2 | 0.11.2 | MIT OR Apache-2.0 |
| typenum | 1.20.1 | MIT OR Apache-2.0 |
| zmij | 1.0.23 | MIT |

`proptest` (tests) and `libfuzzer-sys` (the separate `fuzz/` crate) are
not linked into the published crate.
