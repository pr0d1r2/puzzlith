# SPEC

## §G GOAL

parse & print every notation file kind; `fmt`; version line; input limits. 1 canonical layout per file.

## §N NAV

rel|path|lens
up|.|-
self|syntax|parser & canonical printer ∀ file kinds, fmt, version line, input limits
sib|exact|rationals, outward-rounded intervals, reproducible sums, integer dot products
sib|canon|canonical form of formulas, same-formula check
sib|eval|rule evaluation on given data & fill
sib|oracle|bounded solver: equivalence & fills over small domains
sib|measure|measure trait & process wire, allowlist, exactness, ladder, cross checks, witnesses, worker priority
sib|synth|synthetic givens w/ planted answers, SplitMix64
sib|map|mapping checks: drops & adds, elements, direction, extensions, composition, hints
sib|lens|split briefs, gather fills, verdicts on original, report & exit code
sib|cli|the puzzlith binary: args, files, printing
sib|suggest|optional lens-suggestion companion, `puzzlith suggest`

## §C CONSTRAINTS

- hand-written recursive-descent parser. ⊥ parser generator.
- input untrusted (`.:V14`): limits & refusals before anything else reads it.
- ⊥ defaults: every name declared, every quantifier names its sort (D2).

## §I INTERFACES

- lib: `parse_puzzle` · `parse_given` · `parse_map` · `parse_lenses` · `parse_fill`, each `(file, text)` → AST | `Refusal{file, pos, reason}`. report parser ∈ `lens`, which owns the report format (D58)
- lib: `check_puzzle(file, text, base)` → `Puzzle` | `Refusal`, base = the puzzle an extension extends · `check_given(&[&Puzzle], file, text)` → `Given` | `Refusal`: names declared before use, arities, sorts, duplicates, reals kept out of rules, data total & in its sorts (V4, V8, V9)
- lib: `check_fill(&[&Puzzle], &Given, file, text)` → `Fill` | `Refusal` w/ line: names the top puzzle; ∀ line a declared find, once; each element ∈ its sort, listed once; sort-valued → element of target sort, number-valued → number. partial fill ok: gaps = unanswered (`.:V14`)
- lib: `print_*` per kind → canonical text; `fmt(file, text) -> Result<String, Refusal>`, kind from the header line
- grammar, puzzle: `puzzle <name> [extends <name>]` · `sort S` · `given R(S, ..)` · `given f: S -> T` · `find f: S -> T` · `rule <name>: <formula>` · `def N(x: S, ..) := <formula>` · `measure m: <type> -> <type> (exact | within <q> | ladder (<step>, ..)) by <name> [also <name>, ..]` · `goal f, .. [minimise m | maximise m]` · `target <cmp>, ..`
- grammar, formula: `forall x: S, y: T. φ` · `exists` · `and` · `or` · `not` · `=>` · `<=>` · `=` · `!=` · `< <= > >=` · `+ - * /` · integer & `n/d` literals · application `f(x)`
- grammar, given: `S = a, b` · `R = (a, b), ..`, unary facts too: `R = (a)` · `f = a 3, b 1`
- grammar, map: `sort A => B` + `elements a => b, .. | same` · `given` · `find` · `rule` · `measure` lines · `drops <names> | none` · `adds <names> | none`
- grammar, lenses: `lenses <puzzle>` · `lens <name> via <file>` · `share <p>.<S> = <q>.<T>`
- grammar, fill: `fill <puzzle>` · `f = a x, b y`; a value is a name | number
- grammar, none: `none <puzzle>` · 1 line `exhausted <n>`; `parse_none` → `NoSolution{puzzle, exhausted}`, `print_none`, `fmt`
- lexis: ASCII only. line 1 = version line; line 2 = header; body lines indented 2 spaces, `elements` 4. name = letter then letters, digits, `_`, `-` (`party-tables`); binary minus ! spaced. number = `-`? digits, then `/digits` | `.digits` & ? `e-?digits` (`1e-9`). ⊥ comments: `#` refused, so `fmt` loses nothing
- precedence, loosest first: `<=>` · `=>` (right) · `or` · `and` · `not` · comparison · `+ -` · `* /` (left); a quantifier body runs to the end of its group

## §R RESEARCH

id|topic|finding|src
R1|patent search, coverage-guided fuzzing|2026-11-29 rerun, Google Patents claims & status: claim 1 read, live: CyberArk US11620129B1 (detects fuzzing), EP3660684B1 (barrier solving), Samsung SDS US12602311B2 (dormant instrumentation), Bosch US12282412B2 (hw breakpoints), Irdeto US11366748B1 (ranked queues), Samsung US11868238B2 (resource feedback), Google US10095610B2 (RNN): each ! element stock libFuzzer ⊥ has ∴ CLEAR. bare loop = AFL 2013, libFuzzer 2015. test gate only, ⊥ shipped. Espacenet, Lens blocked|patents.google.com

## §V INVARIANTS

V1: `parse(print(ast)) = ast` ∀ file kind; property-tested.
V2: `print` canonical ∴ `fmt` idempotent (`.:V3`).
V3: every refusal names file, line, column & reason.
V4: unknown keyword, undeclared name, sort mismatch, duplicate declaration, duplicate given fact → refused, ⊥ guessed.
V5: limits 16 MiB per file & nesting depth 64 checked before parse; over → exit 2 (`.:V5`).
V6: version line checked first (`.:V4`).
V7: given relations closed-world: fact ⊥ listed = false; stated once here, ⊥ a default per file (D45).
V8: rules & defs ⊥ hold a `Real` term; reals reach verdicts only through targets (`.:V10`, D57).
V9: given data total: ∀ declared sort 1 elements line, ∀ given function 1 value per element of its domain; facts & values only over listed elements, each fact once.

## §T TASKS

id|status|task|cites
T1|x|lexer w/ positions & limits|V3,V5,V6
T2|x|puzzle parser incl. formulas, `def`, `extends`|V4
T3|x|given, map, lenses, fill parsers; report parser ∈ `lens`|V4,V7
T4|x|canonical printer ∀ kinds|V1,V2
T5|x|round-trip property tests ∀ kinds|V1
T6|x|`cargo-fuzz` target over every parser & `fmt`, seeded from the party fixtures & `catalogue/`|V5
T7|x|`check_puzzle` & `check_given`: scope, arity, sorts, totality|V4,V8,V9
T8|x|`check_fill`: a fill refused at its line & column|V3

## §B BUGS

id|date|cause|fix
