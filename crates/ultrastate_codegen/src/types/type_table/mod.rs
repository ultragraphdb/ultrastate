// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod type_table_index;
mod type_table_items;
mod type_table_read;

use std::collections::{BTreeMap, HashMap};

use ultrastate_tla::Location;

use crate::utils::names::pascal;
use crate::{GenError, IntRange, RustType, TypeDef, TypeField, TypeKind, TypeVariant};

/// The types a generated crate defines, in the order they were met, with the integer domains the
/// generated code names as constants and the range of every integer domain met.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeTable {
    defs: Vec<TypeDef>,
    domains: BTreeMap<String, Vec<i64>>,
    int_range: IntRange,
    field_values: HashMap<(String, String), Vec<i64>>,
    anonymous: usize,
}

impl TypeTable {
    /// The types defined, each after the types it uses.
    #[must_use]
    pub fn defs(&self) -> &[TypeDef] {
        &self.defs
    }

    /// The domain constants by name, each with its values ascending.
    #[must_use]
    pub fn domains(&self) -> &BTreeMap<String, Vec<i64>> {
        &self.domains
    }

    /// The least and greatest value of every integer domain met, and 0.
    #[must_use]
    pub fn int_range(&self) -> IntRange {
        self.int_range
    }

    /// The values of the integer field `field` of the variant `tag`.
    #[must_use]
    pub fn field_values(&self, tag: &str, field: &str) -> Option<&[i64]> {
        self.field_values
            .get(&(tag.to_owned(), field.to_owned()))
            .map(Vec::as_slice)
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
            Some(TypeKind::Enum(_) | TypeKind::Union(_)) | None => {
                Err(GenError::Internal(format!("no struct {name}")))
            }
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
            Some(TypeKind::Enum(_) | TypeKind::Struct(_)) | None => {
                Err(GenError::Internal(format!("no union {name}")))
            }
        }
    }

    /// Notes `values` among the integers met.
    pub(crate) fn note(&mut self, values: &[i64]) {
        for value in values {
            self.int_range = self.int_range.hull(&IntRange::point(*value));
        }
    }

    /// Registers the domain constant `name` with `values`, unless one is registered.
    pub(crate) fn register_domain(&mut self, name: &str, values: Vec<i64>) {
        if self.domains.contains_key(name) {
            return;
        }
        self.note(&values);
        let _new = self.domains.insert(name.to_owned(), values);
    }

    /// A fresh name for a domain no definition names: `DOM`, `DOM_2`, ...
    pub(crate) fn anonymous_domain(&mut self) -> String {
        self.anonymous += 1;
        if self.anonymous == 1 {
            "DOM".to_owned()
        } else {
            format!("DOM_{}", self.anonymous)
        }
    }

    /// The struct with exactly the fields `names`, in any order, defined at `location` with
    /// fields of unknown type if none is.
    pub(crate) fn struct_for(&mut self, names: &[String], location: &Location) -> String {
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
        name
    }

    /// Joins `ty` into the type of the field `field` of the struct `strukt`.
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
