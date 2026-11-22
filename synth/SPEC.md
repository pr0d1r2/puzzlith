# SPEC

## §G GOAL

synthetic given data w/ planted answers, byte-identical per seed (D45, D56): tests & benchmarks w/ known answers.

## §N NAV

rel|path|lens
up|.|-
self|synth|synthetic givens w/ planted answers, SplitMix64
sib|exact|rationals, outward-rounded intervals, reproducible sums, integer dot products
sib|syntax|parser & canonical printer ∀ file kinds, fmt, version line, input limits
sib|canon|canonical form of formulas, same-formula check
sib|eval|rule evaluation on given data & fill
sib|oracle|bounded solver: equivalence & fills over small domains
sib|measure|measure trait & process wire, allowlist, exactness, ladder, cross checks, witnesses, worker priority
sib|map|mapping checks: drops & adds, elements, direction, extensions, composition, hints
sib|lens|split briefs, gather fills, verdicts on original, report & exit code
sib|cli|the puzzle binary: args, files, printing
sib|suggest|optional lens-suggestion companion, local model

## §C CONSTRAINTS

- depends on `syntax`, `eval`, `oracle`, `exact`.
- ⊥ float in generation.

## §I INTERFACES

- lib: `synth(&Puzzle, size, seed, tries) -> (Given, Fill) | Refusal`
- generator: SplitMix64 — `x += 0x9E3779B97F4A7C15; z = x; z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9; z = (z ^ (z >> 27)) * 0x94D049BB133111EB; z ^ (z >> 31)`, wrapping u64
- catalogue puzzles: own planting rule (plant answer, then add only data it satisfies)
- other puzzles: generate given from seed, `oracle::find_fill`; none → next seed `seed+1`, up to `tries`

## §V INVARIANTS

V1: same (puzzle, size, seed, tries) → byte-identical files on every platform (`.:V2`).
V2: planted fill satisfies every rule & target, checked by `eval` before write; else refuse.
V3: `tries` explicit, ⊥ default; report seeds tried (D2).

## §T TASKS

id|status|task|cites
T1|.|SplitMix64 w/ published test vectors|V1
T2|.|planting rules ∀ catalogue puzzles|V2
T3|.|generic synth via `oracle`|V2,V3

## §B BUGS

id|date|cause|fix
