# SPEC

## §G GOAL

canonical form of formulas & the same-formula check behind every mapping (D10, D57). refuses on doubt, never accepts a difference.

## §N NAV

rel|path|lens
up|.|-
self|canon|canonical form of formulas, same-formula check
sib|exact|rationals, outward-rounded intervals, reproducible sums, integer dot products
sib|syntax|parser & canonical printer ∀ file kinds, fmt, version line, input limits
sib|eval|rule evaluation on given data & fill
sib|oracle|bounded solver: equivalence & fills over small domains
sib|measure|measure trait & process wire, allowlist, exactness, ladder, cross checks, witnesses, worker priority
sib|synth|synthetic givens w/ planted answers, SplitMix64
sib|map|mapping checks: drops & adds, elements, direction, extensions, composition, hints
sib|lens|split briefs, gather fills, verdicts on original, report & exit code
sib|cli|the puzzle binary: args, files, printing
sib|suggest|optional lens-suggestion companion, local model

## §C CONSTRAINTS

- depends on `syntax`, `exact`. ⊥ imports `oracle` outside `#[cfg(test)]`; `oracle` reached from tests only (`.:V12`).
- `def`s expanded in place before canonicalising; recursive `def` refused (D56).

## §I INTERFACES

- lib: `canonical(&Formula, &Renaming) -> Canon`
- lib: `same(a, b, &Renaming) -> Same | Differs{reason}`

## §V INVARIANTS

V1: SOUND: `Same` ⊥ ever returned for 2 formulas that differ on some finite model. checked against `oracle` on generated pairs; a contradiction fails the build (D37).
V2: incomplete allowed: equivalent formulas written differently ? get `Differs`; such pairs found by tests are recorded as candidate rules, ⊥ fail (D37).
V3: canonical form: bound variables renamed consistently (de Bruijn) · `and`/`or` operands flattened & ordered · `=`/`!=` symmetric · `=>` & `<=>` rewritten 1 way · `+`/`*` operands ordered · exact constants folded (D10, D57).
V4: term order total & deterministic, ⊥ hash order (`.:V2`).
V5: `canonical(canonical(x)) = canonical(x)`.

## §T TASKS

id|status|task|cites
T1|.|`def` expansion, recursion refused|-
T2|.|normaliser per V3|V3,V4
T3|.|`same` w/ reason on `Differs`|V2
T4|.|proptest pair generator; soundness test vs `oracle`; candidate log file|V1,V2
T5|.|idempotence property test|V5

## §B BUGS

id|date|cause|fix
