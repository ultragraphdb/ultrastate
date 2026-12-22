// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::{Piece, Printer, applied, level};
use crate::types::doc::Doc;
use crate::types::ir::{Term, Ty};

impl Printer<'_> {
    /// `Len(s)` as `len s`, of the library's `Sequences.v`.
    pub(crate) fn length(&self, sequence: &Term) -> Piece {
        self.sequences.set(true);
        applied(Doc::text("len"), vec![self.program(sequence)])
    }

    /// `s[i]` of a sequence of `ty` as `elt d s i`, `d` the value outside the sequence.
    pub(crate) fn element(&self, ty: &Ty, sequence: &Term, at: &Term) -> Piece {
        self.sequences.set(true);
        let args = vec![self.default(ty), self.program(sequence), self.program(at)];
        applied(Doc::text("elt"), args)
    }

    /// Whether the text uses `Sequences.v`.
    pub(crate) fn uses_sequences(&self) -> bool {
        self.sequences.get()
    }

    /// A value of the type `ty`, of which TLA+ says nothing where it stands.
    fn default(&self, ty: &Ty) -> Piece {
        if let Ty::Record(name) = ty
            && let Some(record) = self.schema.record(name)
        {
            let fields = record.fields.iter().map(|field| self.default(&field.ty));
            return applied(Doc::text(&record.make), fields.collect());
        }
        if let Ty::Enum(name) = ty
            && let Some((_, first)) = self
                .schema
                .enumeration(name)
                .and_then(|item| item.elements.first())
        {
            return Piece::atom(first);
        }
        match ty {
            Ty::Int => Piece::atom("0"),
            Ty::Bool => Piece::atom("false"),
            Ty::Seq(_) => Piece::atom("[]"),
            Ty::Tuple(parts) => {
                let parts = parts.iter().map(|part| self.default(part).at(level::OPEN));
                let row = vec![
                    Doc::text("("),
                    Doc::joined(parts.collect(), ","),
                    Doc::text(")"),
                ];
                Piece::new(level::ATOM, row)
            }
            Ty::Str
            | Ty::Enum(_)
            | Ty::Record(_)
            | Ty::Union(_)
            | Ty::Out
            | Ty::Fun(..)
            | Ty::Subset(_)
            | Ty::SetOf(_)
            | Ty::Empty => {
                self.refuse("an element of a sequence of a type without a default value")
            }
        }
    }
}
