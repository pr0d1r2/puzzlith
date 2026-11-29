# The notation

Every puzzlith file is plain ASCII text. Line 1 is the version line,
`puzzlith 1`. Line 2 is a header that names the file's kind. Body lines are
indented two spaces, and `elements` lines four. There are no comments: a
`#` is refused, so `puzzlith fmt` never loses anything when it rewrites a
file in canonical layout.

A name starts with a letter, followed by letters, digits, `_` or `-`
(`party-tables`), so a binary minus needs spaces around it. A number is an
integer, a fraction `n/d`, or a decimal with an optional exponent (`1e-9`).

| Kind | Header | Holds |
| --- | --- | --- |
| `.puz` | `puzzle <name> [extends <name>]` | sorts, data shape, gaps, rules, goal, target |
| `.given` | `given <puzzle>` | the elements of every sort, every fact and value |
| `.map` | `map <from> -> <to>` | a lens: what carries across, what is dropped and added |
| `.lenses` | `lenses <puzzle>` | one problem and the lenses to try on it |
| `.fill` | `fill <puzzle>` | an answer: a value for each `find` |
| `.none` | `none <puzzle>` | a claim that no answer exists, with its search count |
| `.report` | `report <puzzle>` | what `gather` found, in the same notation |

The grammar's source of truth is [`syntax/SPEC.md`](../syntax/SPEC.md).

## Puzzle (`.puz`)

```text
puzzlith 1
puzzle party-tables
  sort Kid
  sort Table
  given Quarrel(Kid, Kid)
  given noise: Kid -> Int
  find seat: Kid -> Table
  rule apart: forall a: Kid, b: Kid. Quarrel(a, b) => seat(a) != seat(b)
  measure loudness: (Kid -> Table) -> Int exact by group-max-noise
  goal seat
  target loudness(seat) <= 6
```

- `sort S`: a finite set of elements. The elements themselves live in the
  data.
- `given R(S, T)`: a relation, which is true or false for each tuple.
  `given f: S -> T`: a function into a sort or into numbers (`Int`,
  `Rational`, `Real`).
- `find f: S -> T`: a gap that an answer fills.
- `rule <name>: <formula>`: has to hold for an answer to count.
- `def N(x: S, ..) := <formula>`: a named formula, expanded where it is
  used. A recursive `def` is refused.
- `measure m: <in> -> <out> <exactness> by <impl> [also <impl>, ..]`: a
  value computed outside the rules, by a named implementation (see
  [measures](USAGE.md#measures)). Exactness is one of:
  - `exact`
  - `within <q>`
  - `ladder (<step> within <q>, .., exact)`: a ladder of precisions tried
    in order.
- `goal f, .. [minimise m | maximise m]`: the finds an answer must give,
  and an optional objective.
- `target <comparison>, ..`: when an answer is good enough, for example
  `loudness(seat) <= 6`.
- `extends <base>`: the puzzle adds declarations to its base puzzle.
  `puzzlith extend <m.map>` writes a skeleton of one.

Rules are exact. They use integers and exact rationals only. Real numbers
come only from measures, and only target bounds compare them.

### Formulas

`forall x: S, y: T. φ`, `exists`, `and`, `or`, `not`, `=>`, `<=>`, `=`,
`!=`, `<`, `<=`, `>`, `>=`, `+`, `-`, `*`, `/`, integer and `n/d`
literals, and application `f(x)`.

Precedence, loosest first: `<=>`, `=>` (right-associative), `or`, `and`,
`not`, comparison, `+ -`, `* /` (left-associative). A quantifier's body
runs to the end of its group.

## Data (`.given`)

```text
puzzlith 1
given party-tables
  Kid = ana, ben, cai, dan
  Table = red, blue
  Quarrel = (ana, ben), (ben, cai), (cai, dan)
  noise = ana 3, ben 1, cai 2, dan 4
```

- A sort lists its elements.
- A relation lists its true tuples. A unary fact is written `(a)`.
- A function lists one value per element.

The data must be total, and every value must be in its sort.

## Lens (`.map`)

```text
puzzlith 1
map party-tables -> graph-colouring
  sort Kid => Node
    elements ana => n1, ben => n2, cai => n3, dan => n4
  sort Table => Colour
    elements red => one, blue => two
  given Quarrel => Edge
  find seat => paint
  rule apart => differ
  drops noise, loudness
  adds none
```

- Every sort maps to a sort. Its `elements` line maps every element, or is
  written `same`.
- `given`, `find`, `rule` and `measure` lines map items one to one.
- A mapped rule must be the same formula once the mapping is applied, up
  to a canonical form: `def`s expanded, bound variables renamed,
  `and`/`or` operands flattened and ordered, `=>` rewritten as `or`, and
  number literals read exactly (`2/4` = `0.5`). The check is sound but
  not complete: two equivalent rules written very differently may still
  be refused. `check --deep` adds a bounded comparison on small models.
- `drops` names everything of the source the lens leaves out, and `adds`
  names everything new on the target side, or says `none`. A name missing
  from both is refused.

`puzzlith check <m.map>` prints what the lens keeps, drops and adds, and
its direction, which is derived from those lists, never declared:

- `exact`: nothing dropped or added.
- `relaxation`: the lens only drops a rule, or a measure that the
  source's target mentions. An answer must still be checked on the
  original.
- `restriction`: the lens only adds, so it may miss answers.
- `mixed`: it does both.

## Lens set (`.lenses`)

```text
puzzlith 1
lenses similar-molecules
  lens spheres via molecules-to-spheres.map
  goal near maximise likeness
```

One `lens <name> via <file>.map` line per lens. The path is relative to
the lens set. A `share <p>.<S> = <q>.<T>` line says that two puzzles name
the same elements. That is the only way elements link across puzzles, and
the line is checked against both data files.

## Answer (`.fill`) and no-answer claim (`.none`)

```text
puzzlith 1
fill graph-colouring
  paint = n1 one, n2 two, n3 one, n4 two
```

A fill gives each `find` one line, with a value per element. A partial fill
is allowed; its gaps are reported as unanswered. A `.none` file claims there
is no answer:

```text
puzzlith 1
none graph-colouring
  exhausted 16
```

puzzlith checks the claim by rerunning its own bounded search and
requiring exactly that count. A claim that fails the check is refused.

## Report (`.report`)

`gather` prints its report in the notation, so `puzzlith fmt` and the
parser accept it like any other file. [USAGE.md](USAGE.md#the-report)
explains the lines.
