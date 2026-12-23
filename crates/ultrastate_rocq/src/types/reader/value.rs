// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::types::ir::{Set, Term, Ty};

/// What an expression of the specification denotes: a value with its type, or a set.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Value {
    Term(Term, Ty),
    Set(Set),
}

impl Value {
    /// `term` of type `ty`; as a set where the type is one.
    pub(crate) fn of(term: Term, ty: Ty) -> Self {
        if let Ty::SetOf(element) = ty {
            Self::Set(Set::State(Box::new(term), *element))
        } else if let Ty::Subset(base) = ty {
            Self::Set(Set::Data(Box::new(term), base))
        } else {
            Self::Term(term, ty)
        }
    }

    /// Whether `test` holds of a term in this value.
    pub(crate) fn any(&self, test: &impl Fn(&Term) -> bool) -> bool {
        match self {
            Self::Term(term, _) => term.any(test),
            Self::Set(set) => set.any(test),
        }
    }
}
