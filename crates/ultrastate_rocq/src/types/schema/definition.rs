// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::Location;

use crate::types::ir::{Set, Term, Ty};

/// What a definition gives: a value, or a set of the cluster as a predicate on its elements.
#[derive(Clone, Debug)]
pub(crate) enum Body {
    Term(Term),
    Set(String, Set),
}

/// A definition of the specification, for the types it is used at.
#[derive(Clone, Debug)]
pub(crate) struct Definition {
    pub(crate) name: String,
    pub(crate) module: String,
    /// Where it stands, for a refusal of its text.
    pub(crate) place: Location,
    pub(crate) parameters: Vec<(String, Ty)>,
    pub(crate) result: Ty,
    pub(crate) body: Body,
    /// Whether it speaks of the cluster's state.
    pub(crate) of_state: bool,
}
