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
sib|cli|the puzzlith binary: args, files, printing
sib|suggest|optional lens-suggestion companion, `puzzlith suggest`

## §C CONSTRAINTS

- depends on `syntax`, `eval`, `measure`, `oracle`, `exact`: a planted fill is checked against rules (eval) & targets (measure's catalogue).
- ⊥ float in generation.

## §I INTERFACES

- lib: `SplitMix64::new(seed)`, `next_u64()`: `x += 0x9E3779B97F4A7C15; z = x; z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9; z = (z ^ (z >> 27)) * 0x94D049BB133111EB; z ^ (z >> 31)`, wrapping u64; `below(n)` = `next_u64() % n`
- lib: `verify(&Puzzle, &Given, &Fill)`: every rule holds & every target passes
- lib: `synth(&Puzzle, size, seed) -> Result<(Given, Fill), String>`: catalogue puzzles by name: `party-tables` (size kids, 2 tables, quarrels only across tables, noise capped so no table passes 6), `graph-colouring` (size nodes, 3 colours, edges only across colours). The planted fill is checked by every rule & target before it is returned
- lib: `generic(&Puzzle, size, seed, &oracle::Search)`, any puzzle: sort S → `size` elements `<s>1..`; each given tuple kept on `below(2) = 0`; given fn values lo + `below(hi - lo + 1)`; decl order. then `find_fill`, `verify`; ⊥ fill → refuse w/ candidates tried
- cmd (cli): `puzzlith synth [--tries <n> --ints <lo>..<hi>] <x.puz> <size> <seed> <out-dir>`; flags → `generic` → `<out-dir>/<puzzle>.given` & `.fill`

## §R RESEARCH

id|topic|finding|src
R1|patent search, SplitMix64|2026-11-29: Google Patents splittable & pseudorandom, assignee Oracle, inventor Steele; "weyl sequence" & mix ≥2007; web. live: EP3362887B1 / US10922052B2 (prio 2015-10-12), claim 1 ! ≥2 PRNGs combined nonlinearly; US11392350B2 (prio 2019-06-18), salted collection on ≥2 parallel threads. US20150095389A1 (prio 2013, SplitMix itself) ABANDONED. here 1 Weyl stream + 1 mix, 1 thread ∴ ⊥ reads on claims ∴ CLEAR. US claims of US10922052B2 ⊥ read (EP only). ⊥ FTO opinion|Steele, Lea, Flood OOPSLA 2014

## §V INVARIANTS

V1: same (puzzle, size, seed, tries) → byte-identical files on every platform (`.:V2`).
V2: planted fill satisfies every rule & target, checked by `eval` before write; else refuse.
V3: `tries` explicit, ⊥ default; refusal names candidates tried; ⊥ reseeding (D2).

## §T TASKS

id|status|task|cites
T1|x|SplitMix64 w/ published test vectors|V1
T2|x|planting rules ∀ catalogue puzzles|V2
T3|x|generic synth via `oracle`|V2,V3

## §B BUGS

id|date|cause|fix
