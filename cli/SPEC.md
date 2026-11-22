# SPEC

## §G GOAL

`puzzle` binary: thin layer over the libs (D22).

## §N NAV

rel|path|lens
up|.|-
self|cli|the puzzle binary: args, files, printing
sib|exact|rationals, outward-rounded intervals, reproducible sums, integer dot products
sib|syntax|parser & canonical printer ∀ file kinds, fmt, version line, input limits
sib|canon|canonical form of formulas, same-formula check
sib|eval|rule evaluation on given data & fill
sib|oracle|bounded solver: equivalence & fills over small domains
sib|measure|measure trait & process wire, allowlist, exactness, ladder, cross checks, witnesses, worker priority
sib|synth|synthetic givens w/ planted answers, SplitMix64
sib|map|mapping checks: drops & adds, elements, direction, extensions, composition, hints
sib|lens|split briefs, gather fills, verdicts on original, report & exit code
sib|suggest|optional lens-suggestion companion, local model

## §C CONSTRAINTS

- depends on every core crate. ⊥ logic beyond args, files & printing.
- package `puzzle-notation`, bin `puzzle` (D17).

## §I INTERFACES

- cmd: every `puzzle` command in `.:§I`
- out: reports & printed files on stdout; refusals on stderr as `file:line:col: reason`

## §V INVARIANTS

V1: every result-changing parameter explicit: `--size`, `--seed`, `--tries`, `--bound`; ⊥ default (D2).
V2: exit codes exactly `.:V8`.
V3: ⊥ check or verdict computed here; all from libs (D22).

## §T TASKS

id|status|task|cites
T1|.|arg parsing, ⊥ defaults|V1
T2|.|`check`, `show`, `fmt`|V2,V3
T3|.|`split`, `gather`, `extend`|V2,V3
T4|.|`synth`, `check --deep`, `check --cross`|V2,V3

## §B BUGS

id|date|cause|fix
