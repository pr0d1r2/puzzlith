# SPEC

## §G GOAL

`puzzlith` (crate & cmd `puzzlith`) — strict text notation: state any problem as a PUZZLE (sorts, `given` data, `find` gaps, rules, goal, target) & write LENSES, checked mappings to similar puzzles that name every drop & add. tool checks puzzles, lenses & answers mapped back. deterministic: same files in → byte-identical out. ⊥ LLM in tool (D4); sessions solving lenses ? use anything (D9).

USE: look at one problem from many angles. split problem into lens briefs → separate sessions answer → gather maps each answer back, checks it on original target, reports per-lens similarity vector. ⊥ combined score (D13).

SCOPE OF ROOT §V: cross-crate rules. rules one crate keeps live in its node.

LINEAGE: `SPEC-PROMPT.md` (HISTORICAL after this run). where prompt & spec differ, spec wins. prompt decisions cited `D<n>`.

## §F FEDERATION

dir|owns|⊥owns|tokens
exact|rationals, outward-rounded intervals, reproducible sums, integer dot products|parsing, rules, measures themselves|-
syntax|parser & canonical printer ∀ file kinds, fmt, version line, input limits|meaning of formulas, evaluation|-
canon|canonical form of formulas, same-formula check|evaluating formulas on data, the test solver|-
eval|rule evaluation on given data & fill|measures, mapping, parsing|-
oracle|bounded solver: equivalence & fills over small domains|canonical form, which it must stay independent of|-
measure|measure trait & process wire, allowlist, exactness, ladder, cross checks, witnesses, worker priority|rules, what a measure computes|-
synth|synthetic givens w/ planted answers, SplitMix64|solving in general, beyond its bounded search|-
map|mapping checks: drops & adds, elements, direction, extensions, composition, hints|running sessions, the report|-
lens|split briefs, gather fills, verdicts on original, report & exit code|mapping rules, measure internals|-
cli|the puzzlith binary: args, files, printing|any check or verdict|-
suggest|optional lens-suggestion companion, `puzzlith suggest`|anything a core module or check reads|-

## §N NAV

rel|path|lens
up|-|-
self|.|-

## §C CONSTRAINTS

- lang: Rust edition 2024, stable. MSRV = fleet pin, FOLLOWED from `nixpkgs-lock`, ⊥ spelled here.
- layout: ONE crate `puzzlith` (lib + bin `puzzlith`, D17). node = dir = Rust module, `<dir>/mod.rs`, depth 1 under root; `[lib] path = "lib.rs"`. ∵ `sherd wave`/`seam` read only `use crate::` edges between sibling module dirs (B1). supersedes D55's crate-per-node.
- modules: `syntax` · `canon` · `eval` · `map` · `lens` · `measure` · `exact` · `synth` · `oracle` · `suggest` · `cli`. build order = code DAG of `use crate::` edges, in sherd waves (D56). ⊥ version cut.
- split to own repo: module leaves when API 1 release ⊥ breaking & ∃ outside user & its `SPEC.md` ⊥ cites siblings (D55): extract dir into own crate (`crate::x` → `puzzlith_x`), graft.
- core = every module except `suggest`. core ⊥ LLM, ⊥ model, ⊥ network (D4). `suggest` = only module ? load a model, behind a cargo feature off by default; ⊥ module but `cli` imports it; its output ⊥ read by any check (D33).
- core runs on CPU (D31). measures ? any hardware (GPU, matrix units, SIMD), behind declared exactness.
- notation = own text format (D19). ⊥ JSON/YAML/KDL subset. JSON only on measure process wire (D12).
- licence: MIT (D44). deps ! permissive: MIT · Apache-2.0 · BSD · ISC · Zlib · Unicode · CC0 · public domain · NCSA · MPL-2.0 unmodified (D44, D54). GPL · LGPL · AGPL · proprietary ⊥: reimpl from paper. `cargo-deny` enforces.
- patents: technique | combination first published < 21 y ago (20 y term + 1 y grace) → dated patent search in owning node §R BEFORE it ships (D44). search ! a patent DB (Google Patents, Espacenet, USPTO), ⊥ web only; row ! cite claim read & legal status, else INCONCLUSIVE.
- built here (D55): every §F node. deps: `proptest`, `cargo-fuzz`/`libfuzzer-sys`, `arbitrary`, big-int (`num-bigint`) if needed. `z3`, `pumpkin-solver` OPTIONAL, behind features, for measures & `--deep` only.
- ideas from blogs stated anonymously; papers & public repos cited by name (D15, D44).
- caveman encoding ∀ spec text.
- platforms (`paradigm/V28`): `aarch64-darwin` · `x86_64-darwin` · `x86_64-linux` · `aarch64-linux`.
- guardrails per paradigm via pklith, 1 proven check per commit: `rustfmt` · `clippy -D warnings` · `cargo test` · coverage floor · `cargo-deny` · fuzz targets (D50) · run-twice determinism (D52).
- repo PUBLIC from 2026-11-29: `github.com/pr0d1r2/puzzlith`, pushed by owner only. split module → own repo w/ its dir's history (`git subtree split` | `git filter-repo`), published by owner. supersedes D23 & the earlier LOCAL rule.

## §I INTERFACES

- file: `*.puz` puzzle: `sort` · `given` · `find` · `rule` · `def` · `measure` · `goal` · `target` · `extends`. grammar owned by `syntax`
- file: `*.given` data for 1 puzzle: every sort's elements, every given fact & value (D45)
- file: `*.map` mapping: sort, given, find, rule, measure lines · `elements` per sort · `drops` · `adds` (D46)
- file: `*.lenses` lens set: 1 problem, N `lens <name> via <file>.map`, ? `share` lines (D9, D56)
- file: `*.fill` answer: `fill <puzzle>`, 1 line per `find` (D53)
- file: `*.none` no-solution claim: `none <puzzle>`, `exhausted <n>` (D42)
- file: `*.report` gather output, in notation (D58)
- dir: `catalogue/` flat: `<x>.lenses` · `.given` · planted `.fill` · `.results/` · expected `.report` (T13)
- file: `catalogue/SCENARIOS.md` per lens set: files, `gather` run, report, exit; test-written (T17)
- file: ∀ above, line 1 = `puzzlith 1` (D51)
- file: `$XDG_CONFIG_HOME/puzzlith/measures` local measure allowlist: name → executable path + content hash + licence (D12, D44). ⊥ read from any puzzle
- cmd: `puzzlith check <file.puz> [<file.given>]` → puzzle well formed, data fits it
- cmd: `puzzlith check <file.map>` → mapping holds; lists kept, dropped, added
- cmd: `puzzlith check --deep <size> <models> <file.map>` → also bounded solver over small domains, bound explicit (D56, D2)
- cmd: `puzzlith check --cross <measures-dir>` → every implementation of every measure agrees within declared exactness (D36, D38)
- cmd: `puzzlith show <file.map>` → source & target side by side
- cmd: `puzzlith fmt [--check] <file>` → canonical layout; idempotent (D52)
- cmd: `puzzlith synth [--tries <n> --ints <lo>..<hi>] <file.puz> <size> <seed> <out-dir>` → `.given` + planted `.fill`, byte-identical per seed (D45, D56)
- cmd: `puzzlith split <file.lenses> <file.given> <out-dir>` → 1 brief dir per lens: lens puzzle + its translated data, ⊥ original (D9)
- cmd: `puzzlith gather <file.lenses> <file.given> <results-dir>` → `.report` on stdout (D58)
- cmd: `puzzlith extend <file.map>` → extension skeleton from mapping's `adds`, mechanical (D30)
- cmd: `puzzlith suggest <file.puz> <catalogue-dir>` → ≤3 closest catalogue puzzle names, a hint ⊥ a check (D33)
- exit: `check` · `fmt --check` · `split` · `extend` · `synth` · `suggest` → 0 ok · 1 refused · 2 bad input
- exit: `check --cross` → 0 agree · 1 disagree | tolerance exceeded · 2 bad input
- exit: `gather` → first that applies: 2 bad input · 1 refused · 4 impossible · 0 resolved · 5 undecided · 3 unresolved (D49)
- proc: measure executable: JSON batch on stdin → JSON values (+ ? witness) on stdout. protocol owned by `measure`
- lib: each crate's public API, in its node §I. CLI = thin layer over libs (D22)

## §R RESEARCH

id|topic|finding|src
R1|name|`pr0d1r2/puzzle-notation` & crates.io `puzzle-notation` free 2026-11-26; `analogize` taken. renamed `puzzlith` (owner, 2026-11-29): `pr0d1r2/puzzlith` & crates.io `puzzlith` free 2026-11-29|`gh repo view`, crates.io API
R2|SME|finds mappings by scoring; we only CHECK written ones. `svdm/SME-clj` 12★ last push 2011-02-23|Falkenhainer, Forbus, Gentner 1989
R3|Copycat|stochastic analogy search, opposite of D2. 129★ last push 2025-04-23|`fargonauts/copycat`
R4|egg|equality modulo rewrites, searches; canonical form only w/ deterministic extraction. 1,874★, crate `egg` 0.11.0 MIT|`egraphs-good/egg`
R5|Catlab.jl|schemas & functors = math form of puzzle & mapping; borrow idea ⊥ lib. 734★|`AlgebraicJulia/Catlab.jl`
R6|Essence/Conjure|`given`·`find`·`such that`, data in `.param`; refines down by built-in rules, translates answers back. refinements equivalent only, ⊥ drops/adds, ⊥ checked 1 by 1. 120★ last push 2026-11-12|`conjure-cp/conjure`
R7|conjure-oxide|closest Rust project: Essence → solver rewrite engine, ⊥ mapping checker. 28★, MPL-2.0, ⊥ on crates.io|`conjure-cp/conjure-oxide`
R8|Specware|spec morphism = rename + proof obligations, classical form of D10. ⊥ data ⊥ answers, inactive. 29★ BSD-2-Clause|`KestrelInstitute/Specware`
R9|Hets|checked translations between specs & logics; GPL-2.0 ∴ idea only. 64★|`spechub/Hets`
R10|TLA+|refinement mappings checked by TLC, for state machines. 3,309★ MIT|`tlaplus/tlaplus`
R11|MiniZinc|checker models re-check every solver answer: prior art for D6. ⊥ mappings. 706★ MPL-2.0|`MiniZinc/libminizinc`
R12|Alloy|sorts & relations, bounded SAT checking: shape of `oracle`. 894★ MIT|`AlloyTools/org.alloytools.alloy`
R13|RPX|checks MILP reformulations both ways in exact arithmetic, maps answers back; 240/240 MIPLIB 2017. MILP only, ⊥ code found|arXiv 2611.15035
R14|EquivaMap|LLM proposes mapping, light check confirms: untrusted proposer, checker decides, as D33|arXiv 2502.14760
R15|panproto-lens|schema lenses keep drops in a "complement"; data schemas ⊥ problems. crate 0.78.0 MIT|`panproto/panproto`
R16|Rust solvers|`pumpkin-solver` 0.5.0 MIT/Apache · `huub` MPL-2.0 · `z3` 0.25.0 MIT · `varisat` 0.2.2 (2020) · `splr` MPL-2.0|crates.io 2026-11-27
R17|Rust canon & numbers|`canonical-form` 0.12.0 MIT · `nauty-pet` Apache-2.0 · `num-rational`/`num-bigint` MIT/Apache · `dashu-ratio` · `inari` MIT · `xsum` MIT. ⊥ `rug`, `malachite`: LGPL|crates.io 2026-11-27
R18|Rust testing|`proptest` 1.12.0 · `cargo-fuzz` 0.13.2 · `arbitrary` 1.5.0 MIT/Apache · `libfuzzer-sys` 0.4.13 (MIT\|Apache-2.0)&NCSA|crates.io 2026-11-27
R19|novelty|⊥ project found, any language, w/ written lenses + explicit drops/adds + canonical check per lens + answers mapped back & rechecked ⊥ LLM|survey 2026-11-27
R20|CEGAR|failed abstract answer names refinement; still in SLAM/SDV, CPAchecker; patent window over|Clarke et al. 2000
R21|abstract interpretation|over/under-approximation ∴ relaxation & restriction lenses|Cousot & Cousot 1977
R22|robust predicates|float filter, exact only when undecided ∴ precision ladder|Shewchuk 1997
R23|certifying algorithms|answer + witness, simple checker|Mehlhorn, Näher et al., LEDA 1990s
R24|reproducible sums|binned summation: bit-identical float sums any order. 2013 ∴ patent search first|Demmel & Nguyen, ReproBLAS
R25|N-version|independent versions fail on same inputs ∴ agreement = evidence ⊥ proof|Knight & Leveson 1986
R26|D44 sweep|2026-11-29: every node's techniques dated. pre-2006 ∴ ⊥ search: canon, eval, map, cli, measure. searched: exact, synth, oracle, syntax, lens, suggest (their §R). ⊥ live patent found that reads on the code; lens, syntax & suggest rows web only ∴ INCONCLUSIVE. ⊥ FTO opinion|Google Patents, web

## §V INVARIANTS

V1: core ⊥ guess: ⊥ search for mappings, ⊥ infer missing sorts, ⊥ fill defaults, ⊥ score similarity. every output follows mechanically from input files (D2, D4).
V2: ∀ command deterministic: same input files → byte-identical stdout & files. ⊥ clock, ⊥ unseeded random, ⊥ hash-order iteration in output, ⊥ hidden state. test suite runs each command twice & compares (D52). sole clock: a measure's allowlisted timeout, which can only refuse (exit 1), ⊥ change a value (`measure:V10`).
V3: `fmt` idempotent: `fmt(fmt(x)) = fmt(x)`, property-tested (D52).
V4: ∀ file line 1 = `puzzlith <n>`; n ∉ known → exit 2. `fmt` keeps line (D51).
V5: ∀ parser refuses ⊥ panics on any input. limits: 16 MiB per file, nesting depth 64; over → exit 2. ∀ parser has a `cargo-fuzz` target seeded from catalogue, run fixed time in CI (D50).
V6: verdict ! come from running its check on given data & fill. ⊥ verdict, value or PASS written by hand ever read as one (D6, D48).
V7: ⊥ combined score anywhere: ⊥ weighted sum, ⊥ average, ⊥ vote, ⊥ pick between disagreeing implementations. vectors stay vectors (D13, D36).
V8: exit codes exactly §I; `gather` takes first code that applies in §I order (D49).
V9: puzzle file only NAMES a measure. executable runs only if listed in local allowlist w/ matching content hash. ⊥ code from a puzzle, given, map or fill ever runs (D12).
V10: rules exact: integers & exact rationals only. ⊥ float in any rule; reals only from measures, compared only through target bounds (D57).
V11: names local to their puzzle. ⊥ link elements across puzzles by name; only `share` links, checked against both givens (D27, D56).
V12: module uses sibling only via its `pub` items, ⊥ `pub(crate)` reach-ins across nodes. `oracle` ⊥ imports `canon`, directly or transitively; checked on the `use crate::` graph (D55, B1).
V13: `cargo-deny` passes: every dep licence ∈ §C list (D44, D54).
V14: fill, given & map from others = untrusted input: refused w/ reason, file & line, ⊥ trusted for anything a check did ⊥ verify (D50). measure answers too: reason, impl & value place.

## §T TASKS

id|status|task|cites
T1|x|scaffold: root `Cargo.toml` (lib + bin `puzzle`, member `suggest`), 10 module dirs, MIT `LICENSE`|V12,V13
T2|x|dev shell: nix flake pins toolchain & spec/gate tools|-
T3|x|guardrail: `rustfmt` check|-
T4|x|guardrail: `clippy -D warnings`|-
T5|x|guardrail: `cargo test`|-
T6|x|guardrail: coverage floor, `.coverage` ratchet 100.00%|-
T7|x|guardrail: `cargo deny --workspace` licence list & bans|V13
T8|x|guardrail: fuzz 20 s at push|V5,V14
T9|x|guardrail: run-twice byte compare ∀ command|V2
T10|x|guardrail: `fmt` idempotence proptest|V3
T11|x|guardrail: commit-msg hook: exactly 1 `Paradigm-Stage:`|-
T12|x|`.context-limits`: chain ceilings, ~15% slack|-
T13|x|starter catalogue (D21): party, exam → graph-colouring; Sudoku 4×4 → exact cover; planted fill holds; `gather` = `.report`|V2,V6,V8
T14|.|after ship: propose D4 (⊥ LLM, solvers allowed) to paradigm; evidence for a Rust language page|V1
T15|x|catalogue D16: molecules → atom spheres, spans → pairing; each drops its measure; spans fails its target|V6,V8
T16|x|catalogue slot board → generic `choice`|V6,V8
T17|x|scenarios page from catalogue runs, byte compared; `PUZZLITH_SCENARIOS=write` rewrites|V2
T18|x|slot board measures `passing-Passes` (share of slots whose gate passes), `target passing(pick) >= 1`; 2nd lens `free` drops the gates, its answer fails at `3/4`|V6,V8
T19|x|fold `suggest` into the crate as `puzzlith suggest`: 1 crate to publish|V12

## §B BUGS

id|date|cause|fix
B1|2026-11-27|spec said 1 Cargo crate per node (D55). `sherd wave` & `seam` read only `use crate::` edges between module dirs of ONE crate ∴ workspace → 11 nodes, 0 edges, 1 round: wave planning blind. caught scaffolding T1, before any code|§C layout: 1 crate, node = module dir; V12 restated on the `use crate::` graph; split = extract module, then graft
B2|2026-11-29|`.tdd-base` held `276aa19`, a hash of the twin repo this history was replayed from (same trees, other hashes) ∴ `276aa19..HEAD` = whole history & tdd-order refused T1's doc stubs, made before the mirror rule. caught by full gate before release|`.tdd-base` = `42d67fb`, same commit here; tdd-order refuses a base ⊥ ancestor of HEAD
