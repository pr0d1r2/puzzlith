# Using puzzlith

`puzzlith help` lists every command form. This page covers the loop the
commands make up, the report it ends with, and how measures run.

## The loop: check, split, solve, gather

1. **Write the puzzle and its data**, and check them:

   ```sh
   puzzlith check party-tables.puz party.given
   ```

2. **Write a lens** to a puzzle you know how to solve, and check it.
   `check` names what the lens keeps, drops and adds, and its direction.
   `--deep` also compares every mapped rule on small models, with the bound
   stated:

   ```sh
   puzzlith check party-to-colouring.map
   puzzlith check --deep 3 200 party-to-colouring.map
   ```

   A puzzle refers to others by name: puzzle `p` is the file `p.puz` beside
   the file that names it.

3. **Collect lenses** in a `.lenses` file and **split** it. Every lens gets
   a directory holding the lens puzzle and the original data translated
   through the map. Nothing of the original puzzle goes in, so whoever
   solves the brief sees only the lens:

   ```sh
   puzzlith split party.lenses party.given briefs/
   # briefs/colouring/graph-colouring.puz
   # briefs/colouring/graph-colouring.given
   ```

4. **Solve each brief** however you like: by hand, with a solver, another
   tool or a model. Write the answer as `<results-dir>/<lens>.fill`. To
   claim the brief has no answer, write `<lens>.none` with the count of
   your exhausted search instead.

5. **Gather.** Every fill is mapped back through its lens and checked
   against the original rules and target. The report goes to stdout:

   ```sh
   puzzlith gather party.lenses party.given results/
   ```

Each answer counts only once it passes the checks. A fill from someone
else is untrusted input. It is refused with the file, the line and the
reason, and nothing in it that was not checked is believed.

## The report

The report is written in the notation (`report <puzzle>`). Each lens gets a
block:

| Line | Meaning |
| --- | --- |
| `via`, `checked` | the map, and the original puzzle the answer was checked on |
| `direction` | `exact`, `relaxation`, `restriction` or `mixed` |
| `keeps`, `drops`, `adds` | the lens's lists, from `check` |
| `concepts dropped` | names in an extension that the lens never maps |
| `answered <find>` / `unanswered <find> missing ..` | which goal finds the fill gave |
| `rule <name> holds` / `fails <binding>` | each original rule, on the mapped-back answer |
| `target .. pass` / `fail` / `undecided` | each target part, with exactness, ladder step and the exact values compared (`at loudness(seat) = 5`) |
| `hint <names>` | the dropped names a failing part mentions: the lens left out what the original needed |
| `no solution certified exhausted <n>` | a `.none` claim that passed its check |
| `resolved` / `unresolved` / `impossible` | the lens's verdict |

After the blocks come `conflicts`, `dominates` and `exit <n>`.
`conflicts` lists the gaps two lenses filled differently, with each fill;
none is chosen. `dominates` lists the pairs where one lens grades at least
as well as another on every target part and better on at least one. Raw
`within` values come last, under `values`. Lenses stay side by side: there
is no combined score, average or vote.

## Exit codes

| Command | Codes |
| --- | --- |
| `check`, `fmt --check`, `split`, `extend`, `synth`, `suggest` | `0` ok, `1` refused, `2` bad input |
| `check --cross` | `0` agree, `1` disagree or tolerance exceeded, `2` bad input |
| `gather` | the first that applies: `2` bad input, `1` refused, `4` impossible, `0` resolved, `5` undecided, `3` unresolved |

## Determinism

Every command is deterministic: the same input files give byte-identical
stdout and files. There is no clock, no unseeded randomness and no hash
order in the output, and the test suite runs every command twice and
compares the bytes. `synth` takes its seed as an argument. The only clock
is a measure's allowlisted timeout, and it can only refuse a measure. It
never changes a value.

## Synthetic data

`synth` writes a `.given` and a planted `.fill` that satisfies the puzzle.
Its output is byte-identical for the same seed. Catalogue puzzles have
planting rules. Any other puzzle needs `--tries <n> --ints <lo>..<hi>`,
which searches for a fill with the bounded solver:

```sh
puzzlith synth party-tables.puz 12 7 out/
puzzlith synth --tries 1000 --ints 0..9 my.puz 5 7 out/
```

## Measures

A puzzle only *names* a measure (`measure loudness: .. by group-max-noise`).
The code that computes it is never read from a puzzle, given, map or fill.
A measure is one of two kinds:

- **Built in.** `group-max-<f>` is the largest per-group sum of given
  function `f`. `tanimoto-<R>` and `passing-<R>` are computed over relation
  `R`. `interval-iou` is computed over given functions `start` and `end`.
- **An allowlisted executable.** It is listed in
  `$XDG_CONFIG_HOME/puzzlith/measures`, and only on your machine:

  ```text
  puzzlith 1
  measures
    allow table-calm = /opt/measures/table-calm sha256-<hex> licence MIT timeout 5
  ```

  The executable runs only if its content still matches the hash. It runs
  with a cleared environment and at background priority. It gets one JSON
  batch on stdin and answers with one value per input on stdout. The
  protocol is in [`measure/SPEC.md`](../measure/SPEC.md).

A measure declares its exactness. `exact` values are compared exactly.
`within <q>` values become intervals, so a comparison that straddles a
bound is `undecided`, not passed. A `ladder` retries at the next precision
when a step is undecided.

`also <impl>` names extra implementations of the same measure. Then
`puzzlith check --cross <dir>` reruns every measure call through every
implementation and reports `confirmed` or `single` per call. It refuses
any disagreement and prints every value. It never picks a winner.

## Suggestions

`puzzlith suggest <x.puz> <catalogue-dir>` prints up to three catalogue
puzzles whose structure looks closest. The comparison ignores names. It
helps you decide which lens to write, but it is only a hint: no check
reads its output, and it never writes a map.
