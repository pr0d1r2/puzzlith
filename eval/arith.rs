//! Arithmetic and comparison on values: exact on numbers, outward-rounded
//! on reals, undecided when a real difference straddles zero.

use super::*;

/// A value as a message names it: `element `ana``, `number 3`.
pub(super) fn shown(v: &Value) -> String {
    match v {
        Value::Elem(e) => format!("element `{}`", e.0),
        Value::Num(q) => format!("number {q}"),
        Value::Real(i) => format!("real [{}, {}]", i.lo(), i.hi()),
        Value::Func(f) => format!("function `{}`", f.0),
    }
}

/// A real, or a number as the interval enclosing it.
pub(super) fn interval(v: &Value) -> Result<Interval, EvalError> {
    match v {
        Value::Real(i) => Ok(*i),
        Value::Num(q) => Interval::from_rational(q).map_err(|e| EvalError(format!("{q}: {e}"))),
        other => Err(EvalError(format!("{} is not a number", shown(other)))),
    }
}

pub(super) fn arith(op: ArithOp, l: &Value, r: &Value) -> Result<Value, EvalError> {
    if let (Value::Num(a), Value::Num(b)) = (l, r) {
        return Ok(Value::Num(match op {
            ArithOp::Add => a.add(b),
            ArithOp::Sub => a.sub(b),
            ArithOp::Mul => a.mul(b),
            ArithOp::Div => a
                .checked_div(b)
                .map_err(|_| EvalError("division by zero".to_owned()))?,
        }));
    }
    let (a, b) = (interval(l)?, interval(r)?);
    Ok(Value::Real(match op {
        ArithOp::Add => a.add(&b),
        ArithOp::Sub => a.sub(&b),
        ArithOp::Mul => a.mul(&b),
        ArithOp::Div => return Err(EvalError("division of reals is not supported".to_owned())),
    }))
}

/// Exact comparison where both sides are exact; with a real, the sign of
/// the difference's interval decides, or the result is undecided (V6).
pub(super) fn compare(op: CmpOp, l: &Value, r: &Value) -> Result<Truth, EvalError> {
    let order = match (l, r) {
        (Value::Elem(a), Value::Elem(b)) => match op {
            CmpOp::Eq => return Ok(truth(a == b)),
            CmpOp::Ne => return Ok(truth(a != b)),
            _ => return Err(EvalError("elements have no order".to_owned())),
        },
        (Value::Num(a), Value::Num(b)) => a.cmp(b),
        _ => match interval(l)?
            .sub(&interval(r)?)
            .side_of(&Rational::from_integer(0))
        {
            Side::Below => Ordering::Less,
            Side::Above => Ordering::Greater,
            Side::Straddles => return Ok(Truth::Unknown(Unknown::Undecided)),
        },
    };
    Ok(truth(match op {
        CmpOp::Eq => order == Ordering::Equal,
        CmpOp::Ne => order != Ordering::Equal,
        CmpOp::Lt => order == Ordering::Less,
        CmpOp::Le => order != Ordering::Greater,
        CmpOp::Gt => order == Ordering::Greater,
        CmpOp::Ge => order != Ordering::Less,
    }))
}
