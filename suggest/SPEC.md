# SPEC

## §G GOAL

optional companion: on-device embedding model lists catalogue puzzles that look close to a problem (D33). hints for the owner, ⊥ input to any check.

## §N NAV

rel|path|lens
up|.|-
self|suggest|optional lens-suggestion companion, local model
sib|exact|rationals, outward-rounded intervals, reproducible sums, integer dot products
sib|syntax|parser & canonical printer ∀ file kinds, fmt, version line, input limits
sib|canon|canonical form of formulas, same-formula check
sib|eval|rule evaluation on given data & fill
sib|oracle|bounded solver: equivalence & fills over small domains
sib|measure|measure trait & process wire, allowlist, exactness, ladder, cross checks, witnesses, worker priority
sib|synth|synthetic givens w/ planted answers, SplitMix64
sib|map|mapping checks: drops & adds, elements, direction, extensions, composition, hints
sib|lens|split briefs, gather fills, verdicts on original, report & exit code
sib|cli|the puzzle binary: args, files, printing

## §C CONSTRAINTS

- OUTSIDE core: own crate `puzzle-suggest` in `suggest/`, ⊥ imported by `puzzle-notation`; ? depends on `puzzle-notation` for `syntax`.
- model local; ? Neural Engine via CoreML | any hardware. ⊥ network.

## §I INTERFACES

- cmd: `puzzle-suggest <file.puz>` → names of catalogue puzzles, 1 per line

## §V INVARIANTS

V1: output = names only; ⊥ writes mapping | lens file (D33).
V2: ⊥ core crate reads its output (`.:V1`).

## §T TASKS

id|status|task|cites
T1|.|embedding of puzzle structure & catalogue index|V1
T2|.|`puzzle-suggest` cmd|V1,V2

## §B BUGS

id|date|cause|fix
