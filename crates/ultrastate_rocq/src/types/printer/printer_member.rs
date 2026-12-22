// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::{Piece, Printer, applied, level, unused};
use crate::types::doc::Doc;
use crate::types::ir::{Set, Term, Ty};

impl Printer<'_> {
    /// `x \in set` as a proposition.
    pub(crate) fn member(&self, x: &Term, set: &Set) -> Piece {
        match set {
            Set::Members(Some(name), _) => applied(Doc::text(name), vec![self.program(x)]),
            Set::Members(None, k) => {
                applied(Doc::text("Member"), vec![self.program(k), self.program(x)])
            }
            Set::Range(a, b) => {
                let below = level::RELATION - 1;
                let parts = [&**a, x, &**b].map(|term| self.program(term).at(below));
                Piece::new(level::RELATION, vec![Doc::joined(parts.to_vec(), " <=")])
            }
            Set::Nat => self.proposition(&Term::Le(Box::new(Term::Int(0)), Box::new(x.clone()))),
            Set::Int | Set::Booleans | Set::Enum(_) => Piece::atom("True"),
            Set::Record(name) => applied(Doc::text(&format!("{name}OK")), vec![self.program(x)]),
            Set::Cases(union, _) => {
                applied(Doc::text(&format!("{union:?}OK")), vec![self.program(x)])
            }
            Set::Functions(domain, to) => {
                let y = unused("x", &[x], &[set]);
                let at = Term::is_in(Term::index(x.clone(), Term::name(&y)), (**to).clone());
                self.for_all(&y, domain, &at)
            }
            Set::Sequences(items, longest) => {
                let y = unused("x", &[x], &[set]);
                let short = Term::Le(Box::new(Term::Len(Box::new(x.clone()))), longest.clone());
                let all = Set::Elements(Box::new(x.clone()), items.element());
                let each = Term::All(
                    y.clone(),
                    Box::new(all),
                    Box::new(Term::is_in(Term::name(&y), (**items).clone())),
                );
                self.proposition(&Term::and(vec![short, each]))
            }
            Set::Tables(of) => self.is_table(x, of),
            Set::Product(sets) => {
                let width = sets.len();
                let parts = sets.iter().enumerate();
                let parts = parts.map(|(at, part)| {
                    Term::is_in(Term::component(at, width, x.clone()), part.clone())
                });
                self.proposition(&Term::and(parts.collect()))
            }
            Set::Subsets(base) => {
                let y = unused("x", &[x], &[set]);
                let own = Set::Data(Box::new(x.clone()), base.clone());
                let holds = Term::implies(
                    Term::is_in(Term::name(&y), own),
                    Term::is_in(Term::name(&y), (**base).clone()),
                );
                self.for_all(&y, &Set::Int, &holds)
            }
            Set::State(term, _) => self.of_set(term, x),
            Set::Defined(term, _) => self.of_set(term, x),
            Set::Elements(sequence, _) => applied(
                Doc::text("In"),
                vec![self.program(x), self.program(sequence)],
            ),
            Set::Match(on, arms, other) => {
                let read = arms.iter().map(|arm| (arm, self.member(x, &arm.body)));
                let other = other.as_deref().map(|other| self.member(x, other));
                self.match_with(on, read.collect(), other)
            }
            Set::If(c, a, b) => self.if_then_else(c, self.member(x, a), self.member(x, b)),
            Set::Values(..)
            | Set::Union(..)
            | Set::Intersection(..)
            | Set::Minus(..)
            | Set::Filter(..)
            | Set::Image(..)
            | Set::Data(..) => self.proposition(&composed(x, set)),
        }
    }

    /// `x` in the set that `term` is as a predicate.
    fn of_set(&self, term: &Term, x: &Term) -> Piece {
        let predicate = if let Term::OfState(name, args) = term {
            self.of_state(name, self.programs(args))
        } else {
            self.program(term)
        };
        applied(predicate.at(level::APPLICATION), vec![self.program(x)])
    }

    /// `x \in set` as a program.
    pub(crate) fn has(&self, x: &Term, set: &Set) -> Piece {
        match set {
            Set::Members(_, k) => {
                let last = Term::Arith(
                    crate::types::ir::Arith::Sub,
                    k.clone(),
                    Box::new(Term::Int(1)),
                );
                self.has(x, &Set::Range(Box::new(Term::Int(0)), Box::new(last)))
            }
            Set::Range(a, b) => self.program(&Term::And(vec![
                Term::Le(a.clone(), Box::new(x.clone())),
                Term::Le(Box::new(x.clone()), b.clone()),
            ])),
            Set::Nat => self.program(&Term::Le(Box::new(Term::Int(0)), Box::new(x.clone()))),
            Set::Int | Set::Booleans | Set::Enum(_) => Piece::atom("true"),
            Set::Elements(term, ty) => self.among(x, term, ty),
            Set::State(term, ty) if self.is_list => self.among(x, term, ty),
            Set::Defined(term, _) if self.is_list => self.of_set(term, x),
            Set::Match(on, arms, other) => {
                let read = arms.iter().map(|arm| (arm, self.has(x, &arm.body)));
                let other = other.as_deref().map(|other| self.has(x, other));
                self.match_with(on, read.collect(), other)
            }
            Set::If(c, a, b) => self.if_then_else(c, self.has(x, a), self.has(x, b)),
            Set::Product(sets) => {
                let width = sets.len();
                let parts = sets.iter().enumerate();
                let parts = parts.map(|(at, part)| {
                    Term::is_in(Term::component(at, width, x.clone()), part.clone())
                });
                self.program(&Term::and(parts.collect()))
            }
            Set::Values(..)
            | Set::Union(..)
            | Set::Intersection(..)
            | Set::Minus(..)
            | Set::Filter(..)
            | Set::Image(..)
            | Set::Data(..) => self.program(&composed(x, set)),
            Set::State(..) | Set::Defined(..) => self.refuse("a set of the state in a program"),
            Set::Record(_)
            | Set::Cases(..)
            | Set::Functions(..)
            | Set::Sequences(..)
            | Set::Tables(_)
            | Set::Subsets(_) => self.refuse("a test of a value's type"),
        }
    }

    /// Whether the list `list` holds `x`.
    fn among(&self, x: &Term, list: &Term, ty: &Ty) -> Piece {
        let equal = applied(self.equality(ty).at(level::ARGUMENT), vec![self.program(x)]);
        applied(Doc::text("existsb"), vec![equal, self.program(list)])
    }
}

/// `x \in set` by the sets that `set` is composed of.
fn composed(x: &Term, set: &Set) -> Term {
    if let Set::Union(a, b) = set {
        return Term::or(vec![
            Term::is_in(x.clone(), (**a).clone()),
            Term::is_in(x.clone(), (**b).clone()),
        ]);
    }
    if let Set::Intersection(a, b) = set {
        return Term::and(vec![
            Term::is_in(x.clone(), (**a).clone()),
            Term::is_in(x.clone(), (**b).clone()),
        ]);
    }
    if let Set::Minus(a, b) = set {
        let without = Term::not(Term::is_in(x.clone(), (**b).clone()));
        return Term::and(vec![Term::is_in(x.clone(), (**a).clone()), without]);
    }
    if let Set::Filter(y, base, condition) = set {
        return Term::and(vec![
            Term::is_in(x.clone(), (**base).clone()),
            condition.replace(y, x),
        ]);
    }
    if let Set::Image(bounds, body, ty) = set {
        let mut term = Term::eq(ty.clone(), x.clone(), (**body).clone());
        for (y, domain) in bounds.iter().rev() {
            term = Term::Exists(y.clone(), Box::new(domain.clone()), Box::new(term));
        }
        return term;
    }
    Term::is_in(x.clone(), set.clone())
}
