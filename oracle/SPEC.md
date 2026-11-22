# SPEC

## §G GOAL

bounded solver over small finite domains: second method that confirms `canon` (D37), runs `check --deep` & finds fills for `synth` of any puzzle (D56).

## §N NAV

rel|path|lens
up|.|-
self|oracle|bounded solver: equivalence & fills over small domains
sib|exact|rationals, outward-rounded intervals, reproducible sums, integer dot products
sib|syntax|parser & canonical printer ∀ file kinds, fmt, version line, input limits
sib|canon|canonical form of formulas, same-formula check
sib|eval|rule evaluation on given data & fill
sib|measure|measure trait & process wire, allowlist, exactness, ladder, cross checks, witnesses, worker priority
sib|synth|synthetic givens w/ planted answers, SplitMix64
sib|map|mapping checks: drops & adds, elements, direction, extensions, composition, hints
sib|lens|split briefs, gather fills, verdicts on original, report & exit code
sib|cli|the puzzle binary: args, files, printing
sib|suggest|optional lens-suggestion companion, local model

## §C CONSTRAINTS

- depends on `syntax`, `eval`, `exact`. ⊥ depends on `canon` (`.:V12`): it must be able to catch it.
- bound = explicit argument, ⊥ default (D2).
- `z3` ? behind feature for larger domains (`.:§C`).

## §I INTERFACES

- lib: `equivalent(a, b, bound) -> Equal | Differ{model} | Unknown`
- lib: `find_fill(&Puzzle, &Given, bound) -> Found(Fill) | None | Unknown`

## §V INVARIANTS

V1: `Differ` carries a model on which `eval` gives the 2 formulas different values.
V2: `Equal` claims only "equal ∀ domains ≤ bound"; reported w/ bound.
V3: search order fixed ∴ same inputs → same answer & same model (`.:V2`).
V4: `Found` fill checked by `eval` before return.

## §T TASKS

id|status|task|cites
T1|.|model enumeration ≤ bound, fixed order|V2,V3
T2|.|`equivalent` w/ model|V1
T3|.|`find_fill` w/ eval check|V4
T4|.|optional `z3` feature|-

## §B BUGS

id|date|cause|fix
