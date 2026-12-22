// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::{Piece, Printer, applied, level, unused};
use crate::types::doc::Doc;
use crate::types::ir::{Term, Ty, UnionTy};

impl Printer<'_> {
    /// `a = b` of the type `ty` as a `bool`; functions are compared on their domain.
    pub(crate) fn equal(&self, ty: &Ty, a: &Term, b: &Term) -> Piece {
        let nothing = Term::Sequence(Vec::new());
        if matches!(ty, Ty::Seq(_) | Ty::Empty) && (*a == nothing || *b == nothing) {
            let other = if *a == nothing { b } else { a };
            return self.is_empty_sequence(ty, other);
        }
        if let Ty::Fun(domain, to) = ty {
            let x = unused("x", &[a, b], &[domain]);
            let at = |function: &Term| Term::index(function.clone(), Term::name(&x));
            let body = Term::eq((**to).clone(), at(a), at(b));
            return self.program(&Term::All(x.clone(), domain.clone(), Box::new(body)));
        }
        if let Ty::Subset(base) = ty {
            return self.equal(&Ty::Fun(base.clone(), Box::new(Ty::Bool)), a, b);
        }
        let (a, b) = (self.program(a), self.program(b));
        if *ty == Ty::Int {
            let below = level::RELATION - 1;
            return Self::infix(level::RELATION, "=?", (a, below), (b, below));
        }
        applied(self.equality(ty).at(level::APPLICATION), vec![a, b])
    }

    /// The function that decides `=` of the type `ty`.
    pub(crate) fn equality(&self, ty: &Ty) -> Piece {
        match ty {
            Ty::Int => Piece::atom("Z.eqb"),
            Ty::Bool => Piece::atom("Bool.eqb"),
            Ty::Enum(name) | Ty::Record(name) => Piece::atom(&format!("{name}_eqb")),
            Ty::Union(UnionTy::Message) => Piece::atom("Message_eqb"),
            Ty::Seq(element) => applied(Doc::text("list_eqb"), vec![self.equality(element)]),
            Ty::Table(of) => applied(Doc::text("list_eqb"), vec![self.equality(&of.at_key())]),
            Ty::Tuple(types) => {
                let mut pieces = types.iter().map(|part| self.equality(part));
                let Some(first) = pieces.next() else {
                    return self.refuse("a tuple of nothing");
                };
                pieces.fold(first, |all, piece| {
                    applied(Doc::text("pair_eqb"), vec![all, piece])
                })
            }
            Ty::Fun(..) | Ty::Subset(_) => {
                let (x, y) = (Term::name("f"), Term::name("g"));
                let body = self.equal(ty, &x, &y).at(level::OPEN);
                Piece::new(level::OPEN, vec![Doc::text("fun f g => "), body])
            }
            Ty::Str | Ty::Union(UnionTy::Event) | Ty::Out | Ty::SetOf(_) | Ty::Empty => {
                self.refuse(&format!("an equation of the type {ty:?}"))
            }
        }
    }
}
