// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod tla_type_cardinality;

use crate::{EnumType, FunctionType, IntDomain, RecordType, SeqType, UnionType};

/// The type of a `TLA-core` value: a finite set the specification builds from its domains.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TlaType {
    /// Booleans: both for `BOOLEAN`, one for `{TRUE}`.
    Bool(Vec<bool>),
    /// A finite set of integers.
    Int(IntDomain),
    /// A finite set of strings.
    Enum(EnumType),
    /// The subsets of a finite set: `SUBSET Priest`.
    Subset(Box<TlaType>),
    /// The functions from a finite domain to a finite range.
    Function(FunctionType),
    /// The tuples of a Cartesian product: `Ballot \X Decree`.
    Tuple(Vec<TlaType>),
    /// A set of records with the same fields.
    Record(RecordType),
    /// A union of tagged record sets.
    Union(UnionType),
    /// The sequences of a capacity: `BSeq(Message, 3)`.
    Seq(SeqType),
}
