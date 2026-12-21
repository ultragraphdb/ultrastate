// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::{Location, TlaModel, TlaType};

use crate::utils::names::pascal;
use crate::{GenError, IntRange, RustType, SetElement, TypeDef, TypeKind, TypeTable};

/// The most elements a bitset struct of tuples holds: its words take at most 8 KiB. One of a
/// union's values holds as many as the union's index numbers.
const MAX_ELEMENTS: usize = 1 << 16;

impl TypeTable {
    /// The bitset struct of the subsets of `element`, written at `at`: a product of integer
    /// ranges without gaps, or a union of tagged records. Subsets of equal elements share one
    /// struct, named after the union (`MessageSet`) or the ranges' definitions
    /// (`BallotDecreeSet`; `TupleSet` when a range has no name).
    ///
    /// # Errors
    /// [`GenError::Unsupported`] for other elements, a range with gaps, more than
    /// [`MAX_ELEMENTS`] tuples, or a union [`TypeTable::indexed_count`] refuses.
    pub(super) fn subset_type(
        &mut self,
        model: &TlaModel,
        element: &TlaType,
        at: &Location,
    ) -> Result<RustType, GenError> {
        let refuse = |what: String| GenError::unsupported(what, Some(at.clone()));
        let (set, stem) = match element {
            TlaType::Union(union) => {
                let RustType::Union(name, _) = self.union_type(model, union)? else {
                    return Err(GenError::Internal("a union without its enum".to_owned()));
                };
                (SetElement::Union(name.clone()), name)
            }
            TlaType::Tuple(_) if self.is_resized => {
                return Err(refuse(
                    "SUBSET of tuples with --sizes, whose bits number the tuples at one size"
                        .to_owned(),
                ));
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
        let count = match &set {
            SetElement::Union(union) => self.indexed_count(union)?,
            SetElement::Tuple(_) => element
                .cardinality()
                .and_then(|n| usize::try_from(n).ok())
                .filter(|n| *n <= MAX_ELEMENTS)
                .ok_or_else(|| refuse(format!("SUBSET of more than {MAX_ELEMENTS} values")))?,
        };
        if let Some(def) = self
            .defs
            .iter()
            .find(|def| matches!(def.kind(), TypeKind::BitSet(e, _) if *e == set))
        {
            return Ok(RustType::subset(def.name()));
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
        Ok(RustType::subset(&name))
    }

    /// Notes that the printed code calls the crate-private operation `op` of the bitset struct
    /// `name`.
    pub(crate) fn use_set_op(&mut self, name: &str, op: &'static str) {
        let _new = self.set_ops.entry(name.to_owned()).or_default().insert(op);
    }

    /// Notes that the printed code adds an element to the bitset struct `name` through `with`,
    /// one whose type places it in the set's domain when `inside`.
    pub(crate) fn note_with(&mut self, name: &str, inside: bool) {
        self.use_set_op(name, "with");
        if !self.proved {
            self.use_set_op(
                name,
                if inside {
                    "with inside"
                } else {
                    "with outside"
                },
            );
        }
    }

    /// States whether the code printed from here on is that of the cluster's variables, whose
    /// sets the obligations and the type invariant prove in their domains.
    pub(crate) fn set_proved(&mut self, proved: bool) {
        self.proved = proved;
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
        let len = i64::try_from(domain.values().count()).unwrap_or(i64::MAX);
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
