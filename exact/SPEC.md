# SPEC

## §G GOAL

exact & interval arithmetic for rules, bounds & measures: rationals, outward-rounded intervals, reproducible float sums. what makes `.:V10` & precision ladder (D39) possible.

## §N NAV

rel|path|lens
up|.|-
self|exact|rationals, outward-rounded intervals, reproducible sums, integer dot products
sib|syntax|parser & canonical printer ∀ file kinds, fmt, version line, input limits
sib|canon|canonical form of formulas, same-formula check
sib|eval|rule evaluation on given data & fill
sib|oracle|bounded solver: equivalence & fills over small domains
sib|measure|measure trait & process wire, allowlist, exactness, ladder, cross checks, witnesses, worker priority
sib|synth|synthetic givens w/ planted answers, SplitMix64
sib|map|mapping checks: drops & adds, elements, direction, extensions, composition, hints
sib|lens|split briefs, gather fills, verdicts on original, report & exit code
sib|cli|the puzzle binary: args, files, printing
sib|suggest|optional lens-suggestion companion, local model

## §C CONSTRAINTS

- pure Rust. big-int via `num-bigint` ? (permissive, `.:§C`) | own; ⊥ `rug`, ⊥ `malachite` (LGPL).
- ⊥ float inside `Rational`. floats enter only through `Interval` & `repro_sum`.
- reproducible summation = technique from 2013 (`.:R24`) ∴ dated patent search in §R BEFORE `repro_sum` ships (`.:§C`).

## §I INTERFACES

- lib: `Rational` — exact, normalised (gcd 1, denominator > 0), total order, `+ - * /`, parse & print as `n/d` | integer
- lib: `Interval` — `[lo, hi]` of f64, outward rounded; `side_of(bound) -> Below | Above | Straddles`
- lib: `repro_sum(&[f64]) -> f64` — bit-identical ∀ order & platform
- lib: `exact_dot(&[i64], &[i64]) -> Result<BigInt, ExactError>` — integer dot product for bit-vector measures (D32); `i128` while it fits, big-int after (V5); unequal lengths → `LengthMismatch`

## §V INVARIANTS

V1: `Rational` ops exact & normalised ∴ equal values → equal bytes when printed.
V2: `Interval` op result encloses true real result (outward rounding).
V3: `side_of` answers `Below`/`Above` only when WHOLE interval on 1 side; else `Straddles` (D39).
V4: `repro_sum` result independent of input order & platform; property-tested over permutations.
V5: ⊥ panic: overflow → big-int; divide by zero → error value, ⊥ inf, ⊥ NaN.

## §T TASKS

id|status|task|cites
T1|x|`Rational` w/ big-int fallback|V1,V5
T2|x|`Interval` outward rounding, `side_of`|V2,V3
T3|.|patent search for binned reproducible summation, dated, in §R|-
T4|.|`repro_sum` after T3 clear|V4
T5|.|`exact_dot`|V5

## §B BUGS

id|date|cause|fix
