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
sib|cli|the puzzlith binary: args, files, printing
sib|suggest|optional lens-suggestion companion, `puzzlith suggest`

## §C CONSTRAINTS

- depends on `syntax`, `canon`, `eval`.

## §I INTERFACES

- lib: `check(src: &[&Puzzle], dst: &[&Puzzle], file, text) -> Result<(Map, MapReport), Refusal>`; each slice top first, for extensions; `MapReport{keeps, drops, adds, direction}`
- lib: `Direction` = `Exact` | `Relaxation` | `Restriction` | `Mixed`
- lib: `forth(&Map, src, &Given) -> Result<Given, String>`: source data in target names · `back(&Map, src, &Given, &Fill) -> Result<Fill, String>`: a target fill in source names, for the source's goal finds
- lib: `hint(&Map, &Formula, rule: Option<&Name>) -> Vec<Name>`: what the failing part mentions that the map drops (V10)
- lib: `extension(b: &Puzzle, a: &Puzzle) -> Result<Vec<Name>, String>`: the names an extension adds, refusing one that changes its base (V8)
- lib: `deep(&Map, src, dst, &oracle::Bound) -> Result<Vec<(Name, Name, Verdict)>, String>`: each mapped rule renamed by the map, defs expanded, ⊥ `canon`, then `oracle::equivalent` (D10, D56); `deep_lines(&verdicts, &Bound) -> Result<String, String>`: cli's lines, `Differ` → Err
- lib: `compose(&Map, &Map) -> Result<Map, String>`, `A -> B` then `B -> C`: lines & elements chained; drops = m1's + A items whose image m2 drops; adds = m2's + images of m1's adds (V9)
- many-to-one elements of a sort lose its distinctions: the sort is then listed in `drops` as well as mapped (V3)

## §V INVARIANTS

V1: every source item mapped | in `drops`; every target item mapped-to | in `adds`; else refuse (D18).
V2: element correspondence explicit per mapped sort: list | `same` (D46).
V3: domain sort ? many-to-one, lost distinctions ∈ `drops`; codomain sort of a goal `find` ! one-to-one ∴ `back` exists (D46).
V4: `back` refuses a fill element w/ no way back, naming it (D46).
V5: each mapped rule `canon::same` after renaming & `def` expansion (D10, D56).
V6: goal travels: every goal `find` mapped | dropped (then unanswered); target ⊥ travels (D47, D14).
V7: direction derived, ⊥ declared: drop = rule | measure a source `target` mentions (lens never sees that target); only drops → relaxation · only adds → restriction · both → mixed · neither → exact (D41).
V8: extension B of A declares only new items, changes nothing of A; map B → A drops exactly B's additions (D30).
V9: composition accumulates drops & adds, ⊥ cancels (D20).
V10: hint = names failing component mentions ∩ lens drops; empty → failure blamed on fill (D40).

## §T TASKS

id|status|task|cites
T1|x|completeness of drops & adds|V1
T2|x|element correspondence, `forth`, `back`|V2,V3,V4
T3|x|rule check via `canon`|V5
T4|x|goal & target travel|V6
T5|x|direction|V7
T6|x|extensions|V8
T7|x|composition|V9
T8|x|hints|V10
T9|x|dropped target measure relaxes|V7

## §B BUGS

id|date|cause|fix
