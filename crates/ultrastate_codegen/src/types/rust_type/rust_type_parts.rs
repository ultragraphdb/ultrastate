// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeMap;

use crate::{RustType, SetDomain};

impl RustType {
    /// The struct `name`, each field within the type it declares.
    #[must_use]
    pub fn record(name: &str) -> Self {
        Self::Struct(name.to_owned(), BTreeMap::new())
    }

    /// The union `name`, each field within the type it declares.
    #[must_use]
    pub fn union(name: &str) -> Self {
        Self::Union(name.to_owned(), BTreeMap::new())
    }

    /// The bitset struct `name`, for a value that holds every element its expression adds.
    #[must_use]
    pub fn subset(name: &str) -> Self {
        Self::Subset(name.to_owned(), false)
    }

    /// The type of a value the obligations or the type invariant prove to be one of its
    /// declared type: no field may exceed its type, and no bitset struct may lack an element.
    #[must_use]
    pub fn declared(&self) -> Self {
        match self {
            Self::Struct(name, _) => Self::record(name),
            Self::Union(name, _) => Self::union(name),
            Self::Subset(name, _) => Self::subset(name),
            Self::Array(len, element) => Self::Array(*len, Box::new(element.declared())),
            Self::Opt(element) => Self::Opt(Box::new(element.declared())),
            Self::Seq(name, n, element) => {
                Self::Seq(name.clone(), *n, Box::new(element.declared()))
            }
            Self::Int(_) | Self::Bool | Self::Enum(_) | Self::Bits(_) | Self::Unknown => {
                self.clone()
            }
        }
    }

    /// [`RustType::declared`] with the domain of every `Set` dropped: what two types share when
    /// they differ only in what the type invariant proves.
    #[must_use]
    pub(crate) fn without_domains(&self) -> Self {
        match self.declared() {
            Self::Bits(_) => Self::Bits(SetDomain::EMPTY),
            Self::Array(len, element) => Self::Array(len, Box::new(element.without_domains())),
            Self::Opt(element) => Self::Opt(Box::new(element.without_domains())),
            Self::Seq(name, n, element) => Self::Seq(name, n, Box::new(element.without_domains())),
            other @ (Self::Int(_)
            | Self::Bool
            | Self::Enum(_)
            | Self::Struct(..)
            | Self::Union(..)
            | Self::Subset(..)
            | Self::Unknown) => other,
        }
    }

    /// Whether a bitset struct in the value may lack an element its expression adds: one
    /// outside the struct's domain, which `with` leaves out.
    #[must_use]
    pub fn may_lack(&self) -> bool {
        match self {
            Self::Subset(_, partial) => *partial,
            Self::Struct(_, wider) | Self::Union(_, wider) => wider.values().any(Self::may_lack),
            Self::Array(_, element) | Self::Opt(element) | Self::Seq(_, _, element) => {
                element.may_lack()
            }
            Self::Int(_) | Self::Bool | Self::Enum(_) | Self::Bits(_) | Self::Unknown => false,
        }
    }
}
