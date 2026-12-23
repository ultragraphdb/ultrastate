// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::{Piece, Printer, applied, level, unused};
use crate::types::doc::Doc;
use crate::types::ir::{Set, Term};

impl Printer<'_> {
    /// A term about sets as a program.
    pub(crate) fn program_of_set(&self, term: &Term) -> Piece {
        if let Term::Characteristic(set) = term {
            return self.characteristic(set);
        }
        if let Term::In(x, set) = term {
            return self.has(x, set);
        }
        if let Term::Subset(a, b) = term {
            return self.subset(a, b);
        }
        if let Term::All(x, set, body) = term {
            return self.over_list("forallb", x, set, body);
        }
        if let Term::Exists(x, set, body) = term {
            return self.over_list("existsb", x, set, body);
        }
        if let Term::AllOf(constructor, binders, set, body) = term {
            return self.over_constructor("forallb", constructor, binders, set, body);
        }
        if let Term::ExistsOf(constructor, binders, set, body) = term {
            return self.over_constructor("existsb", constructor, binders, set, body);
        }
        if let Term::Choose(x, set, body) = term {
            let listed = self.listed(set, x);
            let mut conditions = listed.conditions;
            conditions.push((**body).clone());
            let function = self.program(&Term::Lambda(x.clone(), Box::new(Term::and(conditions))));
            return applied(Doc::text("choose"), vec![listed.list, function]);
        }
        let (name, k, set) = if let Term::Card(k, set) = term {
            ("card", k, set)
        } else if let Term::Majority(k, set) = term {
            ("majb", k, set)
        } else {
            return self.refuse("another term than one of a set");
        };
        applied(
            Doc::text(name),
            vec![self.program(k), self.characteristic(set)],
        )
    }

    /// The function that tells the elements of `set`.
    pub(crate) fn characteristic(&self, set: &Set) -> Piece {
        if let Set::Data(function, _) = set {
            return self.program(function);
        }
        let x = unused("x", &[], &[set]);
        let has = Term::is_in(Term::name(&x), set.clone());
        self.program(&Term::Lambda(x, Box::new(has)))
    }

    fn subset(&self, a: &Set, b: &Set) -> Piece {
        if let (Some(Set::Members(_, k)), Some(Set::Members(_, other))) =
            (a.base(&no_value), b.base(&no_value))
            && k == other
            && !matches!((a, b), (Set::Members(..), _) | (_, Set::Members(..)))
        {
            let args = vec![
                self.program(&k),
                self.characteristic(a),
                self.characteristic(b),
            ];
            return applied(Doc::text("subsetb"), args);
        }
        self.program(&every_element(a, b))
    }

    /// `forallb` or `existsb` of `body` over the elements of `set`.
    fn over_list(&self, name: &str, x: &str, set: &Set, body: &Term) -> Piece {
        let listed = self.listed(set, x);
        let mut term = body.clone();
        for condition in listed.conditions.into_iter().rev() {
            term = if name == "forallb" {
                Term::implies(condition, term)
            } else {
                Term::and(vec![condition, term])
            };
        }
        if listed.of_subsets {
            term = term.replace(x, &Term::Call("mem".to_owned(), vec![Term::name(x)]));
        }
        let function = self.program(&Term::Lambda(x.to_owned(), Box::new(term)));
        applied(Doc::text(name), vec![function, listed.list])
    }

    /// As [`Printer::over_list`], over the elements of one constructor, or over tuples where
    /// `constructor` is empty.
    fn over_constructor(
        &self,
        name: &str,
        constructor: &str,
        binders: &[String],
        set: &Set,
        body: &Term,
    ) -> Piece {
        let listed = self.listed(set, "m");
        let names: Vec<String> = binders.iter().map(|x| Self::binder(x, body)).collect();
        let body = self.program(body).at(level::OPEN);
        let function = if constructor.is_empty() {
            let head = Doc::text(&format!("fun '({}) =>", names.join(", ")));
            Piece::new(level::OPEN, vec![head, Doc::indent(vec![Doc::Break, body])])
        } else {
            let mut row = vec![
                Doc::text(&format!(
                    "fun m => match m with {constructor} {} => ",
                    names.join(" ")
                )),
                body,
            ];
            if self.is_one_of_many(constructor) {
                let other = if name == "forallb" { "true" } else { "false" };
                row.push(Doc::text(&format!(" | _ => {other}")));
            }
            row.push(Doc::text(" end"));
            Piece::new(level::OPEN, row)
        };
        applied(Doc::text(name), vec![function, listed.list])
    }

    /// Whether another constructor belongs to the type of `constructor`.
    fn is_one_of_many(&self, constructor: &str) -> bool {
        let union = self.schema.constructor(constructor).map(|item| item.union);
        union.is_some_and(|union| self.schema.of(union).count() > 1)
    }
}

/// Whether `value` is known to be in `set`: the printer knows no domains of values, so a set
/// that holds values is the subset of no range by its form.
fn no_value(_value: &Term, _set: &Set) -> bool {
    false
}

/// `a \subseteq b` as a quantifier.
pub(crate) fn every_element(a: &Set, b: &Set) -> Term {
    let x = unused("y", &[], &[a, b]);
    let body = Term::is_in(Term::name(&x), b.clone());
    for_each(&x, a, body)
}

/// `body` for each `x` in `set`; a union is two quantifiers, values are conjuncts, a part
/// taken from a set a condition, and a set held as a function a quantifier over its base.
fn for_each(x: &str, set: &Set, body: Term) -> Term {
    match set {
        Set::Values(values, _) => {
            Term::and(values.iter().map(|value| body.replace(x, value)).collect())
        }
        Set::Union(a, b) => Term::and(vec![for_each(x, a, body.clone()), for_each(x, b, body)]),
        Set::Data(function, base) => {
            // One premise for the conditions, as the executable form tests them together.
            let held = Term::index((**function).clone(), Term::name(x));
            let body = if let Term::Implies(condition, rest) = body {
                Term::implies(Term::and(vec![held, *condition]), *rest)
            } else {
                Term::implies(held, body)
            };
            Term::All(x.to_owned(), base.clone(), Box::new(body))
        }
        Set::Intersection(a, b) => {
            let held = Term::is_in(Term::name(x), (**b).clone());
            for_each(x, a, Term::implies(held, body))
        }
        Set::Minus(a, b) => {
            let held = Term::not(Term::is_in(Term::name(x), (**b).clone()));
            for_each(x, a, Term::implies(held, body))
        }
        Set::Filter(y, base, condition) => {
            let held = condition.replace(y, &Term::name(x));
            for_each(x, base, Term::implies(held, body))
        }
        Set::Members(..)
        | Set::Range(..)
        | Set::Nat
        | Set::Int
        | Set::Booleans
        | Set::Enum(_)
        | Set::Image(..)
        | Set::State(..)
        | Set::Subsets(_)
        | Set::Product(_)
        | Set::Record(_)
        | Set::Cases(..)
        | Set::Functions(..)
        | Set::Sequences(..)
        | Set::Elements(..)
        | Set::If(..)
        | Set::Match(..)
        | Set::Defined(..) => Term::All(x.to_owned(), Box::new(set.clone()), Box::new(body)),
    }
}
