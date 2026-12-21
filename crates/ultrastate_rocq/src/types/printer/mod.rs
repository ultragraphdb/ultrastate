// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Prints terms and sets as Rocq: a term as a program, or, of the state's sets, as a proposition
//! or as a function to truth values over lists.

mod printer_equal;
mod printer_list;
mod printer_member;
mod printer_program;
mod printer_program_set;
mod printer_proposition;
mod printer_quantifier;
mod printer_type;

pub(crate) use printer_program::Mentions;

use std::cell::RefCell;

use crate::RocqError;
use crate::types::doc::Doc;
use crate::types::ir::{Term, Ty};
use crate::types::schema::Schema;

/// The levels of Rocq's notations that the printer uses, tightest first.
pub(crate) mod level {
    pub(crate) const ATOM: u32 = 0;
    pub(crate) const ARGUMENT: u32 = 9;
    pub(crate) const APPLICATION: u32 = 10;
    pub(crate) const UNARY: u32 = 35;
    pub(crate) const TIMES: u32 = 40;
    pub(crate) const PLUS: u32 = 50;
    pub(crate) const APPEND: u32 = 60;
    pub(crate) const RELATION: u32 = 70;
    pub(crate) const NOT: u32 = 75;
    pub(crate) const AND: u32 = 80;
    pub(crate) const OR: u32 = 85;
    pub(crate) const IFF: u32 = 95;
    pub(crate) const IMPLIES: u32 = 99;
    pub(crate) const OPEN: u32 = 200;
}

/// A printed term with the level of its outermost notation.
#[derive(Clone, Debug)]
pub(crate) struct Piece {
    pub(crate) doc: Doc,
    pub(crate) level: u32,
}

impl Piece {
    pub(crate) fn new(level: u32, items: Vec<Doc>) -> Self {
        Self {
            doc: Doc::group(items),
            level,
        }
    }

    pub(crate) fn atom(text: &str) -> Self {
        Self {
            doc: Doc::text(text),
            level: level::ATOM,
        }
    }

    /// Whether this is `True`.
    pub(crate) fn is_true(&self) -> bool {
        matches!(&self.doc, Doc::Text(text) if text == "True")
    }

    /// The text where a term of level `most` at most may stand.
    pub(crate) fn at(self, most: u32) -> Doc {
        if self.level > most {
            self.doc.parens()
        } else {
            self.doc
        }
    }
}

/// `head` applied to `args`.
pub(crate) fn applied(head: Doc, args: Vec<Piece>) -> Piece {
    if args.is_empty() {
        return Piece {
            doc: head,
            level: level::ATOM,
        };
    }
    let row = args
        .into_iter()
        .map(|arg| Doc::Fill(Box::new(arg.at(level::ARGUMENT))))
        .collect();
    Piece::new(level::APPLICATION, vec![head, Doc::indent(row)])
}

/// The printer of one file.
pub(crate) struct Printer<'s> {
    pub(crate) schema: &'s Schema,
    /// The state variables that hold sets.
    sets: Vec<String>,
    /// The variable of the state.
    state: String,
    /// Whether the state's sets are lists, and its names those of the executable form.
    is_list: bool,
    /// What has no text, for [`Printer::finish`].
    refused: RefCell<Vec<String>>,
}

impl<'s> Printer<'s> {
    /// The printer of the specification's form over the state `st`, whose variables have the
    /// types `variables` gives.
    pub(crate) fn new(schema: &'s Schema, variables: &[(String, Ty)]) -> Self {
        let sets = variables
            .iter()
            .filter(|(_, ty)| holds_set(ty))
            .map(|(name, _)| name.clone());
        Self {
            schema,
            sets: sets.collect(),
            state: "st".to_owned(),
            is_list: false,
            refused: RefCell::default(),
        }
    }

    /// The printer of the executable form over the state `sx`.
    pub(crate) fn of_lists(schema: &'s Schema, variables: &[(String, Ty)]) -> Self {
        Self {
            state: "sx".to_owned(),
            is_list: true,
            ..Self::new(schema, variables)
        }
    }

    /// The error of what could not be printed, if there was any.
    pub(crate) fn finish(self) -> Result<(), RocqError> {
        match self.refused.into_inner().first() {
            Some(what) => Err(RocqError::new(what, None)),
            None => Ok(()),
        }
    }

    /// Notes that `what` has no text.
    pub(crate) fn refuse(&self, what: &str) -> Piece {
        self.refused.borrow_mut().push(what.to_owned());
        Piece::atom("REFUSED")
    }

    /// A state variable or a definition over the state, applied to the state.
    pub(crate) fn of_state(&self, name: &str, args: Vec<Piece>) -> Piece {
        let name = if self.is_list {
            format!("{name}X")
        } else {
            name.to_owned()
        };
        let mut all = vec![Piece::atom(&self.state)];
        all.extend(args);
        applied(Doc::text(&name), all)
    }

    /// Whether `term` speaks of a set the state holds, which only a proposition can outside the
    /// executable form.
    pub(crate) fn is_proposition(&self, term: &Term) -> bool {
        !self.is_list && term.any(&|inner| self.is_state_set(inner))
    }

    pub(crate) fn is_state_set(&self, term: &Term) -> bool {
        if let Term::Var(name) = term {
            return self.sets.contains(name);
        }
        if let Term::OfState(name, _) = term {
            let found = self
                .schema
                .definitions
                .iter()
                .find(|definition| definition.name == *name);
            return found
                .is_some_and(|definition| matches!(definition.result, Ty::Bool | Ty::SetOf(_)));
        }
        false
    }

    /// `name`, or `_` where `body` does not use it.
    pub(crate) fn binder(name: &str, body: &Term) -> String {
        let is_used = body.any(&|term| matches!(term, Term::Name(found) if found == name));
        if is_used {
            name.to_owned()
        } else {
            "_".to_owned()
        }
    }
}

/// Whether a state variable of the type `ty` holds sets.
pub(crate) fn holds_set(ty: &Ty) -> bool {
    if let Ty::Fun(_, to) = ty {
        return holds_set(to);
    }
    matches!(ty, Ty::SetOf(_))
}

/// A variable that no term of `terms` names.
pub(crate) fn unused(wanted: &str, terms: &[&Term]) -> String {
    let is_used = |name: &str| {
        let test = |term: &Term| matches!(term, Term::Name(found) if found == name);
        terms
            .iter()
            .any(|term| term.any(&test) || binds(term, name))
    };
    let numbered = (0..).map(|n: usize| format!("{wanted}{n}"));
    let mut candidates = std::iter::once(wanted.to_owned()).chain(numbered);
    candidates.find(|name| !is_used(name)).unwrap_or_default()
}

/// Whether a quantifier or a function in `term` binds `name`.
fn binds(term: &Term, name: &str) -> bool {
    term.any(&|inner| {
        if let Term::Lambda(x, _)
        | Term::Let(x, _, _)
        | Term::All(x, _, _)
        | Term::Exists(x, _, _)
        | Term::Choose(x, _, _)
        | Term::SequenceOf(x, _, _) = inner
        {
            return x == name;
        }
        if let Term::AllOf(_, xs, _, _) | Term::ExistsOf(_, xs, _, _) = inner {
            return xs.iter().any(|x| x == name);
        }
        let Term::Match(_, arms, _) = inner else {
            return false;
        };
        arms.iter().any(|arm| arm.binders.iter().any(|x| x == name))
    })
}
