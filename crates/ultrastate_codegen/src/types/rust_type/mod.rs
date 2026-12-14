// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod rust_type_merge;
mod rust_type_print;

use crate::IntRange;

/// The Rust type of a value of the specification, as the printer computes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RustType {
    /// An integer with the values it may take: computed as `i32`, stored as `Int`.
    Int(IntRange),
    /// A boolean.
    Bool,
    /// The enum of a set of strings, by name.
    Enum(String),
    /// A subset of the domain constant named, as a bitset `Set`; the name is empty for a set
    /// literal whose domain the context has not fixed. Of several domains with equal values,
    /// the type names the first registered, so their subsets share one type.
    Bits(String),
    /// A function over `0..n`, as an array of `n` elements: every function over a domain of `n`
    /// values has this type, whichever definition or set the domain comes from.
    Array(usize, Box<RustType>),
    /// A struct, by name.
    Struct(String),
    /// The enum of a union of tagged records, by name.
    Union(String),
    /// A sequence of at most one element.
    Opt(Box<RustType>),
    /// A sequence of `BSeq(S, n)`: the struct named, the capacity `n`, and the element type.
    Seq(String, usize, Box<RustType>),
    /// A subset of a finite set of tuples or of a union's values, as the bitset struct named,
    /// whose bit `i` holds the element numbered `i`.
    Subset(String),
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
            | Self::Struct(_)
            | Self::Union(_)
            | Self::Subset(_) => true,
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
            Self::Seq(name, _, _) | Self::Subset(name) => Some(name),
            Self::Int(_)
            | Self::Bool
            | Self::Enum(_)
            | Self::Bits(_)
            | Self::Array(..)
            | Self::Struct(_)
            | Self::Union(_)
            | Self::Opt(_)
            | Self::Unknown => None,
        }
    }
}
