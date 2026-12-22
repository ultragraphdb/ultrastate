// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::ops::Range;

use crate::types::ir::Term;

/// The `LET` definitions without parameters that the definition being read uses, each after
/// those it uses itself.
#[derive(Debug, Default)]
pub(crate) struct Lets {
    all: Vec<(String, Term)>,
    /// The definitions of arms that are read: another arm binds other variables of the same
    /// names.
    closed: Vec<Range<usize>>,
}

impl Lets {
    /// A use of the definition `name`, which gives `term`. Two uses that give the same term
    /// share one.
    pub(crate) fn share(
        &mut self,
        name: &str,
        term: Term,
        local: impl FnOnce(&str) -> String,
    ) -> Term {
        let found = self.all.iter().enumerate().find(|(at, (_, known))| {
            *known == term && !self.closed.iter().any(|range| range.contains(at))
        });
        let place = found.map_or(self.all.len(), |(at, _)| at);
        if place == self.all.len() {
            self.all.push((local(name), term));
        }
        Term::LetRef(place)
    }

    /// The start of an arm.
    pub(crate) fn open(&self) -> usize {
        self.all.len()
    }

    /// The end of the arm that began at `start`.
    pub(crate) fn close(&mut self, start: usize) {
        self.closed.push(start..self.all.len());
    }

    /// `body`, in which the variable `x` is bound, with the definitions that use `x` bound in it:
    /// those read since `start`.
    pub(crate) fn bind(&self, start: usize, x: &str, body: Term) -> Term {
        let is_x = |term: &Term| matches!(term, Term::Name(name) if name == x);
        let mut bound = body;
        for (at, (name, term)) in self.all.iter().enumerate().skip(start).rev() {
            if self.inline(term).any(&is_x) {
                bound = place_one(&bound, at, name, term);
            }
        }
        bound
    }

    /// The term that a use stands for.
    pub(crate) fn term(&self, place: usize) -> Option<&Term> {
        self.all.get(place).map(|(_, term)| term)
    }

    /// `body` with each definition bound by a `let` at the innermost place that holds all its
    /// uses, and one of a single use put where it is used.
    pub(crate) fn place(&self, body: Term) -> Term {
        let mut placed = body;
        for (at, (name, term)) in self.all.iter().enumerate().rev() {
            placed = place_one(&placed, at, name, term);
        }
        placed
    }

    /// `body` with each use replaced by what it stands for.
    pub(crate) fn inline(&self, body: &Term) -> Term {
        if let Term::LetRef(place) = body {
            return self
                .term(*place)
                .map_or_else(|| body.clone(), |term| self.inline(term));
        }
        body.map(&mut |term| self.inline(term))
    }
}

fn uses(term: &Term, at: usize) -> usize {
    if *term == Term::LetRef(at) {
        return 1;
    }
    let mut count = 0;
    term.each(&mut |inner| count += uses(inner, at));
    count
}

fn substitute(term: &Term, at: usize, value: &Term) -> Term {
    if *term == Term::LetRef(at) {
        return value.clone();
    }
    term.map(&mut |inner| substitute(inner, at, value))
}

fn place_one(term: &Term, at: usize, name: &str, value: &Term) -> Term {
    if uses(term, at) <= 1 {
        return substitute(term, at, value);
    }
    let mut holders = 0;
    term.each(&mut |inner| holders += usize::from(uses(inner, at) > 0));
    if holders == 1 {
        return term.map(&mut |inner| {
            if uses(inner, at) == 0 {
                inner.clone()
            } else {
                place_one(inner, at, name, value)
            }
        });
    }
    let body = substitute(term, at, &Term::name(name));
    Term::Let(name.to_owned(), Box::new(value.clone()), Box::new(body))
}
