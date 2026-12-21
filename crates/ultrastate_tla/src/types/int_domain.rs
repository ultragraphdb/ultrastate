// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::{IntSet, Sentinel};

/// A finite set of integers: its values, the sentinel among them if the domain declares one, and
/// the definition that names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IntDomain {
    name: Option<String>,
    values: IntSet,
    sentinel: Option<Sentinel>,
}

impl IntDomain {
    /// The domain of `values`, named by `name` if a definition names it.
    #[must_use]
    pub fn new(name: Option<&str>, values: impl Into<IntSet>, sentinel: Option<Sentinel>) -> Self {
        Self {
            name: name.map(str::to_owned),
            values: values.into(),
            sentinel,
        }
    }

    /// The definition that names the domain.
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// The values, the sentinel included.
    #[must_use]
    pub fn values(&self) -> &IntSet {
        &self.values
    }

    /// The sentinel, if the domain declares one.
    #[must_use]
    pub fn sentinel(&self) -> Option<&Sentinel> {
        self.sentinel.as_ref()
    }

    /// The least value; `None` for an empty domain.
    #[must_use]
    pub fn lower(&self) -> Option<i64> {
        self.values.first()
    }

    /// The greatest value; `None` for an empty domain.
    #[must_use]
    pub fn upper(&self) -> Option<i64> {
        self.values.last()
    }
}
