// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod type_table_bitset;
mod type_table_dense;
mod type_table_dense_code;
mod type_table_domain;
mod type_table_index;
mod type_table_items;
mod type_table_limit;
mod type_table_names;
mod type_table_narrow;
mod type_table_new;
mod type_table_read;
mod type_table_seq;
mod type_table_seq_code;
mod type_table_seq_size;
mod type_table_subset;
mod type_table_union;
mod type_table_wide;

use std::collections::{BTreeMap, BTreeSet, HashMap};

use ultrastate_tla::{IntSet, Location, RecordType, UnionType};

use crate::types::domain_source::DomainSource;
use crate::types::type_table::type_table_new::Sentinel;
pub(crate) use crate::types::type_table::type_table_wide::MOST_LISTED;
use crate::utils::names::pascal;
use crate::{
    GenError, IntRange, IntStorage, RustType, SetDomain, TypeDef, TypeField, TypeKind, TypeVariant,
};

/// The types a generated crate defines, in the order they were met, with the integer domains the
/// generated code names as constants, the range of every integer domain met, and the values any
/// bitset may hold.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeTable {
    storage: IntStorage,
    /// Whether the model's constants have sizes of their own: no text may then list what a size
    /// changes.
    is_resized: bool,
    /// Each union that reads a resized constant, with where it does.
    resized_unions: BTreeMap<String, String>,
    defs: Vec<TypeDef>,
    domains: BTreeMap<String, IntSet>,
    sources: BTreeMap<String, DomainSource>,
    /// The constant names the specification's definitions and constants print as: no set that
    /// no definition names takes one.
    reserved: BTreeSet<String>,
    int_range: IntRange,
    set_values: Option<IntRange>,
    field_values: HashMap<(String, String), IntSet>,
    anonymous: usize,
    /// The crate-private operations of each sequence struct the printed code calls.
    seq_ops: BTreeMap<String, BTreeSet<&'static str>>,
    /// The sequence structs shared by sequence types whose items lie in different sets.
    shared_seqs: BTreeSet<String>,
    /// Each domain constant to the first one registered with equal values.
    same_values: BTreeMap<String, String>,
    /// The pairs of unions, the narrower first, whose narrowing the printed code calls.
    narrowings: BTreeSet<(String, String)>,
    /// The crate-private operations of each bitset struct the printed code calls, and with
    /// `with` what its elements' types prove.
    set_ops: BTreeMap<String, BTreeSet<&'static str>>,
    /// Whether the code being printed is that of the cluster's variables.
    proved: bool,
    /// The TLA+ type of each struct a definition names, with its sentinel record's name and
    /// fields as Rust literals if it declares one.
    records: BTreeMap<String, (RecordType, Option<Sentinel>)>,
    /// The TLA+ type of each union a definition names.
    unions: BTreeMap<String, UnionType>,
    /// Each bitset struct first defined for a state variable, with the variable's name.
    typed_by: BTreeMap<String, String>,
    /// Each struct of records no definition names, with the definition that builds the first.
    built_in: BTreeMap<String, String>,
}

impl TypeTable {
    /// The types defined, each after the types it uses.
    #[must_use]
    pub fn defs(&self) -> &[TypeDef] {
        &self.defs
    }

    /// The domain constants by name, each with its values.
    #[must_use]
    pub fn domains(&self) -> &BTreeMap<String, IntSet> {
        &self.domains
    }

    /// How the crate stores and computes integers.
    #[must_use]
    pub fn storage(&self) -> IntStorage {
        self.storage
    }

    /// The least and greatest value of every integer domain met, and 0.
    #[must_use]
    pub fn int_range(&self) -> IntRange {
        self.int_range
    }

    /// The values of the integer field `field` of the variant `tag`.
    #[must_use]
    pub fn field_values(&self, tag: &str, field: &str) -> Option<&IntSet> {
        self.field_values.get(&(tag.to_owned(), field.to_owned()))
    }

    /// The fields of the struct `name`.
    ///
    /// # Errors
    /// [`GenError::Internal`] when no struct is named `name`.
    pub fn struct_fields(&self, name: &str) -> Result<&[TypeField], GenError> {
        match self
            .defs
            .iter()
            .find(|def| def.name() == name)
            .map(TypeDef::kind)
        {
            Some(TypeKind::Struct(fields)) => Ok(fields),
            Some(
                TypeKind::Enum(_) | TypeKind::Union(_) | TypeKind::Seq(..) | TypeKind::BitSet(..),
            )
            | None => Err(GenError::Internal(format!("no struct {name}"))),
        }
    }

    /// The variants of the union `name`.
    ///
    /// # Errors
    /// [`GenError::Internal`] when no union is named `name`.
    pub fn union_variants(&self, name: &str) -> Result<&[TypeVariant], GenError> {
        match self
            .defs
            .iter()
            .find(|def| def.name() == name)
            .map(TypeDef::kind)
        {
            Some(TypeKind::Union(variants)) => Ok(variants),
            Some(
                TypeKind::Enum(_) | TypeKind::Struct(_) | TypeKind::Seq(..) | TypeKind::BitSet(..),
            )
            | None => Err(GenError::Internal(format!("no union {name}"))),
        }
    }

    /// The values any bitset may hold: bit `x` holds the value `x`. `None` when no set was met.
    pub(crate) fn set_values(&self) -> Option<IntRange> {
        self.set_values
    }

    /// Where the domain constant `name` comes from.
    pub(crate) fn domain_source(&self, name: &str) -> Option<&DomainSource> {
        self.sources.get(name)
    }

    /// Notes `values`, those of the domain `name` if it has one, among the integers met.
    ///
    /// # Errors
    /// [`GenError::Range`] at `at` for a negative value the crate's storage does not hold.
    pub(crate) fn note(
        &mut self,
        values: &IntSet,
        name: Option<&str>,
        at: Option<&Location>,
    ) -> Result<(), GenError> {
        if let (Some(lo), Some(hi)) = (values.first(), values.last()) {
            if self.storage == IntStorage::Unsigned && lo < 0 {
                let domain = name.map_or_else(|| "a set".to_owned(), |n| format!("the domain {n}"));
                return Err(GenError::Range {
                    what: format!(
                        "{domain}, which holds {lo}: --unsigned stores no negative value"
                    ),
                    location: at.cloned(),
                });
            }
            self.int_range = self.int_range.hull(&IntRange::new(lo, hi));
        }
        Ok(())
    }

    /// Notes `range` among the values a bitset holds, and returns the domain of them; refused
    /// unless it lies in `0..64`, the bits of the widest `Set`.
    ///
    /// # Errors
    /// [`GenError::Unsupported`] at `at` for a value outside `0..64`.
    pub(crate) fn note_set(
        &mut self,
        range: IntRange,
        at: &Location,
    ) -> Result<SetDomain, GenError> {
        let domain = SetDomain::of_range(range).ok_or_else(|| {
            GenError::unsupported(
                format!(
                    "a set that may hold values in {}..={}, outside the 0..64 a bitset holds",
                    range.lo(),
                    range.hi()
                ),
                Some(at.clone()),
            )
        })?;
        self.set_values = Some(self.set_values.map_or(range, |known| known.hull(&range)));
        Ok(domain)
    }

    /// Registers the domain constant `name` from `source` with `values`. The same definition may
    /// register its constant again, which changes nothing.
    ///
    /// # Errors
    /// [`GenError::Unsupported`] when another definition or set registered `name`.
    pub(crate) fn register_domain(
        &mut self,
        name: &str,
        source: DomainSource,
        values: IntSet,
    ) -> Result<(), GenError> {
        if let Some(known) = self.sources.get(name) {
            if known.owner.is_some() && known.owner == source.owner {
                return Ok(());
            }
            return Err(GenError::unsupported(
                format!(
                    "{} and {}, which both print as the constant {name}",
                    known.describe(),
                    source.describe()
                ),
                Some(source.at),
            ));
        }
        self.note(&values, source.owner.as_deref(), Some(&source.at))?;
        let first = self
            .same_values
            .values()
            .find(|first| self.domains.get(*first) == Some(&values))
            .cloned()
            .unwrap_or_else(|| name.to_owned());
        let _first = self.same_values.insert(name.to_owned(), first);
        let _new = self.domains.insert(name.to_owned(), values);
        let _source = self.sources.insert(name.to_owned(), source);
        Ok(())
    }

    /// Of the domain constants with the values of `name`, the first registered.
    pub(crate) fn canonical(&self, name: &str) -> String {
        self.same_values
            .get(name)
            .cloned()
            .unwrap_or_else(|| name.to_owned())
    }

    /// A fresh name for a domain no definition names: `DOM`, `DOM_2`, ..., skipping every name
    /// a definition or constant of the specification prints as.
    pub(crate) fn anonymous_domain(&mut self) -> String {
        loop {
            self.anonymous += 1;
            let name = if self.anonymous == 1 {
                "DOM".to_owned()
            } else {
                format!("DOM_{}", self.anonymous)
            };
            if !self.reserved.contains(&name) && !self.domains.contains_key(&name) {
                return name;
            }
        }
    }

    /// The struct with exactly the fields `names`, in any order, defined at `location` in the
    /// definition `within` with fields of unknown type if none is.
    pub(crate) fn struct_for(
        &mut self,
        names: &[String],
        location: &Location,
        within: &str,
    ) -> String {
        let mut sorted = names.to_vec();
        sorted.sort();
        for def in &self.defs {
            if let TypeKind::Struct(fields) = def.kind() {
                let mut own: Vec<String> = fields.iter().map(|f| f.name().to_owned()).collect();
                own.sort();
                if own == sorted {
                    return def.name().to_owned();
                }
            }
        }
        let name: String = names.iter().map(|n| pascal(n)).collect();
        let fields = names
            .iter()
            .map(|n| TypeField::new(n, RustType::Unknown, location.clone()))
            .collect();
        self.defs.push(TypeDef::new(
            &name,
            TypeKind::Struct(fields),
            location.clone(),
        ));
        let _first = self.built_in.insert(name.clone(), within.to_owned());
        name
    }

    /// Whether a record literal, not a definition, gave the struct `name`.
    pub(crate) fn is_built_in(&self, name: &str) -> bool {
        self.built_in.contains_key(name)
    }

    /// Notes that the bitset structs defined from the `from`th type on were defined for the type
    /// `TypeOK` gives the state variable `var`.
    pub(crate) fn note_typed_by(&mut self, from: usize, var: &str) {
        for def in self.defs.iter().skip(from) {
            if matches!(def.kind(), TypeKind::BitSet(..)) {
                let _new = self.typed_by.insert(def.name().to_owned(), var.to_owned());
            }
        }
    }

    /// Joins `ty` into the type of the field `field` of the struct `strukt`, which no definition
    /// names: a defined one declares its types.
    ///
    /// # Errors
    /// [`GenError::Unsupported`] when the field's type and `ty` do not merge.
    pub(crate) fn refine_field(
        &mut self,
        strukt: &str,
        field: &str,
        ty: &RustType,
    ) -> Result<(), GenError> {
        for def in &mut self.defs {
            if def.name() != strukt {
                continue;
            }
            if let TypeKind::Struct(fields) = def.kind_mut() {
                for f in fields.iter_mut().filter(|f| f.name() == field) {
                    let merged = f.ty().merge(ty)?;
                    f.set_ty(merged);
                }
            }
        }
        Ok(())
    }
}
