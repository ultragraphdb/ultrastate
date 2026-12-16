// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::SeqType;

use crate::{RustType, SetElement, TypeField, TypeVariant};

/// What a generated type is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TypeKind {
    /// A struct of a set of records.
    Struct(Vec<TypeField>),
    /// An enum of unit variants of a set of strings, in the specification's order.
    Enum(Vec<String>),
    /// An enum of a union of tagged records, one variant per tag.
    Union(Vec<TypeVariant>),
    /// A struct of the sequences of `BSeq(S, n)`: the elements' Rust type, and the sequences it
    /// holds, over the join of the sets `S` of every sequence type that shares the struct.
    Seq(RustType, SeqType),
    /// A bitset struct of the subsets of a finite set: its elements and their number.
    BitSet(SetElement, usize),
}
