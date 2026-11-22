//! The parsed form of every notation file kind (`§I` grammar). Seam: the
//! types other nodes read; the parser and printer that make and print them
//! land with wave 1.

/// A position in a file, 1-based.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Pos {
    /// Line, from 1.
    pub line: u32,
    /// Column, from 1.
    pub col: u32,
}

/// Why a file was refused (V3): which file, where, and the reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    /// The file, as given.
    pub file: String,
    /// Where in it.
    pub pos: Pos,
    /// What is wrong, in words.
    pub reason: String,
}

/// A declared name: a sort, element, relation, find, rule, measure or puzzle.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Name(pub String);

/// A number literal, kept as written (`3`, `-2`, `7/4`): `exact` reads it,
/// so this node needs no arithmetic. Ordered by its text.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Number(pub String);

/// A type in a `given`, `find` or `measure` declaration.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Type {
    /// A declared sort.
    Sort(Name),
    /// Integers.
    Int,
    /// Exact rationals.
    Rational,
    /// Reals, which only measures produce (root V10).
    Real,
    /// A function type, `A -> B`.
    Func(Box<Type>, Box<Type>),
}

/// How exact a measure is (D31, D39).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Exactness {
    /// Same result hash on every run.
    Exact,
    /// Runs agree within this tolerance.
    Within(Number),
    /// Steps tried cheapest first; the last may be exact.
    Ladder(Vec<Step>),
}

/// One step of a precision ladder: an implementation and its tolerance,
/// `None` for an exact step.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Step {
    /// The implementation run at this step.
    pub name: Name,
    /// Its tolerance, or `None` when the step is exact.
    pub within: Option<Number>,
}

/// A comparison operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CmpOp {
    /// `=`
    Eq,
    /// `!=`
    Ne,
    /// `<`
    Lt,
    /// `<=`
    Le,
    /// `>`
    Gt,
    /// `>=`
    Ge,
}

/// An arithmetic operator (D57).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArithOp {
    /// `+`
    Add,
    /// `-`
    Sub,
    /// `*`
    Mul,
    /// `/`
    Div,
}

/// A term.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Expr {
    /// A bound variable or a constant element.
    Var(Name),
    /// A find, given function or measure applied to arguments.
    Apply(Name, Vec<Expr>),
    /// A number literal.
    Num(Number),
    /// Arithmetic on two terms.
    Arith(ArithOp, Box<Expr>, Box<Expr>),
}

/// A variable bound by a quantifier or a `def`, with its sort.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Binder {
    /// The variable.
    pub var: Name,
    /// Its declared sort.
    pub sort: Name,
}

/// A formula: what rules, defs and target components are made of.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Formula {
    /// `forall x: S, .. . φ`
    Forall(Vec<Binder>, Box<Formula>),
    /// `exists x: S, .. . φ`
    Exists(Vec<Binder>, Box<Formula>),
    /// `φ and ψ and ..`
    And(Vec<Formula>),
    /// `φ or ψ or ..`
    Or(Vec<Formula>),
    /// `not φ`
    Not(Box<Formula>),
    /// `φ => ψ`
    Implies(Box<Formula>, Box<Formula>),
    /// `φ <=> ψ`
    Iff(Box<Formula>, Box<Formula>),
    /// A comparison of two terms.
    Cmp(CmpOp, Expr, Expr),
    /// A given relation or a `def` applied to arguments.
    Rel(Name, Vec<Expr>),
}

/// An optional objective on a goal (D47).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Objective {
    /// `minimise m`
    Minimise(Name),
    /// `maximise m`
    Maximise(Name),
}

/// One line of a puzzle.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Decl {
    /// `sort S`
    Sort(Name),
    /// `given R(S, ..)`
    GivenRel { name: Name, args: Vec<Name> },
    /// `given f: S -> T`
    GivenFn { name: Name, from: Name, to: Type },
    /// `find f: S -> T`
    Find { name: Name, from: Name, to: Type },
    /// `rule name: φ`
    Rule { name: Name, body: Formula },
    /// `def N(x: S, ..) := φ`
    Def {
        name: Name,
        params: Vec<Binder>,
        body: Formula,
    },
    /// `measure m: A -> B <exactness> by <impl> [also <impl>, ..]`
    Measure {
        name: Name,
        input: Type,
        output: Type,
        exactness: Exactness,
        by: Name,
        /// `also <name>, ..`: more implementations, for cross checks.
        also: Vec<Name>,
    },
    /// `goal f, .. [minimise m | maximise m]`
    Goal {
        finds: Vec<Name>,
        objective: Option<Objective>,
    },
    /// `target φ, ..`
    Target(Vec<Formula>),
}

/// A `.puz` file.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Puzzle {
    /// `puzzle <name>`
    pub name: Name,
    /// `extends <name>`, for an extension (D30).
    pub extends: Option<Name>,
    /// Its lines, in file order.
    pub decls: Vec<Decl>,
}

/// One line of a `.given` file.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GivenLine {
    /// `S = a, b`
    Elements { sort: Name, elements: Vec<Name> },
    /// `R = (a, b), ..`
    Facts { rel: Name, tuples: Vec<Vec<Name>> },
    /// `f = a 3, b 1`
    Values {
        func: Name,
        pairs: Vec<(Name, Number)>,
    },
}

/// A `.given` file: the data of one puzzle (D45).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Given {
    /// `given <puzzle>`
    pub puzzle: Name,
    /// Its lines, in file order.
    pub lines: Vec<GivenLine>,
}

/// How a mapped sort's elements correspond (D46).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Elements {
    /// `elements same`, stated explicitly.
    Same,
    /// `elements a => b, ..`
    List(Vec<(Name, Name)>),
}

/// One line of a `.map` file.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MapLine {
    /// `sort A => B` and its `elements` line.
    Sort {
        from: Name,
        to: Name,
        elements: Elements,
    },
    /// `given`, `find`, `rule` or `measure` line: `<kind> a => b`.
    Item { kind: Name, from: Name, to: Name },
    /// `drops <names> | none`
    Drops(Vec<Name>),
    /// `adds <names> | none`
    Adds(Vec<Name>),
}

/// A `.map` file.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Map {
    /// The source puzzle.
    pub from: Name,
    /// The target puzzle.
    pub to: Name,
    /// Its lines, in file order.
    pub lines: Vec<MapLine>,
}

/// One `lens <name> via <file>` line.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Lens {
    /// The lens name.
    pub name: Name,
    /// Its mapping file, as written.
    pub via: String,
}

/// One `share <p>.<S> = <q>.<T>` line (D56).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Share {
    /// First puzzle and sort.
    pub left: (Name, Name),
    /// Second puzzle and sort.
    pub right: (Name, Name),
}

/// A `.lenses` file (D9).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Lenses {
    /// `lenses <puzzle>`
    pub puzzle: Name,
    /// Its lenses, in file order.
    pub lenses: Vec<Lens>,
    /// Its share lines, in file order.
    pub shares: Vec<Share>,
}

/// A value in a fill: an element or a number. Ordered, so values can key
/// a map deterministically.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Atom {
    /// An element of a sort.
    Name(Name),
    /// A number literal.
    Number(Number),
}

impl Atom {
    /// As written: the element's name or the number's text.
    pub fn text(&self) -> &str {
        match self {
            Self::Name(n) => &n.0,
            Self::Number(q) => &q.0,
        }
    }
}

/// A `.fill` file: one line per find (D53).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Fill {
    /// `fill <puzzle>`
    pub puzzle: Name,
    /// `f = a x, ..`, per find.
    pub finds: Vec<(Name, Vec<(Name, Atom)>)>,
}

/// A `.none` file: a session's claim that its puzzle has no solution,
/// with the exhausted count that certifies it (D42).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NoSolution {
    /// `none <puzzle>`
    pub puzzle: Name,
    /// `exhausted <n>`: every one of `n` candidates fails a rule.
    pub exhausted: u64,
}
