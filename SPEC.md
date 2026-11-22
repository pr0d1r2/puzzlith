# SPEC

## §G GOAL

`puzzle-notation` (cmd `puzzle`) — strict text notation: state any problem as a PUZZLE (sorts, `given` data, `find` gaps, rules, goal, target) & write LENSES, checked mappings to similar puzzles that name every drop & add. tool checks puzzles, lenses & answers mapped back. deterministic: same files in → byte-identical out. ⊥ LLM in tool (D4); sessions solving lenses ? use anything (D9).

USE: look at one problem from many angles. split problem into lens briefs → separate sessions answer → gather maps each answer back, checks it on original target, reports per-lens similarity vector. ⊥ combined score (D13).

SCOPE OF ROOT §V: cross-crate rules. rules one crate keeps live in its node.

LINEAGE: `SPEC-PROMPT.md` (HISTORICAL after this run). where prompt & spec differ, spec wins. prompt decisions cited `D<n>`.

## §C CONSTRAINTS

- lang: Rust edition 2024, stable. MSRV = fleet pin, FOLLOWED from `nixpkgs-lock`, ⊥ spelled here.
- layout: ONE Cargo workspace (D55). node = dir = crate, depth 1 under root. package `puzzle-<dir>`, except `cli` → package `puzzle-notation`, bin `puzzle` (D17).
- crates: `syntax` · `canon` · `eval` · `map` · `lens` · `measure` · `exact` · `synth` · `oracle` · `cli` · `suggest`. build order = crate dependency DAG, in sherd waves (D56). ⊥ version cut.
- split to own repo: crate leaves when API went 1 release ⊥ breaking change & ∃ user outside workspace & its `SPEC.md` ⊥ cites siblings (D55).
- core = every crate except `suggest`. core ⊥ LLM, ⊥ model, ⊥ network (D4). `suggest` = only crate ? load a model; its output ⊥ read by any check (D33).
- core runs on CPU (D31). measures ? any hardware (GPU, matrix units, SIMD), behind declared exactness.
- notation = own text format (D19). ⊥ JSON/YAML/KDL subset. JSON only on measure process wire (D12).
- licence: MIT (D44). deps ! permissive: MIT · Apache-2.0 · BSD · ISC · Zlib · Unicode · CC0 · public domain · NCSA · MPL-2.0 unmodified (D44, D54). GPL · LGPL · AGPL · proprietary ⊥: reimpl from paper. `cargo-deny` enforces.
- patents: technique first published after 2006 → dated patent search in owning node §R BEFORE it ships (D44).
- built here (D55): parser, canonical form, evaluator, mappings, lenses, measure protocol, exact & interval arithmetic, synthesis, test oracle. taken as deps: `proptest`, `cargo-fuzz`/`libfuzzer-sys`, `arbitrary`, big-int (`num-bigint`) if needed. `z3`, `pumpkin-solver` OPTIONAL, behind features, for measures & `--deep` only.
- ideas from blogs stated anonymously; papers & public repos cited by name (D15, D44).
- caveman encoding ∀ spec text.
- platforms (`paradigm/V28`): `aarch64-darwin` · `x86_64-darwin` · `x86_64-linux` · `aarch64-linux`.
- guardrails per paradigm via pklith, 1 proven check per commit: `rustfmt` · `clippy -D warnings` · `cargo test` · coverage floor · `cargo-deny` · fuzz targets (D50) · run-twice determinism (D52).
- repo private until spec run lands, then public `pr0d1r2/puzzle-notation` (D23). publishing = owner's act.

## §I INTERFACES

- file: `*.puz` puzzle: `sort` · `given` · `find` · `rule` · `def` · `measure` · `goal` · `target` · `extends`. grammar owned by `syntax`
- file: `*.given` data for 1 puzzle: every sort's elements, every given fact & value (D45)
- file: `*.map` mapping: sort, given, find, rule, measure lines · `elements` per sort · `drops` · `adds` (D46)
- file: `*.lenses` lens set: 1 problem, N `lens <name> via <file>.map`, ? `share` lines (D9, D56)
- file: `*.fill` answer: `fill <puzzle>`, 1 line per `find` (D53)
- file: `*.report` gather output, in notation (D58)
- file: ∀ above, line 1 = `puzzle-notation 1` (D51)
- file: `$XDG_CONFIG_HOME/puzzle-notation/measures` local measure allowlist: name → executable path + content hash + licence (D12, D44). ⊥ read from any puzzle
- cmd: `puzzle check <file.puz> [<file.given>]` → puzzle well formed, data fits it
- cmd: `puzzle check <file.map>` → mapping holds; lists kept, dropped, added
- cmd: `puzzle check --deep <file.map>` → also bounded solver over small domains (D56)
- cmd: `puzzle check --cross <measures-dir>` → every implementation of every measure agrees within declared exactness (D36, D38)
- cmd: `puzzle show <file.map>` → source & target side by side
- cmd: `puzzle fmt [--check] <file>` → canonical layout; idempotent (D52)
- cmd: `puzzle synth <file.puz> --size N --seed S` → `.given` + planted `.fill`, byte-identical per seed (D45, D56)
- cmd: `puzzle split <file.lenses> <file.given>` → 1 brief dir per lens: lens puzzle + its translated data, ⊥ original (D9)
- cmd: `puzzle gather [--confirm] [--foreground] <file.lenses> <results-dir>` → `.report` on stdout (D58)
- cmd: `puzzle extend <file.map>` → extension skeleton from mapping's `adds`, mechanical (D30)
- exit: `check` · `fmt --check` · `split` · `extend` · `synth` → 0 ok · 1 refused · 2 bad input
- exit: `check --cross` → 0 agree · 1 disagree | tolerance exceeded · 2 bad input
- exit: `gather` → first that applies: 2 bad input · 1 refused · 4 impossible · 0 resolved · 5 undecided · 3 unresolved (D49)
- proc: measure executable: JSON batch on stdin → JSON values (+ ? witness) on stdout. protocol owned by `measure`
- lib: each crate's public API, in its node §I. CLI = thin layer over libs (D22)
