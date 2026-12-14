// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::{Location, TlaModel, TlaType};

use super::type_table_index::MOST_INDEXED;
use crate::utils::names::pascal;
use crate::{GenError, IntRange, RustType, SetElement, TypeDef, TypeKind, TypeTable};

/// The most elements a bitset struct of tuples holds: its words take at most 8 KiB. One of a
/// union's values holds up to [`MOST_INDEXED`], as its index numbers them.
const MAX_ELEMENTS: usize = 1 << 16;

impl TypeTable {
    /// The bitset struct of the subsets of `element`, written at `at`: a product of integer
    /// ranges without gaps, or a union of tagged records. Subsets of equal elements share one
    /// struct, named after the union (`MessageSet`) or the ranges' definitions
    /// (`BallotDecreeSet`; `TupleSet` when a range has no name).
    ///
    /// # Errors
    /// [`GenError::Unsupported`] for other elements, a range with gaps, or more than
    /// [`MAX_ELEMENTS`] tuples or [`MOST_INDEXED`] values of a union.
    pub(super) fn subset_type(
        &mut self,
        model: &TlaModel,
        element: &TlaType,
        at: &Location,
    ) -> Result<RustType, GenError> {
        let refuse = |what: String| GenError::unsupported(what, Some(at.clone()));
        let (set, stem) = match element {
            TlaType::Union(union) => {
                let RustType::Union(name) = self.union_type(model, union)? else {
                    return Err(GenError::Internal("a union without its enum".to_owned()));
                };
                (SetElement::Union(name.clone()), name)
            }
            TlaType::Tuple(items) => tuple_element(items).map_err(refuse)?,
            TlaType::Bool(_)
            | TlaType::Int(_)
            | TlaType::Enum(_)
            | TlaType::Subset(_)
            | TlaType::Function(_)
            | TlaType::Record(_)
            | TlaType::Seq(_) => {
                return Err(refuse(
                    "SUBSET of other than integers, tuples of integer ranges or a union of \
                     tagged records"
                        .to_owned(),
                ));
            }
        };
        let most = match set {
            SetElement::Union(_) => usize::try_from(MOST_INDEXED).unwrap_or(MAX_ELEMENTS),
            SetElement::Tuple(_) => MAX_ELEMENTS,
        };
        let count = element
            .cardinality()
            .and_then(|n| usize::try_from(n).ok())
            .filter(|n| *n <= most)
            .ok_or_else(|| refuse(format!("SUBSET of more than {most} values")))?;
        if let Some(def) = self
            .defs
            .iter()
            .find(|def| matches!(def.kind(), TypeKind::BitSet(e, _) if *e == set))
        {
            return Ok(RustType::Subset(def.name().to_owned()));
        }
        let base = format!("{stem}Set");
        // At most `defs.len()` names are taken, so one of the first `defs.len() + 1` is free.
        let name = (1..=self.defs.len() + 1)
            .map(|k| {
                if k == 1 {
                    base.clone()
                } else {
                    format!("{base}{k}")
                }
            })
            .find(|candidate| !self.is_type_name(candidate))
            .unwrap_or(base);
        let kind = TypeKind::BitSet(set, count);
        self.defs.push(TypeDef::new(&name, kind, at.clone()));
        Ok(RustType::Subset(name))
    }

    /// Notes that the printed code calls the crate-private operation `op` of the bitset struct
    /// `name`.
    pub(crate) fn use_set_op(&mut self, name: &str, op: &'static str) {
        let _new = self.set_ops.entry(name.to_owned()).or_default().insert(op);
    }

    /// The elements of the bitset struct `name`.
    ///
    /// # Errors
    /// [`GenError::Internal`] when no bitset struct is named `name`.
    pub(crate) fn set_element(&self, name: &str) -> Result<&SetElement, GenError> {
        self.defs
            .iter()
            .find(|def| def.name() == name)
            .and_then(|def| match def.kind() {
                TypeKind::BitSet(element, _) => Some(element),
                TypeKind::Struct(_)
                | TypeKind::Enum(_)
                | TypeKind::Union(_)
                | TypeKind::Seq(..) => None,
            })
            .ok_or_else(|| GenError::Internal(format!("no bitset struct {name}")))
    }

    /// The number of elements of the bitset struct `name`.
    ///
    /// # Errors
    /// [`GenError::Internal`] when no bitset struct is named `name`.
    pub(crate) fn set_count(&self, name: &str) -> Result<usize, GenError> {
        self.defs
            .iter()
            .find(|def| def.name() == name)
            .and_then(|def| match def.kind() {
                TypeKind::BitSet(_, count) => Some(*count),
                TypeKind::Struct(_)
                | TypeKind::Enum(_)
                | TypeKind::Union(_)
                | TypeKind::Seq(..) => None,
            })
            .ok_or_else(|| GenError::Internal(format!("no bitset struct {name}")))
    }

    /// The unions whose values a bitset struct holds.
    #[must_use]
    pub fn set_unions(&self) -> Vec<String> {
        self.defs
            .iter()
            .filter_map(|def| match def.kind() {
                TypeKind::BitSet(SetElement::Union(name), _) => Some(name.clone()),
                TypeKind::BitSet(SetElement::Tuple(_), _)
                | TypeKind::Struct(_)
                | TypeKind::Enum(_)
                | TypeKind::Union(_)
                | TypeKind::Seq(..) => None,
            })
            .collect()
    }

    /// Whether a type takes the name `name`.
    fn is_type_name(&self, name: &str) -> bool {
        self.defs.iter().any(|def| def.name() == name)
    }
}

/// The element of a subset of the product `items` and the stem of its struct's name.
fn tuple_element(items: &[TlaType]) -> Result<(SetElement, String), String> {
    let mut ranges = Vec::new();
    let mut stem = String::new();
    let mut named = true;
    for item in items {
        let TlaType::Int(domain) = item else {
            return Err("SUBSET of a product of other than integer ranges".to_owned());
        };
        let (Some(lo), Some(hi)) = (domain.lower(), domain.upper()) else {
            return Err("SUBSET of a product with an empty factor".to_owned());
        };
        let len = i64::try_from(domain.values().len()).unwrap_or(i64::MAX);
        if hi - lo + 1 != len {
            return Err("SUBSET of a product of a set of integers with gaps".to_owned());
        }
        ranges.push(IntRange::new(lo, hi));
        match domain.name() {
            Some(name) => stem.push_str(&pascal(name)),
            None => named = false,
        }
    }
    let stem = if named { stem } else { "Tuple".to_owned() };
    Ok((SetElement::Tuple(ranges), stem))
}
