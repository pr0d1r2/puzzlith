# SPEC

## §G GOAL

evaluate rules on given data & a fill, in Rust (D48). verdicts come only from here & from measures (`.:V6`).

## §N NAV

rel|path|lens
up|.|-
self|eval|rule evaluation on given data & fill
sib|exact|rationals, outward-rounded intervals, reproducible sums, integer dot products
sib|syntax|parser & canonical printer ∀ file kinds, fmt, version line, input limits
sib|canon|canonical form of formulas, same-formula check
sib|oracle|bounded solver: equivalence & fills over small domains
sib|measure|measure trait & process wire, allowlist, exactness, ladder, cross checks, witnesses, worker priority
sib|synth|synthetic givens w/ planted answers, SplitMix64
sib|map|mapping checks: drops & adds, elements, direction, extensions, composition, hints
sib|lens|split briefs, gather fills, verdicts on original, report & exit code
sib|cli|the puzzle binary: args, files, printing
sib|suggest|optional lens-suggestion companion, local model

## §C CONSTRAINTS

- depends on `syntax`, `exact`. ⊥ outside code for rules (D48).
- rules compiled once to an internal evaluator; quantifiers range over finite given sorts.

## §I INTERFACES

- lib: `compile(&Puzzle) -> Evaluator`
- lib: `Evaluator::rule(name, &Given, &Fill) -> Holds | Fails{binding} | Unanswered{find}`
- lib: `Evaluator::expr(&Expr, &Given, &Fill) -> Value` for target expressions over measure results

## §V INVARIANTS

V1: evaluation exact: integers & rationals only (`.:V10`).
V2: quantifier over sort S ranges exactly over S's elements in given; given relations closed-world (`syntax:V7`).
V3: `Fails` reports the FIRST failing binding in canonical element order ∴ deterministic (`.:V2`).
V4: rule touching a `find` the fill leaves empty → `Unanswered`, ⊥ `Fails` (D14).
V5: cost ≤ product of quantified sort sizes; given relations indexed for lookup.

## §T TASKS

id|status|task|cites
T1|.|compiler from AST to evaluator|V1
T2|.|quantifier loops over given sorts, indexed relations|V2,V5
T3|.|deterministic failing binding|V3
T4|.|unanswered finds|V4

## §B BUGS

id|date|cause|fix
