// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeMap;

use crate::{GenError, RustType};

impl RustType {
    /// The type of a value that is either of `self` or of `other`, as the branches of an `IF`
    /// or the fields of two record literals: an unknown part takes the other's, two integer
    /// ranges and the domains of two sets join, the elements of two arrays of one length, or of
    /// two sequences of one struct, merge, and a record may hold in each field what either may.
    ///
    /// # Errors
    /// [`GenError::Unsupported`] when the two types differ otherwise.
    pub fn merge(&self, other: &Self) -> Result<Self, GenError> {
        match (self, other) {
            (Self::Unknown, known) | (known, Self::Unknown) => Ok(known.clone()),
            (Self::Opt(a), Self::Opt(b)) => Ok(Self::Opt(Box::new(a.merge(b)?))),
            (Self::Array(n, a), Self::Array(m, b)) if n == m => {
                Ok(Self::Array(*n, Box::new(a.merge(b)?)))
            }
            (Self::Seq(name, n, a), Self::Seq(other, m, b)) if name == other && n == m => {
                Ok(Self::Seq(name.clone(), *n, Box::new(a.merge(b)?)))
            }
            (Self::Bits(a), Self::Bits(b)) => Ok(Self::Bits(a.join(b))),
            (Self::Struct(name, a), Self::Struct(other, b)) if name == other => {
                Ok(Self::Struct(name.clone(), merge_fields(a, b)?))
            }
            (Self::Union(name, a), Self::Union(other, b)) if name == other => {
                Ok(Self::Union(name.clone(), merge_fields(a, b)?))
            }
            (Self::Subset(name, a), Self::Subset(other, b)) if name == other => {
                Ok(Self::Subset(name.clone(), *a || *b))
            }
            (Self::Int(a), Self::Int(b)) => Ok(Self::Int(a.hull(b))),
            (a, b) if a == b => Ok(a.clone()),
            (a, b) => Err(GenError::unsupported(
                format!("a value of the types {a:?} and {b:?}"),
                None,
            )),
        }
    }
}

/// The fields that may exceed their declared type in `a` or in `b`, two values of one record
/// type. A type given here holds the declared one, so a field of one side alone keeps it.
fn merge_fields(
    a: &BTreeMap<String, RustType>,
    b: &BTreeMap<String, RustType>,
) -> Result<BTreeMap<String, RustType>, GenError> {
    let mut all = a.clone();
    for (field, ty) in b {
        let joined = match all.get(field) {
            Some(known) => known.merge(ty)?,
            None => ty.clone(),
        };
        let _previous = all.insert(field.clone(), joined);
    }
    Ok(all)
}
