# SPEC

## §G GOAL

check mappings between puzzles: renaming, element correspondence, drops & adds, direction, extensions, composition, hints (D10, D18, D20, D30, D40, D41, D46).

## §N NAV

rel|path|lens
up|.|-
self|map|mapping checks: drops & adds, elements, direction, extensions, composition, hints
sib|exact|rationals, outward-rounded intervals, reproducible sums, integer dot products
sib|syntax|parser & canonical printer ∀ file kinds, fmt, version line, input limits
sib|canon|canonical form of formulas, same-formula check
sib|eval|rule evaluation on given data & fill
sib|oracle|bounded solver: equivalence & fills over small domains
sib|measure|measure trait & process wire, allowlist, exactness, ladder, cross checks, witnesses, worker priority
sib|synth|synthetic givens w/ planted answers, SplitMix64
sib|lens|split briefs, gather fills, verdicts on original, report & exit code
sib|cli|the puzzle binary: args, files, printing
sib|suggest|optional lens-suggestion companion, local model

## §C CONSTRAINTS

- depends on `syntax`, `canon`, `eval`.

## §I INTERFACES

- lib: `check(&Puzzle, &Puzzle, &Map) -> MapReport{keeps, drops, adds, direction} | Refusal`
- lib: `forth(&Map, &Given) -> Given` · `back(&Map, &Fill) -> Fill | Refusal{element}`
- lib: `check_extension(b, a)` · `compose(m1, m2) -> Map` · `hint(&Map, component) -> Vec<Name>`

## §V INVARIANTS

V1: every source item mapped | in `drops`; every target item mapped-to | in `adds`; else refuse (D18).
V2: element correspondence explicit per mapped sort: list | `same` (D46).
V3: domain sort ? many-to-one, lost distinctions ∈ `drops`; codomain sort of a goal `find` ! one-to-one ∴ `back` exists (D46).
V4: `back` refuses a fill element w/ no way back, naming it (D46).
V5: each mapped rule `canon::same` after renaming & `def` expansion (D10, D56).
V6: goal travels: every goal `find` mapped | dropped (then unanswered); target ⊥ travels (D47, D14).
V7: direction derived, ⊥ declared: only drops rules → relaxation · only adds → restriction · both → mixed · neither → exact (D41).
V8: extension B of A declares only new items, changes nothing of A; map B → A drops exactly B's additions (D30).
V9: composition accumulates drops & adds, ⊥ cancels (D20).
V10: hint = names failing component mentions ∩ lens drops; empty → failure blamed on fill (D40).

## §T TASKS

id|status|task|cites
T1|.|completeness of drops & adds|V1
T2|.|element correspondence, `forth`, `back`|V2,V3,V4
T3|.|rule check via `canon`|V5
T4|.|goal & target travel|V6
T5|.|direction|V7
T6|.|extensions|V8
T7|.|composition|V9
T8|.|hints|V10

## §B BUGS

id|date|cause|fix
