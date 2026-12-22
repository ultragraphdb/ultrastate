// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::{Piece, Printer, applied, level, unused};
use crate::types::doc::Doc;
use crate::types::ir::{Set, Term};

impl Printer<'_> {
    /// `x` is the table of an element of `of`, a set of functions or of subsets on a range: it
    /// has a value for each element of the range, and each is in the set of the values.
    pub(crate) fn is_table(&self, x: &Term, of: &Set) -> Piece {
        let (domain, to) = match of {
            Set::Functions(domain, to) => (domain, (**to).clone()),
            Set::Subsets(base) => (base, Set::Booleans),
            _ => return self.refuse("a table of another set than one of functions or of subsets"),
        };
        let Some((first, last)) = domain.bounds() else {
            return self.refuse("a table on a set that is no range");
        };
        let args = [&first, &last, x].map(|arg| self.program(arg));
        let is_whole = applied(Doc::text("is_table"), args.to_vec());
        let y = unused("x", &[x], &[of]);
        if self.member(&Term::name(&y), &to).is_true() {
            return is_whole;
        }
        let values = Set::Elements(Box::new(x.clone()), to.element());
        let each = Term::is_in(Term::name(&y), to);
        let each = self.for_all(&y, &values, &each);
        let parts = [is_whole, each].map(|part| part.at(level::AND - 1));
        Piece::new(level::AND, vec![Doc::joined(parts.to_vec(), " /\\")])
    }
}
