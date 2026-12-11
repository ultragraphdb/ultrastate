// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The visitor of a checker given none.

use crate::{CheckerVisitor, Model, Path};

/// The visitor type of a [`CheckerBuilder`](crate::CheckerBuilder) given
/// no visitor; it is never called.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct NoVisitor;

impl<M: Model> CheckerVisitor<M> for NoVisitor {
    fn visit(&self, _: &M, _: Path<M::State, M::Action>) {}
}
