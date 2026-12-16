// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The sets of the values a Rust type holds: their join for sequence fields that share a
//! struct, and whether one lies in another or holds what an expression may take.

use std::collections::BTreeSet;

use ultrastate_tla::{FunctionType, IntDomain, SeqType, TlaType};

use crate::{GenError, RustType, TypeField, TypeKind, TypeTable};

impl TypeTable {
    /// The sequences the struct `name` holds: those of every sequence type that shares it.
    pub(super) fn held_sequences(&self, name: &str) -> Option<&SeqType> {
        self.defs
            .iter()
            .find(|def| def.name() == name)
            .and_then(|def| match def.kind() {
                TypeKind::Seq(_, held) => Some(held),
                TypeKind::Struct(_)
                | TypeKind::Enum(_)
                | TypeKind::Union(_)
                | TypeKind::BitSet(..) => None,
            })
    }

    /// The integers of a value of the type `rust` and the TLA+ type `tla` if known: those an
    /// integer may be, or the elements a `Set` may hold. `None` for another type.
    pub(super) fn integers(&self, rust: &RustType, tla: Option<&TlaType>) -> Option<Vec<i64>> {
        match (rust, tla) {
            (RustType::Int(_), Some(TlaType::Int(domain))) => Some(domain.values().to_vec()),
            (RustType::Int(range), _) => Some((range.lo()..=range.hi()).collect()),
            (RustType::Bits(_), Some(TlaType::Subset(element))) => {
                if let TlaType::Int(domain) = &**element {
                    Some(domain.values().to_vec())
                } else {
                    None
                }
            }
            (RustType::Bits(domain), _) => Some(domain.values()),
            _ => None,
        }
    }

    /// Whether every value an expression of type `ty` may take is one of the field `field` of the
    /// variant `tag` of the union `of`.
    ///
    /// # Errors
    /// [`GenError::Internal`] when the union has no such field.
    pub(crate) fn field_holds(
        &self,
        of: &str,
        tag: &str,
        field: &TypeField,
        ty: &RustType,
    ) -> Result<bool, GenError> {
        Ok(self.holds(self.field_type(of, tag, field)?, ty))
    }

    /// Whether every value an expression of type `rust` may take is one of `tla`. False where
    /// `rust` cannot tell, as for a record with a sentinel.
    fn holds(&self, tla: &TlaType, rust: &RustType) -> bool {
        match (tla, rust) {
            (TlaType::Int(domain), RustType::Int(range)) => {
                let values = domain.values();
                (range.lo()..=range.hi()).all(|x| values.binary_search(&x).is_ok())
            }
            (TlaType::Bool(values), RustType::Bool) => values.len() == 2,
            (TlaType::Enum(_), RustType::Enum(_)) => true,
            (TlaType::Subset(element), RustType::Bits(set)) => {
                matches!(&**element, TlaType::Int(domain) if holds_all(domain.values(), &set.values()))
            }
            (TlaType::Function(function), RustType::Array(_, item)) => {
                self.holds(function.range(), item)
            }
            (TlaType::Seq(_), RustType::Opt(item)) if **item == RustType::Unknown => true,
            (TlaType::Seq(seq), RustType::Opt(item) | RustType::Seq(_, _, item)) => {
                self.holds(seq.element(), item)
            }
            (TlaType::Record(record), RustType::Struct(name, wider)) => {
                let declared = self.struct_fields(name).unwrap_or_default();
                record.sentinel().is_none()
                    && record.fields().iter().all(|field| {
                        let own = declared.iter().find(|f| f.name() == field.name());
                        wider
                            .get(field.name())
                            .or(own.map(TypeField::ty))
                            .is_some_and(|ty| self.holds(field.ty(), ty))
                    })
            }
            _ => false,
        }
    }

    /// Whether every value of `held` is a value of the type `rust` and the TLA+ type `own` if
    /// known. Both print as the same Rust type, so two records, unions, enumerations or bitset
    /// structs are equal.
    pub(super) fn admits(&self, rust: &RustType, own: Option<&TlaType>, held: &TlaType) -> bool {
        match (rust, held) {
            (RustType::Int(_), TlaType::Int(domain)) => self
                .integers(rust, own)
                .is_some_and(|own| holds_all(&own, domain.values())),
            (RustType::Bits(_), TlaType::Subset(element)) => match (&**element, own) {
                (TlaType::Int(domain), _) => self
                    .integers(rust, own)
                    .is_none_or(|own| holds_all(&own, domain.values())),
                _ => true,
            },
            (RustType::Bool, TlaType::Bool(values)) => match own {
                Some(TlaType::Bool(own)) => values.iter().all(|v| own.contains(v)),
                Some(_) | None => true,
            },
            (RustType::Array(_, item), TlaType::Function(function)) => {
                self.admits(item, item_type(own), function.range())
            }
            (RustType::Seq(_, _, item), TlaType::Seq(seq)) => {
                self.admits(item, item_type(own), seq.element())
            }
            _ => true,
        }
    }
}

/// The type of the items of the functions or sequences of `tla`.
pub(super) fn item_type(tla: Option<&TlaType>) -> Option<&TlaType> {
    match tla {
        Some(TlaType::Function(function)) => Some(function.range()),
        Some(TlaType::Seq(seq)) => Some(seq.element()),
        Some(_) | None => None,
    }
}

/// A type that holds every value of `a` and of `b`, two types that print as one Rust type: the
/// union of two sets of integers or Booleans, the subsets of the union of two sets, and the
/// functions and sequences over the join of their items. Records, unions and enumerations of
/// one Rust type are one definition's.
pub(super) fn join(a: &TlaType, b: &TlaType) -> TlaType {
    match (a, b) {
        (TlaType::Int(x), TlaType::Int(y)) if x.values() != y.values() => TlaType::Int(
            IntDomain::new(None, [x.values(), y.values()].concat(), None),
        ),
        (TlaType::Bool(x), TlaType::Bool(y)) => {
            let both: BTreeSet<bool> = x.iter().chain(y).copied().collect();
            TlaType::Bool(both.into_iter().collect())
        }
        (TlaType::Subset(x), TlaType::Subset(y)) => TlaType::Subset(Box::new(join(x, y))),
        (TlaType::Function(f), TlaType::Function(g)) => TlaType::Function(FunctionType::new(
            f.domain().clone(),
            join(f.range(), g.range()),
        )),
        (TlaType::Seq(s), TlaType::Seq(t)) => TlaType::Seq(joined(s, t)),
        _ => a.clone(),
    }
}

/// The sequences over the join of the elements of `s` and `t`, two types of one capacity.
pub(super) fn joined(s: &SeqType, t: &SeqType) -> SeqType {
    SeqType::new(join(s.element(), t.element()), s.capacity())
}

/// Whether `own` holds every one of `values`; both ascend.
fn holds_all(own: &[i64], values: &[i64]) -> bool {
    values.iter().all(|v| own.binary_search(v).is_ok())
}
