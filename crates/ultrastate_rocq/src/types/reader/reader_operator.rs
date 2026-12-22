// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::{DefId, Expr};

use super::{Frame, Read, Reader, Value};
use crate::types::ir::{Arith, Set, Term, Ty};

impl Reader<'_> {
    /// An operator of a standard module, applied.
    pub(crate) fn operator(
        &mut self,
        def: DefId,
        args: &[Expr],
        expr: &Expr,
        frame: &Frame,
    ) -> Read<Value> {
        let name = self.module.definition_name(def).to_owned();
        let integer = |term| Ok(Value::Term(term, Ty::Int));
        let truth = |term| Ok(Value::Term(term, Ty::Bool));
        match (name.as_str(), args) {
            ("Nat", []) => Ok(Value::Set(Set::Nat)),
            ("Int", []) => Ok(Value::Set(Set::Int)),
            ("..", [a, b]) => {
                let (a, b) = (self.integer(a, frame)?, self.integer(b, frame)?);
                Ok(Value::Set(Set::range(a, b)))
            }
            ("-" | "-.", [a]) => {
                let a = self.integer(a, frame)?;
                integer(
                    a.integer()
                        .map_or_else(|| Term::Neg(Box::new(a)), |value| Term::Int(-value)),
                )
            }
            ("+", [a, b]) => integer(self.arith(Arith::Add, a, b, frame)?),
            ("-", [a, b]) => integer(self.arith(Arith::Sub, a, b, frame)?),
            ("*", [a, b]) => integer(self.arith(Arith::Mul, a, b, frame)?),
            ("\\div", [a, b]) => integer(self.arith(Arith::Div, a, b, frame)?),
            ("%", [a, b]) => integer(self.arith(Arith::Mod, a, b, frame)?),
            ("<", [a, b]) | (">", [b, a]) => {
                let (a, b) = (self.integer(a, frame)?, self.integer(b, frame)?);
                truth(majority(&a, &b).unwrap_or_else(|| Term::Lt(Box::new(a), Box::new(b))))
            }
            ("\\leq" | "<=" | "=<", [a, b]) | ("\\geq" | ">=", [b, a]) => {
                let (a, b) = (self.integer(a, frame)?, self.integer(b, frame)?);
                truth(Term::Le(Box::new(a), Box::new(b)))
            }
            ("Cardinality", [set]) => {
                let read = self.set(set, frame)?;
                let Some(Set::Members(_, k)) = self.base(&read) else {
                    let what = "the number of elements of a set that is no subset of 0..(k - 1)";
                    return Err(self.refuse(frame, set, what));
                };
                integer(Term::Card(k, Box::new(read)))
            }
            ("Len", [sequence]) => {
                let (term, _) = self.sequence(sequence, frame)?;
                integer(Term::Len(Box::new(term)))
            }
            ("Append", [sequence, item]) => {
                let (term, element) = self.sequence(sequence, frame)?;
                let item = self.typed(item, frame, &element)?;
                let item = Term::Sequence(vec![item]);
                Ok(Value::Term(
                    Term::Concat(Box::new(term), Box::new(item)),
                    Ty::Seq(Box::new(element)),
                ))
            }
            ("\\o" | "\\circ", [a, b]) => {
                let (a, element) = self.sequence(a, frame)?;
                let ty = Ty::Seq(Box::new(element));
                let b = self.typed(b, frame, &ty)?;
                Ok(Value::Term(Term::Concat(Box::new(a), Box::new(b)), ty))
            }
            _ => Err(self.refuse(frame, expr, &format!("the operator {name}"))),
        }
    }

    fn arith(&mut self, op: Arith, a: &Expr, b: &Expr, frame: &Frame) -> Read<Term> {
        let (a, b) = (self.integer(a, frame)?, self.integer(b, frame)?);
        Ok(Term::Arith(op, Box::new(a), Box::new(b)))
    }

    /// A sequence and the type of its elements.
    pub(crate) fn sequence(&mut self, expr: &Expr, frame: &Frame) -> Read<(Term, Ty)> {
        let (term, ty) = self.term(expr, frame, None)?;
        if let Ty::Seq(element) = ty {
            Ok((term, *element))
        } else {
            Err(self.refuse(frame, expr, "an operator on sequences of something else"))
        }
    }
}

/// `n < 2 * Cardinality(set)` as the majority of the `n` members that `set` is a subset of.
fn majority(a: &Term, b: &Term) -> Option<Term> {
    let Term::Arith(Arith::Mul, two, card) = b else {
        return None;
    };
    let Term::Card(n, set) = &**card else {
        return None;
    };
    (**two == Term::Int(2) && **n == *a).then(|| Term::Majority(n.clone(), set.clone()))
}
