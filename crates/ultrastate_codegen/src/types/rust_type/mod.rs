// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod rust_type_merge;
mod rust_type_parts;
mod rust_type_print;

use std::collections::BTreeMap;

use crate::{IntRange, SetDomain};

/// The Rust type of a value of the specification, as the printer computes it, with the values
/// the printer knows an integer or a set's elements to take.
///
/// A field, read from a value of its declared type, holds what that type declares: the
/// obligations prove it of every node and message a step returns, and the type invariant of
/// every state variable. A record built within a step may hold more until then; its type names
/// the fields that may, so that a later read knows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RustType {
    /// An integer with the values it may take: computed as `i32`, stored as `Int`.
    Int(IntRange),
    /// A boolean.
    Bool,
    /// The enum of a set of strings, by name.
    Enum(String),
    /// A set of integers, as a bitset `Set`, with the values its elements may take.
    Bits(SetDomain),
    /// A function over `0..n`, as an array of `n` elements: every function over a domain of `n`
    /// values has this type, whichever definition or set the domain comes from.
    Array(usize, Box<RustType>),
    /// A struct, by name, with the type of each field that may hold a value outside the type it
    /// declares.
    Struct(String, BTreeMap<String, RustType>),
    /// The enum of a union of tagged records, by name, with the type of each field, as
    /// `Tag.field`, that may hold a value outside the type it declares.
    Union(String, BTreeMap<String, RustType>),
    /// A sequence of at most one element.
    Opt(Box<RustType>),
    /// A sequence of `BSeq(S, n)`: the struct named, the capacity `n`, and the element type.
    Seq(String, usize, Box<RustType>),
    /// A subset of a finite set of tuples or of a union's values, as the bitset struct named,
    /// whose bit `i` holds the element numbered `i`; and whether the value may lack an element
    /// its expression adds, one outside the struct's elements.
    Subset(String, bool),
    /// A type no expression has fixed yet: the element of `<<>>`.
    Unknown,
}

impl RustType {
    /// Whether the type is an integer.
    #[must_use]
    pub fn is_int(&self) -> bool {
        matches!(self, Self::Int(_))
    }

    /// Whether every part of the type is fixed: no [`RustType::Unknown`] in it.
    #[must_use]
    pub fn is_fixed(&self) -> bool {
        match self {
            Self::Unknown => false,
            Self::Array(_, element) | Self::Opt(element) | Self::Seq(_, _, element) => {
                element.is_fixed()
            }
            Self::Int(_)
            | Self::Bool
            | Self::Enum(_)
            | Self::Bits(_)
            | Self::Struct(..)
            | Self::Union(..)
            | Self::Subset(..) => true,
        }
    }

    /// The values of an integer type.
    #[must_use]
    pub fn range(&self) -> Option<IntRange> {
        if let Self::Int(range) = self {
            Some(*range)
        } else {
            None
        }
    }

    /// The name of a sequence struct.
    #[must_use]
    pub fn seq_name(&self) -> Option<&str> {
        if let Self::Seq(name, _, _) = self {
            Some(name)
        } else {
            None
        }
    }

    /// The name of a sequence struct or a bitset struct: a type whose value an expression
    /// builds differently where the context expects it.
    #[must_use]
    pub fn built_name(&self) -> Option<&str> {
        match self {
            Self::Seq(name, _, _) | Self::Subset(name, _) => Some(name),
            Self::Int(_)
            | Self::Bool
            | Self::Enum(_)
            | Self::Bits(_)
            | Self::Array(..)
            | Self::Struct(..)
            | Self::Union(..)
            | Self::Opt(_)
            | Self::Unknown => None,
        }
    }
}
