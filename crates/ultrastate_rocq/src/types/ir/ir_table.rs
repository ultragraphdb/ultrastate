// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::{Arith, Set, Term, Ty};

impl Set {
    /// The least and the greatest element, if this is written as a range of integers.
    pub(crate) fn bounds(&self) -> Option<(Term, Term)> {
        if let Self::Members(_, count) = self {
            let last = Term::Arith(Arith::Sub, count.clone(), Box::new(Term::Int(1)));
            return Some((Term::Int(0), last));
        }
        if let Self::Range(first, last) = self {
            return Some(((**first).clone(), (**last).clone()));
        }
        None
    }
}

impl Ty {
    /// The type of a function's values; of a subset's, as a function to truth values.
    pub(crate) fn at_key(&self) -> Ty {
        if let Self::Fun(_, to) = self {
            (**to).clone()
        } else {
            Self::Bool
        }
    }

    /// The bounds of the domain of a function or a subset on a range.
    pub(crate) fn bounds(&self) -> Option<(Term, Term)> {
        if let Self::Fun(domain, _) | Self::Subset(domain) = self {
            domain.bounds()
        } else {
            None
        }
    }
}
