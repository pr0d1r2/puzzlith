# SPEC

## §G GOAL

optional companion: on-device embedding model lists catalogue puzzles that look close to a problem (D33). hints for the owner, ⊥ input to any check.

## §N NAV

rel|path|lens
up|.|-
self|suggest|optional lens-suggestion companion, `puzzlith suggest`
sib|exact|rationals, outward-rounded intervals, reproducible sums, integer dot products
sib|syntax|parser & canonical printer ∀ file kinds, fmt, version line, input limits
sib|canon|canonical form of formulas, same-formula check
sib|eval|rule evaluation on given data & fill
sib|oracle|bounded solver: equivalence & fills over small domains
sib|measure|measure trait & process wire, allowlist, exactness, ladder, cross checks, witnesses, worker priority
sib|synth|synthetic givens w/ planted answers, SplitMix64
sib|map|mapping checks: drops & adds, elements, direction, extensions, composition, hints
sib|lens|split briefs, gather fills, verdicts on original, report & exit code
sib|cli|the puzzlith binary: args, files, printing

## §C CONSTRAINTS

- OUTSIDE core: module `suggest` of crate `puzzlith`, ⊥ imported by any module but `cli`; uses `syntax` only.
- model local, behind a cargo feature off by default; ? Neural Engine via CoreML | any hardware. ⊥ network.

## §I INTERFACES

- lib: `suggest(file, catalogue_dir) -> Result<Vec<String>, String>`: ≤3 names of catalogue puzzles, closest first; `Err` = reason in words.
- cmd (cli): `puzzlith suggest <file.puz> <catalogue-dir>` → the names, 1 per line. exit 0 ok; 2 bad args | unreadable | unparsable file. unreadable → `<path>: cannot read it: <reason>`, ⊥ `os error` codes (`.:V14`).
- embedding: count vector over structure, ⊥ names: sorts; given rels by arity 1,2,≥3; given fns into number | sort | other; finds into sort | number | other; rules, defs, measures, objective, target parts; ∀ binders, ∃ binders, and/or/not, =>/<=>, =/!=, order cmps, arith ops; extends. `extends` base found in catalogue by name → its counts added (chain ≤ 64). weights: what a lens must keep (sorts, given rels, finds, rules, defs & their formulas, extends) ×4; what a lens may drop (given fns, measures, objective, target parts & their formulas) ×1.
- rank: cosine, compared exactly as dot²·|b|² cross products in u128 ⊥ float; tie → name order. puzzle of same name as input ⊥ listed. catalogue = every `*.puz` in dir, ⊥ recurse.
- first embedding hand-built, ⊥ learned model; a local model ? replace it behind same rank & output.

## §R RESEARCH

id|topic|finding|src
R1|patent search, structure counts → similar catalogue puzzle|2026-11-29/30, Google Patents (5 queries, CPC & priority ≥ 2005-11-29; claims & legal events read) + USPTO PDFs: Microsoft US7890439B2 (CP features + learned runtime model) lapsed 2023, MathWorks US7664720B1 (GUI) lapsed 2022; live: Adobe US10657574B2 & US11354720B2 (user data, learned matrix), IBM US9547821B1 (CNN), D-Wave US8874629B2 (quantum), Fujitsu US11132422B2 (runs solver); pending CN121412643A (clusters, tunes & runs solver), CN122797851A (meta-learning, runs algorithms). each ! element ⊥ here ∴ CLEAR. count vector + cosine = Salton 1975|Salton 1975; patents.google.com

## §V INVARIANTS

V1: output = names only; ⊥ writes mapping | lens file (D33).
V2: ⊥ core module reads its output (`.:V1`).
V3: renaming every sort, element, relation, find, rule & variable ⊥ changes embedding.
V4: same input & catalogue → same output, byte for byte.
V5: ∀ catalogue `.map` `a -> b`: some `b` of `a` ranks first for `a`. known lenses = the benchmark.

## §T TASKS

id|status|task|cites
T1|x|embedding of puzzle structure & catalogue index|V1,V3
T2|x|`puzzle-suggest` cmd|V1,V2,V4
T3|x|kept structure outweighs droppable: every catalogue lens target ranks first|V5

## §B BUGS

id|date|cause|fix
