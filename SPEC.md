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
