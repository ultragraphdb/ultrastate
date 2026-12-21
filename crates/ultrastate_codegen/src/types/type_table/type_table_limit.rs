// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What the index of a union refuses: more values than a set of them holds, and a field it
//! numbers no values of.

use ultrastate_tla::{Location, TlaType};

use crate::{GenError, TypeDef, TypeTable};

/// The most values a union `net` or another bitset struct numbers: at 2^20, a bitset takes
/// 128 KiB.
const MOST_INDEXED: usize = 1 << 20;

impl TypeTable {
    /// Why no index numbers the values of the union `of`: a size changes them, it has more than 2^20, or a field
    /// holds a tagged union or a set of other than integers. `None` when an index does.
    ///
    /// # Errors
    /// [`GenError::Internal`] when no union is named `of`.
    pub(crate) fn unindexed_reason(&self, of: &str) -> Result<Option<String>, GenError> {
        match self.indexed_count(of) {
            Ok(_) => Ok(None),
            Err(GenError::Unsupported { construct, .. }) => Ok(Some(construct)),
            Err(error) => Err(error),
        }
    }

    /// The number of values of the union `of`, whose index numbers them.
    ///
    /// # Errors
    /// - [`GenError::Unsupported`] at the union's definition when it reads a resized constant, or
    ///   has more than 2^20 values, naming their number, or at a field that holds a tagged union or a set of other than
    ///   integers;
    /// - [`GenError::Internal`] when no union is named `of`.
    pub(super) fn indexed_count(&self, of: &str) -> Result<usize, GenError> {
        let union = self
            .unions
            .get(of)
            .ok_or_else(|| GenError::Internal(format!("no union {of}")))?;
        if let Some(read) = self.resized_unions.get(of) {
            return Err(GenError::unsupported(
                format!("{of}, whose values an index would number at one size: {read}"),
                self.definition_of(of),
            ));
        }
        let values = TlaType::Union(union.clone()).cardinality();
        let count = values
            .and_then(|n| usize::try_from(n).ok())
            .filter(|n| *n <= MOST_INDEXED)
            .ok_or_else(|| self.past_limit(of, values))?;
        for variant in union.variants() {
            for field in variant.fields() {
                if let Some(what) = unindexed(field.ty()) {
                    return Err(GenError::unsupported(
                        format!(
                            "the field {} of the variant {:?} of {of}, which holds {what}: an \
                             index numbers neither a tagged union nor a set of other than \
                             integers inside a field",
                            field.name(),
                            variant.tag()
                        ),
                        Some(field.location().clone()),
                    ));
                }
            }
        }
        Ok(count)
    }

    /// The refusal, at its definition, of the union `of` of `values` values; `None` when they
    /// exceed `u128`.
    fn past_limit(&self, of: &str, values: Option<u128>) -> GenError {
        let number = values.map_or_else(|| "more than 2^127".to_owned(), |n| n.to_string());
        GenError::unsupported(
            format!(
                "{of}, a type of {number} values: an index numbers at most 2^20 ({MOST_INDEXED}), \
                 as a set of them takes a bit per value"
            ),
            self.definition_of(of),
        )
    }

    /// Where the specification defines the type `of`.
    fn definition_of(&self, of: &str) -> Option<Location> {
        let mut defs = self.defs.iter();
        defs.find(|def| def.name() == of)
            .map(TypeDef::location)
            .cloned()
    }
}

/// What `tla` holds that a dense index does not number; `None` if it numbers every value.
fn unindexed(tla: &TlaType) -> Option<&'static str> {
    match tla {
        TlaType::Int(_) | TlaType::Bool(_) | TlaType::Enum(_) => None,
        TlaType::Subset(element) => {
            (!matches!(**element, TlaType::Int(_))).then_some("a set of other than integers")
        }
        TlaType::Union(_) => Some("a tagged union"),
        TlaType::Tuple(_) => Some("a tuple"),
        TlaType::Function(function) => unindexed(function.range()),
        TlaType::Seq(seq) => unindexed(seq.element()),
        TlaType::Record(record) => record.fields().iter().find_map(|f| unindexed(f.ty())),
    }
}
