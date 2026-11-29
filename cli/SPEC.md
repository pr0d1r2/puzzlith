# SPEC

## §G GOAL

`puzzlith` binary: thin layer over the libs (D22).

## §N NAV

rel|path|lens
up|.|-
self|cli|the puzzlith binary: args, files, printing
sib|exact|rationals, outward-rounded intervals, reproducible sums, integer dot products
sib|syntax|parser & canonical printer ∀ file kinds, fmt, version line, input limits
sib|canon|canonical form of formulas, same-formula check
sib|eval|rule evaluation on given data & fill
sib|oracle|bounded solver: equivalence & fills over small domains
sib|measure|measure trait & process wire, allowlist, exactness, ladder, cross checks, witnesses, worker priority
sib|synth|synthetic givens w/ planted answers, SplitMix64
sib|map|mapping checks: drops & adds, elements, direction, extensions, composition, hints
sib|lens|split briefs, gather fills, verdicts on original, report & exit code
sib|suggest|optional lens-suggestion companion, `puzzlith suggest`

## §C CONSTRAINTS

- depends on every core module & `suggest`. ⊥ logic beyond args, files & printing.
- package `puzzlith`, bin `puzzlith` (D17).

## §I INTERFACES

- lib: `run(args, stdout, stderr) -> u8`: the whole command in process, so tests reach it; `main` only passes `std::env::args` & exits with the code
- cmd: `puzzlith check <x.puz> [<x.given>]` · `puzzlith check <m.map>` · `puzzlith fmt [--check] <file>` · `puzzlith split <l.lenses> <x.given> <out-dir>` · `puzzlith gather <l.lenses> <x.given> <results-dir>` · `puzzlith synth [--tries <n> --ints <lo>..<hi>] <x.puz> <size> <seed> <out-dir>` · `puzzlith extend <m.map>` · `puzzlith show <m.map>` · `puzzlith suggest <x.puz> <catalogue-dir>`
- `check --deep <size> <models> <m.map>`: `check`'s lines, then per mapped rule `deep <a> => <b> equal <models> models size <size>`; `Differ` → exit 1 naming model & both truths; size or models 0 → exit 2 naming it (0 models proves nothing)
- `check --cross <dir>`: each `<p>.puz` in dir, name order, w/ `<p>.given` & `<p>.fill`; registry = catalogue + allowlist `$XDG_CONFIG_HOME/puzzlith/measures` if present, background; targets evaluated, every measure call rerun by `by` + `also` impls via `measure::cross`; 1 line per call `cross <p> <measure> confirmed | single`; disagree → exit 1 w/ every value
- `synth --tries`: any puzzle via `synth::generic`, `Search{ints, tries}` as given; tries 0 | lo > hi | ⊥ `..` → exit 2 naming it; ⊥ fill → exit 1 w/ the count
- `extend` prints `puzzle <src>-extended extends <src>` w/ the target's declaration of every name the map adds: a skeleton, ⊥ checked (D30)
- `show` prints 1 line per mapped item: source declaration `=>` target declaration, then the drops & adds
- files by name: puzzle `p` is `p.puz` beside the file that names it (a map's header, an `extends`, a lens set); a lens `via` path is relative to its lens set; a session's fill for lens `l` is `<results-dir>/l.fill`, read via `syntax::check_fill` against the lens chain & brief (`--cross`: its puzzle & given)
- `split` writes `<out-dir>/<lens>/` holding the lens puzzle files and `<lens puzzle>.given`, nothing of the original (`lens:V1`)
- `fmt` rewrites the file in place; `--check` writes nothing, exit 1 when it would change; a `report` header → `lens::fmt_report`
- measures: built-in catalogue: `group-max-<f>` = `GroupMax` over given fn `f` · `tanimoto-<R>` = `Tanimoto` over relation `R` · `interval-iou` = `IntervalIou` over given fns `start`, `end`
- out: reports & printed files on stdout; refusals on stderr as `file:line:col: reason`; unreadable file → `<path>: cannot read it: <reason>`, ⊥ `os error` codes; parse failures exit 2, check failures exit 1
- args: `help` → usage on stdout, exit 0, 1 form per line + purpose. bad args → stderr, exit 2: unknown command named as unknown; known command → args it got + only its forms

## §V INVARIANTS

V1: every result-changing parameter explicit: `--size`, `--seed`, `--tries`, `--bound`; ⊥ default (D2).
V2: exit codes exactly `.:V8`.
V3: ⊥ check or verdict computed here; all from libs (D22).

## §T TASKS

id|status|task|cites
T1|x|arg parsing, ⊥ defaults|V1
T2|x|`check`, `fmt`|V2,V3
T3|x|`split`, `gather`|V2,V3
T4|x|`check --deep`, `check --cross`|V2,V3
T5|x|`synth`, `show`, `extend`|V2,V3
T6|x|`synth --tries --ints` reaches `synth::generic`|V1

## §B BUGS

id|date|cause|fix
