# Catalogue scenarios

Every lens set in `catalogue/`: its files, the command, and the report it prints. The test `the_scenarios_page_shows_what_gather_prints` in `tests/cli/main.rs` runs each command and writes this page from what it prints, so the page matches what the tests check. To rewrite it, run `PUZZLE_SCENARIOS=write cargo test --test cli scenarios`.

## board

The puzzle, `catalogue/slot-board.puz`:

```text
puzzle-notation 1
puzzle slot-board
  sort Slot
  sort Part
  given Passes(Slot, Part)
  given score: Part -> Int
  find pick: Slot -> Part
  rule gated: forall s: Slot. Passes(s, pick(s))
  measure passing: (Slot -> Part) -> Rational exact by passing-Passes
  goal pick
  target passing(pick) >= 1
```

Its data, `catalogue/board.given`:

```text
puzzle-notation 1
given slot-board
  Slot = anchor, scissor, sink, beacon
  Part = p1, p2, p3, p4, p5
  Passes = (anchor, p1), (anchor, p2), (scissor, p3), (sink, p2), (sink, p4), (beacon, p5)
  score = p1 3, p2 1, p3 2, p4 5, p5 4
```

A fill that holds, `catalogue/board.fill`:

```text
puzzle-notation 1
fill slot-board
  pick = anchor p1, scissor p3, sink p4, beacon p5
```

The lens set, `catalogue/board.lenses`:

```text
puzzle-notation 1
lenses slot-board
  lens choice via board-to-choice.map
  lens free via board-to-assignment.map
```

Lens `choice` maps, `catalogue/board-to-choice.map`:

```text
puzzle-notation 1
map slot-board -> choice
  sort Slot => Key
    elements anchor => k1, scissor => k2, sink => k3, beacon => k4
  sort Part => Value
    elements p1 => v1, p2 => v2, p3 => v3, p4 => v4, p5 => v5
  given Passes => Allowed
  find pick => choose
  rule gated => allowed
  drops score, passing
  adds none
```

Lens `choice` answers, `catalogue/board.results/choice.fill`:

```text
puzzle-notation 1
fill choice
  choose = k1 v1, k2 v3, k3 v4, k4 v5
```

Lens `free` maps, `catalogue/board-to-assignment.map`:

```text
puzzle-notation 1
map slot-board -> assignment
  sort Slot => Key
    elements anchor => k1, scissor => k2, sink => k3, beacon => k4
  sort Part => Value
    elements p1 => v1, p2 => v2, p3 => v3, p4 => v4, p5 => v5
  find pick => assign
  drops Passes, score, gated, passing
  adds none
```

Lens `free` answers, `catalogue/board.results/free.fill`:

```text
puzzle-notation 1
fill assignment
  assign = k1 v2, k2 v3, k3 v1, k4 v5
```

Run:

```sh
puzzle gather catalogue/board.lenses catalogue/board.given catalogue/board.results
```

It prints this report and exits 0:

```text
puzzle-notation 1
report slot-board
  lens choice
    via board-to-choice.map
    checked slot-board
    direction relaxation
    keeps Slot, Part, Passes, pick, gated
    drops score, passing
    adds none
    answered pick
    rule gated holds
    target passing(pick) >= 1 pass exact single step 1 at passing(pick) = 1
    resolved
  lens free
    via board-to-assignment.map
    checked slot-board
    direction relaxation
    keeps Slot, Part, pick
    drops Passes, score, gated, passing
    adds none
    answered pick
    rule gated fails s=sink
    target passing(pick) >= 1 fail exact single step 1 at passing(pick) = 3/4
    hint Passes, gated, passing
    unresolved
  conflicts pick(anchor): choice p1, free p2; pick(sink): choice p4, free p1
  dominates choice over free
  exit 0
```

## exam

The puzzle, `catalogue/exam-schedule.puz`:

```text
puzzle-notation 1
puzzle exam-schedule
  sort Exam
  sort Slot
  given Clash(Exam, Exam)
  given Prefers(Exam, Slot)
  find slot: Exam -> Slot
  rule apart: forall a: Exam, b: Exam. Clash(a, b) => slot(a) != slot(b)
  goal slot
```

Its data, `catalogue/exam.given`:

```text
puzzle-notation 1
given exam-schedule
  Exam = maths, physics, history, art, music
  Slot = monday, tuesday, wednesday
  Clash = (maths, physics), (physics, history), (history, maths), (art, music), (maths, art)
  Prefers = (music, monday)
```

A fill that holds, `catalogue/exam.fill`:

```text
puzzle-notation 1
fill exam-schedule
  slot = maths monday, physics tuesday, history wednesday, art tuesday, music monday
```

The lens set, `catalogue/exam.lenses`:

```text
puzzle-notation 1
lenses exam-schedule
  lens colouring via exam-to-colouring.map
```

Lens `colouring` maps, `catalogue/exam-to-colouring.map`:

```text
puzzle-notation 1
map exam-schedule -> graph-colouring
  sort Exam => Node
    elements maths => m, physics => p, history => h, art => a, music => u
  sort Slot => Colour
    elements monday => c1, tuesday => c2, wednesday => c3
  given Clash => Edge
  find slot => paint
  rule apart => differ
  drops Prefers
  adds none
```

Lens `colouring` answers, `catalogue/exam.results/colouring.fill`:

```text
puzzle-notation 1
fill graph-colouring
  paint = m c1, p c2, h c3, a c2, u c1
```

Run:

```sh
puzzle gather catalogue/exam.lenses catalogue/exam.given catalogue/exam.results
```

It prints this report and exits 0:

```text
puzzle-notation 1
report exam-schedule
  lens colouring
    via exam-to-colouring.map
    checked exam-schedule
    direction exact
    keeps Exam, Slot, Clash, slot, apart
    drops Prefers
    adds none
    answered slot
    rule apart holds
    resolved
  conflicts none
  dominates none
  exit 0
```

## molecules

The puzzle, `catalogue/similar-molecules.puz`:

```text
puzzle-notation 1
puzzle similar-molecules
  sort Mol
  sort Feature
  given Has(Mol, Feature)
  find near: Mol -> Mol
  rule other: forall m: Mol. near(m) != m
  measure likeness: (Mol -> Mol) -> Rational exact by tanimoto-Has
  goal near maximise likeness
  target likeness(near) >= 1/2
```

Its data, `catalogue/molecules.given`:

```text
puzzle-notation 1
given similar-molecules
  Mol = a, b, c, d
  Feature = f1, f2, f3, f4
  Has = (a, f1), (a, f2), (b, f1), (b, f2), (b, f3), (c, f3), (c, f4), (d, f2), (d, f3), (d, f4)
```

A fill that holds, `catalogue/molecules.fill`:

```text
puzzle-notation 1
fill similar-molecules
  near = a b, b a, c d, d c
```

The lens set, `catalogue/molecules.lenses`:

```text
puzzle-notation 1
lenses similar-molecules
  lens spheres via molecules-to-spheres.map
```

Lens `spheres` maps, `catalogue/molecules-to-spheres.map`:

```text
puzzle-notation 1
map similar-molecules -> atom-spheres
  sort Mol => Atom
    elements a => p, b => q, c => r, d => s
  sort Feature => Probe
    elements f1 => x1, f2 => x2, f3 => x3, f4 => x4
  given Has => Lit
  find near => hit
  rule other => apart
  drops likeness
  adds none
```

Lens `spheres` answers, `catalogue/molecules.results/spheres.fill`:

```text
puzzle-notation 1
fill atom-spheres
  hit = p q, q p, r s, s r
```

Run:

```sh
puzzle gather catalogue/molecules.lenses catalogue/molecules.given catalogue/molecules.results
```

It prints this report and exits 0:

```text
puzzle-notation 1
report similar-molecules
  lens spheres
    via molecules-to-spheres.map
    checked similar-molecules
    direction relaxation
    keeps Mol, Feature, Has, near, other
    drops likeness
    adds none
    answered near
    rule other holds
    target likeness(near) >= 1/2 pass exact single step 1 at likeness(near) = 2/3
    resolved
  conflicts none
  dominates none
  exit 0
```

## party

The puzzle, `catalogue/party-tables.puz`:

```text
puzzle-notation 1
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

Its data, `catalogue/party.given`:

```text
puzzle-notation 1
given party-tables
  Kid = ana, ben, cai, dan
  Table = red, blue
  Quarrel = (ana, ben), (ben, cai), (cai, dan)
  noise = ana 3, ben 1, cai 2, dan 4
```

A fill that holds, `catalogue/party.fill`:

```text
puzzle-notation 1
fill party-tables
  seat = ana red, ben blue, cai red, dan blue
```

The lens set, `catalogue/party.lenses`:

```text
puzzle-notation 1
lenses party-tables
  lens colouring via party-to-colouring.map
```

Lens `colouring` maps, `catalogue/party-to-colouring.map`:

```text
puzzle-notation 1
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

Lens `colouring` answers, `catalogue/party.results/colouring.fill`:

```text
puzzle-notation 1
fill graph-colouring
  paint = n1 one, n2 two, n3 one, n4 two
```

Run:

```sh
puzzle gather catalogue/party.lenses catalogue/party.given catalogue/party.results
```

It prints this report and exits 0:

```text
puzzle-notation 1
report party-tables
  lens colouring
    via party-to-colouring.map
    checked party-tables
    direction relaxation
    keeps Kid, Table, Quarrel, seat, apart
    drops noise, loudness
    adds none
    answered seat
    rule apart holds
    target loudness(seat) <= 6 pass exact single step 1 at loudness(seat) = 5
    resolved
  conflicts none
  dominates none
  exit 0
```

## spans

The puzzle, `catalogue/interval-match.puz`:

```text
puzzle-notation 1
puzzle interval-match
  sort Span
  given start: Span -> Int
  given end: Span -> Int
  find twin: Span -> Span
  rule other: forall s: Span. twin(s) != s
  measure overlap: (Span -> Span) -> Rational exact by interval-iou
  goal twin
  target overlap(twin) >= 1/3
```

Its data, `catalogue/spans.given`:

```text
puzzle-notation 1
given interval-match
  Span = s1, s2, s3, s4
  start = s1 0, s2 2, s3 10, s4 11
  end = s1 4, s2 6, s3 12, s4 13
```

A fill that holds, `catalogue/spans.fill`:

```text
puzzle-notation 1
fill interval-match
  twin = s1 s2, s2 s1, s3 s4, s4 s3
```

The lens set, `catalogue/spans.lenses`:

```text
puzzle-notation 1
lenses interval-match
  lens pairing via spans-to-pairing.map
```

Lens `pairing` maps, `catalogue/spans-to-pairing.map`:

```text
puzzle-notation 1
map interval-match -> pairing
  sort Span => Thing
    elements s1 => t1, s2 => t2, s3 => t3, s4 => t4
  find twin => mate
  rule other => other
  drops start, end, overlap
  adds none
```

Lens `pairing` answers, `catalogue/spans.results/pairing.fill`:

```text
puzzle-notation 1
fill pairing
  mate = t1 t3, t2 t4, t3 t1, t4 t2
```

Run:

```sh
puzzle gather catalogue/spans.lenses catalogue/spans.given catalogue/spans.results
```

It prints this report and exits 3:

```text
puzzle-notation 1
report interval-match
  lens pairing
    via spans-to-pairing.map
    checked interval-match
    direction relaxation
    keeps Span, twin, other
    drops start, end, overlap
    adds none
    answered twin
    rule other holds
    target overlap(twin) >= 1/3 fail exact single step 1 at overlap(twin) = 0
    hint overlap
    unresolved
  conflicts none
  dominates none
  exit 3
```

## sudoku

The puzzle, `catalogue/sudoku.puz`:

```text
puzzle-notation 1
puzzle sudoku
  sort Opt
  sort Item
  sort Bit
  given Covers(Opt, Item)
  given Taken(Bit)
  find take: Opt -> Bit
  rule covered: forall i: Item. exists o: Opt, b: Bit. Covers(o, i) and Taken(b) and take(o) = b
  rule once: forall i: Item, o: Opt, p: Opt, b: Bit. Covers(o, i) and Covers(p, i) and Taken(b) and take(o) = b and take(p) = b => o = p
  given Clue(Opt)
  rule clues: forall o: Opt, b: Bit. Clue(o) and Taken(b) => take(o) = b
  goal take
```

Its data, `catalogue/sudoku.given`:

```text
puzzle-notation 1
given sudoku
  Opt = r1c1d1, r1c1d2, r1c1d3, r1c1d4, r1c2d1, r1c2d2, r1c2d3, r1c2d4, r1c3d1, r1c3d2, r1c3d3, r1c3d4, r1c4d1, r1c4d2, r1c4d3, r1c4d4, r2c1d1, r2c1d2, r2c1d3, r2c1d4, r2c2d1, r2c2d2, r2c2d3, r2c2d4, r2c3d1, r2c3d2, r2c3d3, r2c3d4, r2c4d1, r2c4d2, r2c4d3, r2c4d4, r3c1d1, r3c1d2, r3c1d3, r3c1d4, r3c2d1, r3c2d2, r3c2d3, r3c2d4, r3c3d1, r3c3d2, r3c3d3, r3c3d4, r3c4d1, r3c4d2, r3c4d3, r3c4d4, r4c1d1, r4c1d2, r4c1d3, r4c1d4, r4c2d1, r4c2d2, r4c2d3, r4c2d4, r4c3d1, r4c3d2, r4c3d3, r4c3d4, r4c4d1, r4c4d2, r4c4d3, r4c4d4
  Item = cell11, cell12, cell13, cell14, cell21, cell22, cell23, cell24, cell31, cell32, cell33, cell34, cell41, cell42, cell43, cell44, row1d1, row1d2, row1d3, row1d4, row2d1, row2d2, row2d3, row2d4, row3d1, row3d2, row3d3, row3d4, row4d1, row4d2, row4d3, row4d4, col1d1, col1d2, col1d3, col1d4, col2d1, col2d2, col2d3, col2d4, col3d1, col3d2, col3d3, col3d4, col4d1, col4d2, col4d3, col4d4, box1d1, box1d2, box1d3, box1d4, box2d1, box2d2, box2d3, box2d4, box3d1, box3d2, box3d3, box3d4, box4d1, box4d2, box4d3, box4d4
  Bit = yes, no
  Covers = (r1c1d1, cell11), (r1c1d1, row1d1), (r1c1d1, col1d1), (r1c1d1, box1d1), (r1c1d2, cell11), (r1c1d2, row1d2), (r1c1d2, col1d2), (r1c1d2, box1d2), (r1c1d3, cell11), (r1c1d3, row1d3), (r1c1d3, col1d3), (r1c1d3, box1d3), (r1c1d4, cell11), (r1c1d4, row1d4), (r1c1d4, col1d4), (r1c1d4, box1d4), (r1c2d1, cell12), (r1c2d1, row1d1), (r1c2d1, col2d1), (r1c2d1, box1d1), (r1c2d2, cell12), (r1c2d2, row1d2), (r1c2d2, col2d2), (r1c2d2, box1d2), (r1c2d3, cell12), (r1c2d3, row1d3), (r1c2d3, col2d3), (r1c2d3, box1d3), (r1c2d4, cell12), (r1c2d4, row1d4), (r1c2d4, col2d4), (r1c2d4, box1d4), (r1c3d1, cell13), (r1c3d1, row1d1), (r1c3d1, col3d1), (r1c3d1, box2d1), (r1c3d2, cell13), (r1c3d2, row1d2), (r1c3d2, col3d2), (r1c3d2, box2d2), (r1c3d3, cell13), (r1c3d3, row1d3), (r1c3d3, col3d3), (r1c3d3, box2d3), (r1c3d4, cell13), (r1c3d4, row1d4), (r1c3d4, col3d4), (r1c3d4, box2d4), (r1c4d1, cell14), (r1c4d1, row1d1), (r1c4d1, col4d1), (r1c4d1, box2d1), (r1c4d2, cell14), (r1c4d2, row1d2), (r1c4d2, col4d2), (r1c4d2, box2d2), (r1c4d3, cell14), (r1c4d3, row1d3), (r1c4d3, col4d3), (r1c4d3, box2d3), (r1c4d4, cell14), (r1c4d4, row1d4), (r1c4d4, col4d4), (r1c4d4, box2d4), (r2c1d1, cell21), (r2c1d1, row2d1), (r2c1d1, col1d1), (r2c1d1, box1d1), (r2c1d2, cell21), (r2c1d2, row2d2), (r2c1d2, col1d2), (r2c1d2, box1d2), (r2c1d3, cell21), (r2c1d3, row2d3), (r2c1d3, col1d3), (r2c1d3, box1d3), (r2c1d4, cell21), (r2c1d4, row2d4), (r2c1d4, col1d4), (r2c1d4, box1d4), (r2c2d1, cell22), (r2c2d1, row2d1), (r2c2d1, col2d1), (r2c2d1, box1d1), (r2c2d2, cell22), (r2c2d2, row2d2), (r2c2d2, col2d2), (r2c2d2, box1d2), (r2c2d3, cell22), (r2c2d3, row2d3), (r2c2d3, col2d3), (r2c2d3, box1d3), (r2c2d4, cell22), (r2c2d4, row2d4), (r2c2d4, col2d4), (r2c2d4, box1d4), (r2c3d1, cell23), (r2c3d1, row2d1), (r2c3d1, col3d1), (r2c3d1, box2d1), (r2c3d2, cell23), (r2c3d2, row2d2), (r2c3d2, col3d2), (r2c3d2, box2d2), (r2c3d3, cell23), (r2c3d3, row2d3), (r2c3d3, col3d3), (r2c3d3, box2d3), (r2c3d4, cell23), (r2c3d4, row2d4), (r2c3d4, col3d4), (r2c3d4, box2d4), (r2c4d1, cell24), (r2c4d1, row2d1), (r2c4d1, col4d1), (r2c4d1, box2d1), (r2c4d2, cell24), (r2c4d2, row2d2), (r2c4d2, col4d2), (r2c4d2, box2d2), (r2c4d3, cell24), (r2c4d3, row2d3), (r2c4d3, col4d3), (r2c4d3, box2d3), (r2c4d4, cell24), (r2c4d4, row2d4), (r2c4d4, col4d4), (r2c4d4, box2d4), (r3c1d1, cell31), (r3c1d1, row3d1), (r3c1d1, col1d1), (r3c1d1, box3d1), (r3c1d2, cell31), (r3c1d2, row3d2), (r3c1d2, col1d2), (r3c1d2, box3d2), (r3c1d3, cell31), (r3c1d3, row3d3), (r3c1d3, col1d3), (r3c1d3, box3d3), (r3c1d4, cell31), (r3c1d4, row3d4), (r3c1d4, col1d4), (r3c1d4, box3d4), (r3c2d1, cell32), (r3c2d1, row3d1), (r3c2d1, col2d1), (r3c2d1, box3d1), (r3c2d2, cell32), (r3c2d2, row3d2), (r3c2d2, col2d2), (r3c2d2, box3d2), (r3c2d3, cell32), (r3c2d3, row3d3), (r3c2d3, col2d3), (r3c2d3, box3d3), (r3c2d4, cell32), (r3c2d4, row3d4), (r3c2d4, col2d4), (r3c2d4, box3d4), (r3c3d1, cell33), (r3c3d1, row3d1), (r3c3d1, col3d1), (r3c3d1, box4d1), (r3c3d2, cell33), (r3c3d2, row3d2), (r3c3d2, col3d2), (r3c3d2, box4d2), (r3c3d3, cell33), (r3c3d3, row3d3), (r3c3d3, col3d3), (r3c3d3, box4d3), (r3c3d4, cell33), (r3c3d4, row3d4), (r3c3d4, col3d4), (r3c3d4, box4d4), (r3c4d1, cell34), (r3c4d1, row3d1), (r3c4d1, col4d1), (r3c4d1, box4d1), (r3c4d2, cell34), (r3c4d2, row3d2), (r3c4d2, col4d2), (r3c4d2, box4d2), (r3c4d3, cell34), (r3c4d3, row3d3), (r3c4d3, col4d3), (r3c4d3, box4d3), (r3c4d4, cell34), (r3c4d4, row3d4), (r3c4d4, col4d4), (r3c4d4, box4d4), (r4c1d1, cell41), (r4c1d1, row4d1), (r4c1d1, col1d1), (r4c1d1, box3d1), (r4c1d2, cell41), (r4c1d2, row4d2), (r4c1d2, col1d2), (r4c1d2, box3d2), (r4c1d3, cell41), (r4c1d3, row4d3), (r4c1d3, col1d3), (r4c1d3, box3d3), (r4c1d4, cell41), (r4c1d4, row4d4), (r4c1d4, col1d4), (r4c1d4, box3d4), (r4c2d1, cell42), (r4c2d1, row4d1), (r4c2d1, col2d1), (r4c2d1, box3d1), (r4c2d2, cell42), (r4c2d2, row4d2), (r4c2d2, col2d2), (r4c2d2, box3d2), (r4c2d3, cell42), (r4c2d3, row4d3), (r4c2d3, col2d3), (r4c2d3, box3d3), (r4c2d4, cell42), (r4c2d4, row4d4), (r4c2d4, col2d4), (r4c2d4, box3d4), (r4c3d1, cell43), (r4c3d1, row4d1), (r4c3d1, col3d1), (r4c3d1, box4d1), (r4c3d2, cell43), (r4c3d2, row4d2), (r4c3d2, col3d2), (r4c3d2, box4d2), (r4c3d3, cell43), (r4c3d3, row4d3), (r4c3d3, col3d3), (r4c3d3, box4d3), (r4c3d4, cell43), (r4c3d4, row4d4), (r4c3d4, col3d4), (r4c3d4, box4d4), (r4c4d1, cell44), (r4c4d1, row4d1), (r4c4d1, col4d1), (r4c4d1, box4d1), (r4c4d2, cell44), (r4c4d2, row4d2), (r4c4d2, col4d2), (r4c4d2, box4d2), (r4c4d3, cell44), (r4c4d3, row4d3), (r4c4d3, col4d3), (r4c4d3, box4d3), (r4c4d4, cell44), (r4c4d4, row4d4), (r4c4d4, col4d4), (r4c4d4, box4d4)
  Taken = (yes)
  Clue = (r1c1d1), (r1c4d4), (r2c2d4), (r3c3d4), (r4c1d4), (r4c4d1)
```

A fill that holds, `catalogue/sudoku.fill`:

```text
puzzle-notation 1
fill sudoku
  take = r1c1d1 yes, r1c1d2 no, r1c1d3 no, r1c1d4 no, r1c2d1 no, r1c2d2 yes, r1c2d3 no, r1c2d4 no, r1c3d1 no, r1c3d2 no, r1c3d3 yes, r1c3d4 no, r1c4d1 no, r1c4d2 no, r1c4d3 no, r1c4d4 yes, r2c1d1 no, r2c1d2 no, r2c1d3 yes, r2c1d4 no, r2c2d1 no, r2c2d2 no, r2c2d3 no, r2c2d4 yes, r2c3d1 yes, r2c3d2 no, r2c3d3 no, r2c3d4 no, r2c4d1 no, r2c4d2 yes, r2c4d3 no, r2c4d4 no, r3c1d1 no, r3c1d2 yes, r3c1d3 no, r3c1d4 no, r3c2d1 yes, r3c2d2 no, r3c2d3 no, r3c2d4 no, r3c3d1 no, r3c3d2 no, r3c3d3 no, r3c3d4 yes, r3c4d1 no, r3c4d2 no, r3c4d3 yes, r3c4d4 no, r4c1d1 no, r4c1d2 no, r4c1d3 no, r4c1d4 yes, r4c2d1 no, r4c2d2 no, r4c2d3 yes, r4c2d4 no, r4c3d1 no, r4c3d2 yes, r4c3d3 no, r4c3d4 no, r4c4d1 yes, r4c4d2 no, r4c4d3 no, r4c4d4 no
```

The lens set, `catalogue/sudoku.lenses`:

```text
puzzle-notation 1
lenses sudoku
  lens cover via sudoku-to-cover.map
```

Lens `cover` maps, `catalogue/sudoku-to-cover.map`:

```text
puzzle-notation 1
map sudoku -> exact-cover
  sort Opt => Opt
    elements same
  sort Item => Item
    elements same
  sort Bit => Bit
    elements same
  given Covers => Covers
  given Taken => Taken
  find take => take
  rule covered => covered
  rule once => once
  drops Clue, clues
  adds none
```

Lens `cover` answers, `catalogue/sudoku.results/cover.fill`:

```text
puzzle-notation 1
fill exact-cover
  take = r1c1d1 yes, r1c1d2 no, r1c1d3 no, r1c1d4 no, r1c2d1 no, r1c2d2 yes, r1c2d3 no, r1c2d4 no, r1c3d1 no, r1c3d2 no, r1c3d3 yes, r1c3d4 no, r1c4d1 no, r1c4d2 no, r1c4d3 no, r1c4d4 yes, r2c1d1 no, r2c1d2 no, r2c1d3 yes, r2c1d4 no, r2c2d1 no, r2c2d2 no, r2c2d3 no, r2c2d4 yes, r2c3d1 yes, r2c3d2 no, r2c3d3 no, r2c3d4 no, r2c4d1 no, r2c4d2 yes, r2c4d3 no, r2c4d4 no, r3c1d1 no, r3c1d2 yes, r3c1d3 no, r3c1d4 no, r3c2d1 yes, r3c2d2 no, r3c2d3 no, r3c2d4 no, r3c3d1 no, r3c3d2 no, r3c3d3 no, r3c3d4 yes, r3c4d1 no, r3c4d2 no, r3c4d3 yes, r3c4d4 no, r4c1d1 no, r4c1d2 no, r4c1d3 no, r4c1d4 yes, r4c2d1 no, r4c2d2 no, r4c2d3 yes, r4c2d4 no, r4c3d1 no, r4c3d2 yes, r4c3d3 no, r4c3d4 no, r4c4d1 yes, r4c4d2 no, r4c4d3 no, r4c4d4 no
```

Run:

```sh
puzzle gather catalogue/sudoku.lenses catalogue/sudoku.given catalogue/sudoku.results
```

It prints this report and exits 0:

```text
puzzle-notation 1
report sudoku
  lens cover
    via sudoku-to-cover.map
    checked sudoku
    direction relaxation
    keeps Opt, Item, Bit, Covers, Taken, take, covered, once
    drops Clue, clues
    adds none
    answered take
    rule covered holds
    rule once holds
    rule clues holds
    resolved
  conflicts none
  dominates none
  exit 0
```
