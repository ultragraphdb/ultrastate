// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::{Piece, Printer, applied, level};
use crate::types::doc::Doc;
use crate::types::ir::{Set, Term};

impl Printer<'_> {
    /// `\A x \in set : body`.
    pub(crate) fn for_all(&self, x: &str, set: &Set, body: &Term) -> Piece {
        self.quantified("forall", &[x.to_owned()], self.chosen(x, set), body)
    }

    /// `\E x \in set : body`.
    pub(crate) fn some(&self, x: &str, set: &Set, body: &Term) -> Piece {
        self.quantified("exists", &[x.to_owned()], self.chosen(x, set), body)
    }

    /// The domain of a bound variable. Each subset of a range is one function, that of a list
    /// of its elements.
    pub(crate) fn chosen(&self, x: &str, set: &Set) -> Piece {
        let Set::Subsets(base) = set else {
            return self.member(&Term::name(x), set);
        };
        let listed = self.listed(base, x);
        if !listed.conditions.is_empty() {
            return self.refuse("the subsets of a set that is no range");
        }
        applied(Doc::text("SubsetOf"), vec![listed.list, Piece::atom(x)])
    }

    /// `body` for all or for some values of `binders` that `domain` holds of.
    pub(crate) fn quantified(
        &self,
        word: &str,
        binders: &[String],
        domain: Piece,
        body: &Term,
    ) -> Piece {
        let is_free = domain.is_true();
        let (sign, body) = if word == "forall" {
            (" ->", self.proposition(body).at(level::OPEN))
        } else {
            (" /\\", self.proposition(body).at(level::AND))
        };
        let below = if word == "forall" {
            level::IMPLIES
        } else {
            level::AND
        } - 1;
        let mut inner = Vec::new();
        if !is_free {
            inner.extend([domain.at(below), Doc::text(sign), Doc::Break]);
        }
        inner.push(body);
        if binders.is_empty() {
            return Piece::new(
                if word == "forall" {
                    level::OPEN
                } else {
                    level::AND
                },
                inner,
            );
        }
        let head = Doc::text(&format!("{word} {},", binders.join(" ")));
        Piece::new(
            level::OPEN,
            vec![head, Doc::indent(vec![Doc::Break, Doc::Row(inner)])],
        )
    }
}
