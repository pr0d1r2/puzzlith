# SPEC

## §G GOAL

`split` & `gather`: lens briefs out, fills back, verdicts on original, report & exit code (D9, D13, D14, D47, D49, D53, D58).

## §N NAV

rel|path|lens
up|.|-
self|lens|split briefs, gather fills, verdicts on original, report & exit code
sib|exact|rationals, outward-rounded intervals, reproducible sums, integer dot products
sib|syntax|parser & canonical printer ∀ file kinds, fmt, version line, input limits
sib|canon|canonical form of formulas, same-formula check
sib|eval|rule evaluation on given data & fill
sib|oracle|bounded solver: equivalence & fills over small domains
sib|measure|measure trait & process wire, allowlist, exactness, ladder, cross checks, witnesses, worker priority
sib|synth|synthetic givens w/ planted answers, SplitMix64
sib|map|mapping checks: drops & adds, elements, direction, extensions, composition, hints
sib|cli|the puzzle binary: args, files, printing
sib|suggest|optional lens-suggestion companion, local model

## §C CONSTRAINTS

- depends on `syntax`, `map`, `eval`, `measure`, `exact`.

## §I INTERFACES

- lib: `split(&Lenses, &Given) -> Vec<Brief>`
- lib: `gather(&Lenses, results, opts{confirm, foreground}) -> (Report, ExitCode)`
- report (D58), per lens: name · mapping · checked puzzle · direction · keeps/drops/adds · each goal `find` answered | unanswered · per component: expression, bound, `pass`/`fail`/`undecided`, `exact`/`within q`, `single`/`confirmed`/`certified`, deciding step · `resolved` | `impossible` · hints. then: conflicting fills · dominance · exit code · raw `within` values section

## §V INVARIANTS

V1: brief holds only lens puzzle & translated given; ⊥ name | datum of original (D9).
V2: fill accepted only if it names its puzzle, fills only that puzzle's `find`s & uses only its given's elements (D53).
V3: each fill mapped back & checked on ORIGINAL rules & target (D9, D47).
V4: puzzle w/o target → resolved iff rules hold & every goal `find` filled (D47).
V5: objective w/o bound ⊥ resolves; optimality counts only w/ certified witness (D47, D42).
V6: report = exactly D58 fields; verdict sections byte-identical across runs; `within` raw values in own section (D52, D58).
V7: 2 lenses fill 1 gap differently → both reported, ⊥ chosen (D14).
V8: dominance reported only when ≥ on EVERY component; ⊥ weights (D13).
V9: `impossible` only for relaxation + certified no-solution (D41).
V10: 1 lens resolved & another impossible → refused as contradiction (D49).
V11: `share` lines checked: sorts declared & both givens list same element names (D56).

## §T TASKS

id|status|task|cites
T1|.|`split` & brief layout|V1
T2|.|fill parse & checks|V2
T3|.|map back & check on original|V3,V4,V5
T4|.|report writer|V6
T5|.|conflicts & dominance|V7,V8
T6|.|impossible & contradiction|V9,V10
T7|.|`share` checks|V11
T8|.|exit code selection per `.:V8`|-

## §B BUGS

id|date|cause|fix
