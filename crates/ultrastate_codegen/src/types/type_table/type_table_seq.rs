// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeSet;

use ultrastate_tla::{Location, SeqType, TlaModel};

use super::type_table_domain::joined;
use super::type_table_read::definition_at;
use super::type_table_seq_size::{MAX_SCALARS, stem, wide};
use crate::utils::code::variant;
use crate::utils::names::{cite, snake, variant_name};
use crate::{GenError, RustType, TypeDef, TypeKind, TypeTable, TypeVariant};

/// The crate-private operations of a sequence struct, each printed only where the printer used
/// it, with the operations each calls.
const OPERATIONS: [(&str, &[&str]); 7] = [
    ("EMPTY", &[]),
    ("push", &[]),
    ("item", &[]),
    ("item_mut", &[]),
    ("concat", &["push"]),
    ("tail", &["EMPTY", "push"]),
    ("from_fn", &["EMPTY", "push"]),
];

impl TypeTable {
    /// The struct of the sequences of `seq`, written at `at`, defined after its element type:
    /// named after the element type and the capacity, as `MessageSeq3` or `IntSeq2Seq3`.
    /// Sequences whose elements differ only in their integers, Booleans or sets share the
    /// struct, which holds the sequences of them all.
    ///
    /// # Errors
    /// [`GenError::Unsupported`] for items of more than [`MAX_SCALARS`] scalar values, an
    /// element that is an `Option`, or a name another type takes, sequences of another Rust
    /// type among them.
    pub(super) fn seq_type(
        &mut self,
        model: &TlaModel,
        seq: &SeqType,
        at: &Location,
    ) -> Result<RustType, GenError> {
        let capacity = seq.capacity();
        let element = self.classify(model, seq.element(), at)?;
        let stem = stem(&element).ok_or_else(|| {
            GenError::unsupported(
                "a sequence of other than values of the node",
                Some(at.clone()),
            )
        })?;
        let scalars = self.scalars(&element).max(1).saturating_mul(wide(capacity));
        if scalars > MAX_SCALARS {
            return Err(GenError::unsupported(
                format!(
                    "a sequence of capacity {capacity} holding {scalars} scalar values, past the \
                     {MAX_SCALARS} a sequence struct holds"
                ),
                Some(at.clone()),
            ));
        }
        let name = format!("{stem}Seq{capacity}");
        let storage = element.storage_type()?;
        match self.defs.iter().find(|def| def.name() == name) {
            Some(def) => {
                let TypeKind::Seq(first, held) = def.kind() else {
                    return Err(clash(&name, &definition_at(model, &name), at, at));
                };
                if first.storage_type()? != storage {
                    return Err(GenError::unsupported(
                        format!(
                            "the sequences of {} ({}) and of {storage}, which both print as the \
                             type {name}",
                            first.storage_type()?,
                            cite(def.location())
                        ),
                        Some(at.clone()),
                    ));
                }
                self.share(&name, &element, (&held.clone(), seq));
            }
            None => {
                let kind = TypeKind::Seq(element.clone(), seq.clone());
                self.defs.push(TypeDef::new(&name, kind, at.clone()));
            }
        }
        Ok(RustType::Seq(name, capacity, Box::new(element)))
    }

    /// Widens the sequence struct `name` of `element`, which holds the sequences of `held`, to
    /// hold those of `seq` too, and notes that it is shared when their items' sets differ.
    fn share(&mut self, name: &str, element: &RustType, (held, seq): (&SeqType, &SeqType)) {
        let (a, b) = (held.element(), seq.element());
        if self.admits(element, Some(a), b) && self.admits(element, Some(b), a) {
            return;
        }
        let _new = self.shared_seqs.insert(name.to_owned());
        for def in self.defs.iter_mut().filter(|def| def.name() == name) {
            if let TypeKind::Seq(_, all) = def.kind_mut() {
                *all = joined(held, seq);
            }
        }
    }

    /// Refuses the type of the definition `name` when a sequence struct takes the name.
    ///
    /// # Errors
    /// [`GenError::Unsupported`] at the definition, naming it and the sequences.
    pub(super) fn check_unlike_seq(&self, model: &TlaModel, name: &str) -> Result<(), GenError> {
        let seq = self
            .defs
            .iter()
            .find(|def| def.name() == name && matches!(def.kind(), TypeKind::Seq(..)));
        match seq {
            Some(seq) => {
                let def_at = definition_at(model, name);
                Err(clash(name, &def_at, seq.location(), &def_at))
            }
            None => Ok(()),
        }
    }

    /// Notes that the printed code calls the operation `op` of the sequence struct `name`.
    pub(crate) fn use_seq(&mut self, name: &str, op: &'static str) {
        let _new = self.seq_ops.entry(name.to_owned()).or_default().insert(op);
    }

    /// The operations of the sequence struct `name` the printed code calls, with those they
    /// call, and `EMPTY` when the `FILL` of a sequence struct or the fallback of a narrowing
    /// names it.
    pub(super) fn seq_uses(&self, name: &str) -> BTreeSet<&'static str> {
        let mut filled = BTreeSet::new();
        for (small, _) in &self.narrowings {
            self.seqs_in(&RustType::union(small), &mut filled);
        }
        loop {
            let before = filled.len();
            for def in &self.defs {
                // Every sequence struct holds `FILL`, its element's filler.
                if let TypeKind::Seq(element, _) = def.kind() {
                    self.seqs_in(element, &mut filled);
                }
            }
            if filled.len() == before {
                return self.uses_of(name, &filled);
            }
        }
    }

    /// The operations of the sequence struct `name` the printed code calls, with those they
    /// call, and `EMPTY` if `filled` holds `name`.
    fn uses_of(&self, name: &str, filled: &BTreeSet<String>) -> BTreeSet<&'static str> {
        let mut used = self.seq_ops.get(name).cloned().unwrap_or_default();
        if filled.contains(name) {
            let _new = used.insert("EMPTY");
        }
        for (op, calls) in OPERATIONS {
            if used.contains(op) {
                used.extend(calls.iter().copied());
            }
        }
        used
    }

    /// Adds to `found` the sequence structs `ty`'s filler names: `ty` itself, and those of its
    /// fields and entries.
    fn seqs_in(&self, ty: &RustType, found: &mut BTreeSet<String>) {
        match ty {
            RustType::Seq(name, _, _) => {
                let _new = found.insert(name.clone());
            }
            RustType::Array(_, element) => self.seqs_in(element, found),
            RustType::Struct(name, _) => {
                for field in self.struct_fields(name).unwrap_or_default() {
                    self.seqs_in(field.ty(), found);
                }
            }
            RustType::Union(name, _) => {
                let first = self.union_variants(name).ok().and_then(|v| v.first());
                for field in first.map(TypeVariant::fields).unwrap_or_default() {
                    self.seqs_in(field.ty(), found);
                }
            }
            RustType::Int(_)
            | RustType::Bool
            | RustType::Bits(_)
            | RustType::Enum(_)
            | RustType::Opt(_)
            | RustType::Subset(..)
            | RustType::Unknown => {}
        }
    }

    /// A fixed value of `ty` as a constant expression, in `ty`'s storage type: `0`, `false`, the
    /// first variant, the empty sequence, and these in every field and entry.
    ///
    /// # Errors
    /// [`GenError::Internal`] for a type no expression fixed or a type the table lacks.
    pub(super) fn filler(&self, ty: &RustType) -> Result<String, GenError> {
        match ty {
            RustType::Int(_) | RustType::Bits(_) => Ok("0".to_owned()),
            RustType::Bool => Ok("false".to_owned()),
            RustType::Opt(_) => Ok("None".to_owned()),
            RustType::Seq(name, _, _) | RustType::Subset(name, _) => Ok(format!("{name}::EMPTY")),
            RustType::Array(len, element) => Ok(format!("[{}; {len}]", self.filler(element)?)),
            RustType::Enum(name) => match self.kind_of(name)? {
                TypeKind::Enum(values) => values
                    .first()
                    .map(|v| format!("{name}::{}", variant_name(v)))
                    .ok_or_else(|| GenError::Internal(format!("the enum {name} is empty"))),
                TypeKind::Struct(_)
                | TypeKind::Union(_)
                | TypeKind::Seq(..)
                | TypeKind::BitSet(..) => Err(GenError::Internal(format!("{name} is not an enum"))),
            },
            RustType::Struct(name, _) => {
                let mut parts = Vec::new();
                for field in self.struct_fields(name)? {
                    parts.push(format!(
                        "{}: {}",
                        snake(field.name()),
                        self.filler(field.ty())?
                    ));
                }
                Ok(format!("{name} {{ {} }}", parts.join(", ")))
            }
            RustType::Union(name, _) => {
                let first = self
                    .union_variants(name)?
                    .first()
                    .ok_or_else(|| GenError::Internal(format!("the union {name} is empty")))?;
                let mut parts = Vec::new();
                for field in first.fields() {
                    parts.push(format!(
                        "{}: {}",
                        snake(field.name()),
                        self.filler(field.ty())?
                    ));
                }
                Ok(variant(name, first.tag(), &parts.join(", ")))
            }
            RustType::Unknown => Err(GenError::Internal(
                "a type no expression fixed fills a sequence".to_owned(),
            )),
        }
    }

    /// What the type `name` is.
    fn kind_of(&self, name: &str) -> Result<&TypeKind, GenError> {
        self.defs
            .iter()
            .find(|def| def.name() == name)
            .map(TypeDef::kind)
            .ok_or_else(|| GenError::Internal(format!("no type {name}")))
    }
}

/// The refusal, at `at`, of the definition `name` at `def_at` and the sequences written at
/// `seq_at`, which both print as the type `name`.
fn clash(name: &str, def_at: &Location, seq_at: &Location, at: &Location) -> GenError {
    GenError::unsupported(
        format!(
            "the definition {name} ({}) and the sequences at {}, which both print as the type {name}",
            cite(def_at),
            cite(seq_at)
        ),
        Some(at.clone()),
    )
}
