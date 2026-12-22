// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::{Piece, Printer, applied, level, unused};
use crate::types::doc::Doc;
use crate::types::ir::{Term, Ty};

impl Printer<'_> {
    /// `term`, a truth value, as a proposition.
    pub(crate) fn proposition(&self, term: &Term) -> Piece {
        match term {
            Term::Bool(value) => Piece::atom(if *value { "True" } else { "False" }),
            Term::And(items) => self.joined(items, "/\\", level::AND),
            Term::Or(items) => self.joined(items, "\\/", level::OR),
            Term::Implies(a, b) => {
                let premise = self.proposition(a).at(level::IMPLIES - 1);
                let row = vec![
                    premise,
                    Doc::text(" ->"),
                    Doc::Break,
                    self.proposition(b).at(level::OPEN),
                ];
                Piece::new(level::OPEN, row)
            }
            Term::Not(inner) => self.negation(inner),
            Term::Lt(a, b) => self.related("<", self.program(a), self.program(b)),
            Term::Le(a, b) => self.related("<=", self.program(a), self.program(b)),
            Term::Eq(ty, a, b) => self.equation(ty, a, b),
            Term::If(c, a, b) => self.if_then_else(c, self.proposition(a), self.proposition(b)),
            Term::Let(name, value, body) => self.let_in(name, value, self.proposition(body)),
            Term::Match(on, arms, other) => {
                let read = arms.iter().map(|arm| (arm, self.proposition(&arm.body)));
                let other = other.as_deref().map(|other| self.proposition(other));
                self.match_with(on, read.collect(), other)
            }
            Term::In(x, set) => self.member(x, set),
            Term::Subset(a, b) => {
                self.proposition(&super::printer_program_set::every_element(a, b))
            }
            Term::All(x, set, body) => self.for_all(x, set, body),
            Term::Exists(x, set, body) => self.some(x, set, body),
            Term::AllOf(constructor, binders, set, body) => {
                let element = of_binders(constructor, binders);
                self.quantified("forall", binders, self.member(&element, set), body)
            }
            Term::ExistsOf(constructor, binders, set, body) => {
                let element = of_binders(constructor, binders);
                self.quantified("exists", binders, self.member(&element, set), body)
            }
            Term::Name(_)
            | Term::Str(_)
            | Term::LetRef(_)
            | Term::Call(..)
            | Term::OfState(..)
            | Term::Var(_)
            | Term::Field(..)
            | Term::Index(..)
            | Term::Component(..)
            | Term::Characteristic(_)
            | Term::At(..)
            | Term::Majority(..)
            | Term::Int(_)
            | Term::Arith(..)
            | Term::Neg(_)
            | Term::Make(..)
            | Term::Tagged(..)
            | Term::OfMessage(_)
            | Term::Lambda(..)
            | Term::Update(..)
            | Term::Choose(..)
            | Term::Card(..)
            | Term::Sequence(_)
            | Term::Len(_)
            | Term::Concat(..)
            | Term::SequenceOf(..)
            | Term::Tuple(_) => self.held(term, "true"),
        }
    }

    /// A truth value that is no connective: a proposition of the state, or a `bool` compared
    /// with `value`.
    fn held(&self, term: &Term, value: &str) -> Piece {
        if let Term::OfState(name, args) = term
            && self.is_state_set(term)
        {
            return self.of_state(name, self.programs(args));
        }
        self.related("=", self.program(term), Piece::atom(value))
    }

    fn related(&self, sign: &str, a: Piece, b: Piece) -> Piece {
        let below = level::RELATION - 1;
        Self::infix(level::RELATION, sign, (a, below), (b, below))
    }

    fn joined(&self, items: &[Term], sign: &str, level: u32) -> Piece {
        let all = items
            .iter()
            .map(|item| self.proposition(item).at(level - 1))
            .collect();
        Piece::new(level, vec![Doc::joined(all, &format!(" {sign}"))])
    }

    /// `~ inner`: `a <> b` for an equation of values, `t = false` for a `bool`.
    fn negation(&self, inner: &Term) -> Piece {
        if let Term::Eq(ty, a, b) = inner
            && !self.schema.has_function(ty)
            && !self.is_proposition(inner)
        {
            return self.related("<>", self.program(a), self.program(b));
        }
        if is_plain(inner) && !self.is_state_set(inner) {
            return self.held(inner, "false");
        }
        let inner = self.proposition(inner).at(level::NOT);
        Piece::new(level::NOT, vec![Doc::text("~ "), inner])
    }

    /// `a = b`: of propositions as `<->`, of values that hold functions by what the functions
    /// give on their domains.
    pub(crate) fn equation(&self, ty: &Ty, a: &Term, b: &Term) -> Piece {
        if *ty == Ty::Bool && (self.is_proposition(a) || self.is_proposition(b)) {
            let (a, b) = (
                self.proposition(a).at(level::IFF - 1),
                self.proposition(b).at(level::IFF - 1),
            );
            return Piece::new(level::IFF, vec![a, Doc::text(" <->"), Doc::Break, b]);
        }
        if let Ty::Fun(domain, to) = ty {
            let x = unused("x", &[a, b], &[domain]);
            let at = |function: &Term| Term::index(function.clone(), Term::name(&x));
            let body = Term::eq((**to).clone(), at(a), at(b));
            return self.for_all(&x, domain, &body);
        }
        if let Ty::Subset(base) = ty {
            return self.equation(&Ty::Fun(base.clone(), Box::new(Ty::Bool)), a, b);
        }
        if let Ty::Record(name) = ty
            && self.schema.has_function(ty)
        {
            if name == "Node" {
                return applied(Doc::text("NodeEq"), vec![self.program(a), self.program(b)]);
            }
            return self.refuse(&format!(
                "an equation of the records {name}, which hold functions"
            ));
        }
        if self.schema.has_function(ty) {
            return self.refuse(&format!(
                "an equation of the type {ty:?}, which holds functions"
            ));
        }
        self.related("=", self.program(a), self.program(b))
    }
}

/// The element that `binders` name the parts of: a message, or a tuple without `constructor`.
pub(crate) fn of_binders(constructor: &str, binders: &[String]) -> Term {
    let parts = binders.iter().map(|name| Term::name(name)).collect();
    if constructor.is_empty() {
        Term::Tuple(parts)
    } else {
        Term::Tagged(constructor.to_owned(), parts)
    }
}

/// Whether a truth value has no parts that a proposition gives a form of their own.
fn is_plain(term: &Term) -> bool {
    matches!(
        term,
        Term::Name(_)
            | Term::Call(..)
            | Term::OfState(..)
            | Term::Var(_)
            | Term::Field(..)
            | Term::Index(..)
            | Term::Component(..)
            | Term::At(..)
            | Term::Majority(..)
    )
}
