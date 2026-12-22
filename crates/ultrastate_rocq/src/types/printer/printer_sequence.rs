// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::{Piece, Printer, applied};
use crate::types::doc::Doc;
use crate::types::ir::{Term, Ty};

impl Printer<'_> {
    /// `sequence[at]`, an element of the type `ty`. Beyond the ends of the sequence TLA+ gives no
    /// value, and the text a fixed one of the type.
    pub(crate) fn element_at(&self, ty: &Ty, sequence: &Term, at: &Term) -> Piece {
        let Some(default) = self.schema.default_of(ty) else {
            return self.refuse(&format!("an element of the type {ty:?} of a sequence"));
        };
        let args = [&default, sequence, at].map(|arg| self.program(arg));
        applied(Doc::text("elt"), args.to_vec())
    }

    /// `sequence = <<>>` as a `bool`.
    pub(crate) fn is_empty_sequence(&self, ty: &Ty, sequence: &Term) -> Piece {
        if *ty == Ty::Empty {
            return Piece::atom("true");
        }
        applied(Doc::text("nilb"), vec![self.program(sequence)])
    }
}
