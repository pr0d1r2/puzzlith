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
sib|cli|the puzzlith binary: args, files, printing
sib|suggest|optional lens-suggestion companion, `puzzlith suggest`

## §C CONSTRAINTS

- depends on `syntax`, `eval`, `exact`. ⊥ depends on `canon` (`.:V12`): it must be able to catch it.
- bound = explicit argument, ⊥ default (D2).
- `z3` ? behind feature for larger domains (`.:§C`).

## §I INTERFACES

- lib: `equivalent(a, b, &Bound) -> Verdict`: `Equal{models}` | `Differ{model, a, b}`; `Bound{size, models}`: each sort 1..=size elements, `models` interpretations tried
- model: a deterministic interpretation, numbered: sort sizes, relations, functions & free constants drawn from SplitMix64 of (model number, symbol, arguments); free constants & function values are integers -2..=2. both formulas are evaluated on the same model, by the oracle's own evaluator, independent of `canon` & `eval`
- lib: `find_fill(&[&Puzzle], &Given, &Search) -> Result<Filled, String>` for `synth` (D56); puzzles top first. `Search{ints: (lo, hi), tries}` explicit
- candidates: fixed odometer: finds in decl order, from-sort elements in given order; value ∈ to-sort elements | integers lo..=hi; last pair fastest. `Real` find → Err (`.:V10`)
- `Filled` = `Found{fill, tried}` | `Exhausted{tried}` | `Stopped{tried}` (tries spent)
- rules by `eval` w/ `NoMeasures`; measure in rule → Err. targets ⊥ checked: caller's

## §R RESEARCH

id|topic|finding|src
R1|patent search, counter-keyed SplitMix64 draws|2026-11-29: sequential stream = `synth:R1`. counter-keyed rerun, Google Patents + USPTO ppubs claims: Red Hat US10474432B2 (≥2 PRNGs combined), Oracle EP3987389B1 (salt + PRNG collection), FSU US10503475B1 (true RNG), IBM US10133575B2 (machine instruction), Colossio US10481872B2 (entropy pools, cipher), Cassy US11537362B2 (true random): each ! element ⊥ here ∴ CLEAR. Random123: ⊥ patent|Salmon et al. SC 2011; patents.google.com, ppubs.uspto.gov

## §V INVARIANTS

V1: `Differ` carries the model number on which the 2 formulas take different truth values, & both values; re-evaluating that model reproduces it.
V2: `Equal` claims only "equal on every model tried", reported w/ the bound & count; ⊥ a proof.
V3: search order fixed ∴ same inputs → same answer & same model (`.:V2`).
V4: `Found` fill checked by `eval` before return.
V5: `Exhausted` only after every candidate tried; `tried` = candidates checked, ⊥ estimate.

## §T TASKS

id|status|task|cites
T1|x|numbered models ≤ bound, SplitMix64 draws|V2,V3
T2|x|`equivalent` w/ model|V1
T3|x|`find_fill` w/ eval check|V4
T4|.|optional `z3` feature|-

## §B BUGS

id|date|cause|fix
