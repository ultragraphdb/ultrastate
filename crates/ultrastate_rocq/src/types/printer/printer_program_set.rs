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
        let (name, set) = if let Term::Card(set) = term {
            ("card", set)
        } else if let Term::Majority(set) = term {
            ("majb", set)
        } else {
            return self.refuse("another term than one of a set");
        };
        match set.base() {
            Some(Set::Members(_, k)) => applied(
                Doc::text(name),
                vec![self.program(&k), self.characteristic(set)],
            ),
            _ => self.refuse("the number of elements of a set that is no subset of 0..(k - 1)"),
        }
    }

    /// The function that tells the elements of `set`.
    pub(crate) fn characteristic(&self, set: &Set) -> Piece {
        if let Set::Data(function, _) = set {
            return self.program(function);
        }
        let mut terms = Vec::new();
        set.each(&mut |term| terms.push(term.clone()));
        let x = unused("x", &terms.iter().collect::<Vec<_>>());
        let has = Term::is_in(Term::name(&x), set.clone());
        self.program(&Term::Lambda(x, Box::new(has)))
    }

    fn subset(&self, a: &Set, b: &Set) -> Piece {
        if let (Some(Set::Members(_, k)), Some(Set::Members(_, other))) = (a.base(), b.base())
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

/// `a \subseteq b` as a quantifier.
pub(crate) fn every_element(a: &Set, b: &Set) -> Term {
    let mut terms = Vec::new();
    a.each(&mut |term| terms.push(term.clone()));
    b.each(&mut |term| terms.push(term.clone()));
    let x = unused("y", &terms.iter().collect::<Vec<_>>());
    let body = Term::is_in(Term::name(&x), b.clone());
    Term::All(x, Box::new(a.clone()), Box::new(body))
}
