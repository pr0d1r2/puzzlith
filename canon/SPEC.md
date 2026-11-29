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
sib|cli|the puzzlith binary: args, files, printing
sib|suggest|optional lens-suggestion companion, `puzzlith suggest`

## §C CONSTRAINTS

- depends on `syntax`, `exact`. ⊥ imports `oracle` outside `#[cfg(test)]`; `oracle` reached from tests only (`.:V12`).
- `def`s expanded in place before canonicalising; recursive `def` refused (D56).

## §I INTERFACES

- lib: `Defs` = a puzzle's defs by name; `defs(&Puzzle) -> Defs`
- lib: `Renaming` = source name → target name, for relations, functions, finds, measures and sorts; a name not in it stays
- lib: `canonical(&Formula, &Defs, &Renaming) -> Result<Canon, CanonError>`; `Canon: Ord + Display`, `Canon::formula() -> Formula` (bound variables named `x0`, `x1`, ..)
- lib: `same(a, &Defs, b, &Defs, &Renaming) -> Result<Same, CanonError>`: `a` renamed, each expanded by its own defs; `Same` | `Differs{reason}`, the reason holding both canonical forms

## §V INVARIANTS

V1: SOUND: `Same` ⊥ ever returned for 2 formulas that differ on some finite model. checked against `oracle` on generated pairs; a contradiction fails the build (D37).
V2: incomplete allowed: equivalent formulas written differently ? get `Differs`; such pairs found by tests are recorded as candidate rules, ⊥ fail (D37).
V3: canonical form: bound variables renamed consistently (de Bruijn) · nested quantifiers of 1 kind merged · `and`/`or` operands flattened, ordered & deduplicated · `not not φ` = φ · `φ => ψ` = `not φ or ψ` · `<=>` operands ordered · `=`/`!=` operands ordered · `>`/`>=` = `<`/`<=` swapped · `+`/`*` operands flattened & ordered, their constants folded into 1 · number literals read exactly (`2/4` = `0.5` = `1/2`) (D10, D57). binder order within 1 quantifier kept: `forall a, b` ≠ `forall b, a` unless the body says so (V2).
V4: term order total & deterministic, ⊥ hash order (`.:V2`).
V5: `canonical(canonical(x)) = canonical(x)`.

## §T TASKS

id|status|task|cites
T1|x|`def` expansion, recursion refused|-
T2|x|normaliser per V3|V3,V4
T3|x|`same` w/ reason on `Differs`|V2
T4|x|proptest pairs (equivalent rewrites, near misses, random); `Same` checked sound against `oracle`|V1,V2
T5|x|idempotence property test|V5

## §B BUGS

id|date|cause|fix
