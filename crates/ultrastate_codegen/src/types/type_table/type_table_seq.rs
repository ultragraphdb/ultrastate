// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeSet;

use ultrastate_tla::{Location, SeqType, TlaModel};

use crate::utils::code::variant;
use crate::utils::names::{pascal, snake};
use crate::{GenError, RustType, TypeDef, TypeKind, TypeTable, TypeVariant};

/// The greatest capacity a sequence struct holds: its length is a `u16` at most.
const MAX_CAPACITY: usize = 65_535;

/// The crate-private operations of a sequence struct, each printed only where the printer used
/// it, with the operations each calls.
const OPERATIONS: [(&str, &[&str]); 6] = [
    ("EMPTY", &[]),
    ("push", &[]),
    ("item", &[]),
    ("concat", &["push"]),
    ("tail", &["EMPTY", "push"]),
    ("from_fn", &["EMPTY", "push"]),
];

impl TypeTable {
    /// The struct of the sequences of `seq`, written at `at`, defined after its element type:
    /// named after the element type and the capacity, as `MessageSeq3`.
    ///
    /// # Errors
    /// [`GenError::Unsupported`] for a capacity past `u16::MAX`, an element type without a
    /// name (a function, an `Option` or a sequence), or a name another type takes.
    pub(super) fn seq_type(
        &mut self,
        model: &TlaModel,
        seq: &SeqType,
        at: &Location,
    ) -> Result<RustType, GenError> {
        let capacity = seq.capacity();
        if capacity > MAX_CAPACITY {
            return Err(GenError::unsupported(
                format!("a sequence of capacity {capacity}, past {MAX_CAPACITY}"),
                Some(at.clone()),
            ));
        }
        let element = self.classify(model, seq.element(), at)?;
        let stem = match &element {
            RustType::Int(_) => "Int".to_owned(),
            RustType::Bool => "Bool".to_owned(),
            RustType::Bits(_) => "Set".to_owned(),
            RustType::Enum(name) | RustType::Struct(name) | RustType::Union(name) => name.clone(),
            RustType::Array(..) | RustType::Opt(_) | RustType::Seq(..) | RustType::Unknown => {
                return Err(GenError::unsupported(
                    "a sequence of functions or sequences",
                    Some(at.clone()),
                ));
            }
        };
        let name = format!("{stem}Seq{capacity}");
        let kind = TypeKind::Seq(element.clone(), capacity);
        match self.defs.iter().find(|def| def.name() == name) {
            Some(def) if *def.kind() != kind => {
                return Err(GenError::unsupported(
                    format!("the sequences {name}, a name another type takes"),
                    Some(at.clone()),
                ));
            }
            Some(_) => {}
            None => self.defs.push(TypeDef::new(&name, kind, at.clone())),
        }
        Ok(RustType::Seq(name, capacity, Box::new(element)))
    }

    /// Notes that the printed code calls the operation `op` of the sequence struct `name`.
    pub(crate) fn use_seq(&mut self, name: &str, op: &'static str) {
        let _new = self.seq_ops.entry(name.to_owned()).or_default().insert(op);
    }

    /// The operations of the sequence struct `name` the printed code calls, with those they
    /// call, and `EMPTY` when the `FILL` of a printed sequence struct names it.
    pub(super) fn seq_uses(&self, name: &str) -> BTreeSet<&'static str> {
        let mut filled = BTreeSet::new();
        loop {
            let before = filled.len();
            for def in &self.defs {
                if let TypeKind::Seq(element, _) = def.kind() {
                    let used = self.uses_of(def.name(), &filled);
                    if used.contains("EMPTY") || used.contains("item") {
                        self.seqs_in(element, &mut filled);
                    }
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
            RustType::Array(_, _, element) => self.seqs_in(element, found),
            RustType::Struct(name) => {
                for field in self.struct_fields(name).unwrap_or_default() {
                    self.seqs_in(field.ty(), found);
                }
            }
            RustType::Union(name) => {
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
            RustType::Seq(name, _, _) => Ok(format!("{name}::EMPTY")),
            RustType::Array(_, len, element) => Ok(format!("[{}; {len}]", self.filler(element)?)),
            RustType::Enum(name) => match self.kind_of(name)? {
                TypeKind::Enum(values) => values
                    .first()
                    .map(|v| format!("{name}::{}", pascal(v)))
                    .ok_or_else(|| GenError::Internal(format!("the enum {name} is empty"))),
                TypeKind::Struct(_) | TypeKind::Union(_) | TypeKind::Seq(..) => {
                    Err(GenError::Internal(format!("{name} is not an enum")))
                }
            },
            RustType::Struct(name) => {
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
            RustType::Union(name) => {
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
