// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::{Piece, Printer, applied, level};
use crate::types::doc::Doc;
use crate::types::ir::{Set, Term};

/// The elements of a set as a list, and the condition that those of the set satisfy.
pub(crate) struct Listed {
    pub(crate) list: Piece,
    /// Conditions on the variable given to [`Printer::listed`].
    pub(crate) conditions: Vec<Term>,
    /// Whether the list holds subsets as lists of their elements.
    pub(crate) of_subsets: bool,
}

impl Printer<'_> {
    /// `set` as a list of which `x` is an element.
    pub(crate) fn listed(&self, set: &Set, x: &str) -> Listed {
        let variable = Term::name(x);
        let plain = |list| Listed {
            list,
            conditions: Vec::new(),
            of_subsets: false,
        };
        match set {
            Set::Members(_, k) => plain(applied(Doc::text("members"), vec![self.program(k)])),
            Set::Range(a, b) => plain(applied(
                Doc::text("zr"),
                vec![self.program(a), self.program(b)],
            )),
            Set::Booleans => plain(Piece::atom("bools")),
            Set::Enum(name) => plain(self.strings(name)),
            Set::Values(values, _) => plain(self.program(&Term::Sequence(values.clone()))),
            Set::Data(function, base) => {
                self.restricted(base, x, Term::index((**function).clone(), variable))
            }
            Set::Filter(y, base, condition) => {
                self.restricted(base, x, condition.replace(y, &variable))
            }
            Set::Intersection(a, b) => self.restricted(a, x, Term::is_in(variable, (**b).clone())),
            Set::Minus(a, b) => {
                self.restricted(a, x, Term::not(Term::is_in(variable, (**b).clone())))
            }
            Set::State(term, _) if self.is_list => plain(self.program(term)),
            Set::Elements(term, _) => plain(self.program(term)),
            Set::Subsets(base) => {
                let base = self.listed(base, x);
                if !base.conditions.is_empty() {
                    return plain(self.refuse("the subsets of a set that is no range"));
                }
                Listed {
                    of_subsets: true,
                    ..plain(applied(Doc::text("subsets"), vec![base.list]))
                }
            }
            Set::Union(a, b) => {
                let (a, b) = (
                    (self.elements(a), level::APPEND - 1),
                    (self.elements(b), level::APPEND),
                );
                plain(Self::infix(level::APPEND, "++", a, b))
            }
            Set::If(condition, a, b) => {
                plain(self.if_then_else(condition, self.elements(a), self.elements(b)))
            }
            Set::Match(on, arms, other) => {
                let read = arms.iter().map(|arm| (arm, self.elements(&arm.body)));
                let other = other.as_deref().map(|other| self.elements(other));
                plain(self.match_with(on, read.collect(), other))
            }
            Set::Image(bounds, body, _) => plain(self.image(bounds, body)),
            Set::Nat
            | Set::Int
            | Set::State(..)
            | Set::Product(_)
            | Set::Record(_)
            | Set::Cases(..)
            | Set::Functions(..)
            | Set::Sequences(..)
            | Set::Defined(..) => plain(self.refuse("a set that no list holds")),
        }
    }

    /// The strings of the enumeration `name`.
    fn strings(&self, name: &str) -> Piece {
        let Some(found) = self.schema.enumeration(name) else {
            return self.refuse("an unknown set of strings");
        };
        let elements = found
            .elements
            .iter()
            .map(|(_, element)| Term::name(element));
        self.program(&Term::Sequence(elements.collect()))
    }

    /// `set` as a list of its elements alone.
    pub(crate) fn elements(&self, set: &Set) -> Piece {
        let mut terms = Vec::new();
        set.each(&mut |term| terms.push(term.clone()));
        let x = super::unused("y", &terms.iter().collect::<Vec<_>>());
        let listed = self.listed(set, &x);
        if listed.conditions.is_empty() {
            return listed.list;
        }
        let test = self.program(&Term::Lambda(x, Box::new(Term::and(listed.conditions))));
        applied(Doc::text("filter"), vec![test, listed.list])
    }

    fn restricted(&self, base: &Set, x: &str, condition: Term) -> Listed {
        let mut listed = self.listed(base, x);
        listed.conditions.push(condition);
        listed
    }

    /// `{body : x \in S, ...}` as a list.
    fn image(&self, bounds: &[(String, Set)], body: &Term) -> Piece {
        let Some(((x, set), rest)) = bounds.split_first() else {
            return self.program(&Term::Sequence(vec![body.clone()]));
        };
        let listed = self.listed(set, x);
        let inner = self.image(rest, body);
        let inner = if listed.conditions.is_empty() {
            inner
        } else {
            self.if_then_else(&Term::and(listed.conditions), inner, Piece::atom("[]"))
        };
        let function = Piece::new(
            level::OPEN,
            vec![
                Doc::text(&format!("fun {x} =>")),
                Doc::indent(vec![Doc::Break, inner.at(level::OPEN)]),
            ],
        );
        applied(Doc::text("flat_map"), vec![function, listed.list])
    }
}
