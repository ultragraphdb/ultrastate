// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::utils::code::variant;
use crate::utils::names::{cite, snake, variant_name};
use crate::utils::wrap::item_doc;
use crate::{GenError, TypeDef, TypeField, TypeItem, TypeKind, TypeTable, TypeVariant};

/// The derives of every generated type: values are `Copy`, compared and hashed by content.
pub(super) const DERIVE: &str =
    "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]";

impl TypeTable {
    /// One item per type, in the order of [`TypeTable::defs`]: its definition, with its getters
    /// or checked constructors, the `From` impls into each union that holds all its variants,
    /// and the narrowings from a wider union the printed code calls. `field_vis` is the
    /// visibility of struct fields: private in one file, `pub(crate) ` across files.
    ///
    /// # Errors
    /// [`GenError::Unsupported`] for a struct field whose type no expression fixed.
    pub fn type_items(&self, field_vis: &str) -> Result<Vec<TypeItem>, GenError> {
        let mut items = Vec::new();
        for def in &self.defs {
            let doc = match self.built_in.get(def.name()) {
                Some(within) => item_doc(&anonymous_doc(def, within)).trim_end().to_owned(),
                None => format!("/// `{}` ({}).", def.name(), cite(def.location())),
            };
            let code = match def.kind() {
                TypeKind::Struct(fields) => self.struct_code(def, &doc, fields, field_vis)?,
                TypeKind::Enum(values) => enum_code(def, &doc, values),
                TypeKind::Union(variants) => {
                    items.push(self.union_item(def, variants, field_vis)?);
                    continue;
                }
                TypeKind::Seq(element, capacity) => self.seq_code(def, &doc, element, *capacity)?,
                TypeKind::BitSet(element, count) => self.bitset_code(def, element, *count),
            };
            items.push(TypeItem::new(def.name(), code));
        }
        for (big, code) in self.conversions() {
            if let Some(item) = items.iter_mut().find(|item| item.name() == big) {
                item.add_impl("from", &code);
            }
        }
        for (small, code) in self.narrowings_code()? {
            if let Some(item) = items.iter_mut().find(|item| item.name() == small) {
                item.add_impl("narrow", &code);
            }
        }
        Ok(items)
    }

    /// For each pair of unions [`TypeTable::converts`] holds for, the wider one's name and the
    /// `From` impl between them.
    fn conversions(&self) -> Vec<(String, String)> {
        let unions: Vec<(&str, &[TypeVariant])> = self
            .defs
            .iter()
            .filter_map(|def| match def.kind() {
                TypeKind::Union(variants) => Some((def.name(), variants.as_slice())),
                TypeKind::Struct(_)
                | TypeKind::Enum(_)
                | TypeKind::Seq(..)
                | TypeKind::BitSet(..) => None,
            })
            .collect();
        let mut out = Vec::new();
        for (small, svs) in &unions {
            for (big, _) in &unions {
                if self.converts(small, big) {
                    out.push(((*big).to_owned(), from_code(small, big, svs)));
                }
            }
        }
        out
    }
}

impl TypeTable {
    /// The struct `def` with its fields, its checked constructor and its getters.
    fn struct_code(
        &self,
        def: &TypeDef,
        doc: &str,
        fields: &[TypeField],
        field_vis: &str,
    ) -> Result<String, GenError> {
        let mut decls = Vec::new();
        let mut getters = Vec::new();
        for field in fields {
            let (n, f, at) = (field.name(), snake(field.name()), cite(field.location()));
            if !field.ty().is_fixed() {
                return Err(GenError::unsupported(
                    format!(
                        "the field {n} of {}, whose type no expression fixes, as the outbox of a \
                         node that never sends",
                        def.name()
                    ),
                    Some(field.location().clone()),
                ));
            }
            let storage = field.ty().storage_type()?;
            decls.push(format!(
                "    /// `{n}` ({at}).\n    {field_vis}{f}: {storage},"
            ));
            // A getter gives an integer field as `i32`, so the storage type stays internal.
            let (ty, get) = if field.ty().is_int() {
                ("i32".to_owned(), format!("i32::from(self.{f})"))
            } else {
                (storage, format!("self.{f}"))
            };
            getters.push(format!(
                "    /// `{n}` ({at}).\n    #[must_use]\n    pub fn {f}(&self) -> {ty} {{\n        \
                 {get}\n    }}"
            ));
        }
        let name = def.name();
        let constructor = self.constructor_code(def, fields)?;
        Ok(format!(
            "{doc}\n{DERIVE}\npub struct {name} {{\n{}\n}}\n\nimpl {name} {{\n{constructor}\n\n{}\n}}\n",
            decls.join("\n"),
            getters.join("\n\n")
        ))
    }
}

/// The documentation of the struct `def` of records no definition names, the first built in the
/// definition `within`.
fn anonymous_doc(def: &TypeDef, within: &str) -> String {
    let fields: Vec<String> = match def.kind() {
        TypeKind::Struct(fields) => fields.iter().map(|f| format!("`{}`", f.name())).collect(),
        TypeKind::Enum(_) | TypeKind::Union(_) | TypeKind::Seq(..) | TypeKind::BitSet(..) => {
            Vec::new()
        }
    };
    let listed = match fields.as_slice() {
        [] => String::new(),
        [one] => one.clone(),
        [init @ .., last] => format!("{} and {last}", init.join(", ")),
    };
    format!(
        "The records of the fields {listed}, which no definition names; `{within}` builds the \
         first the generator meets ({}).",
        cite(def.location())
    )
}

/// The enum `def` of unit variants, one per string.
fn enum_code(def: &TypeDef, doc: &str, values: &[String]) -> String {
    let variants: Vec<String> = values
        .iter()
        .map(|v| format!("    /// `\"{v}\"`.\n    {},", variant_name(v)))
        .collect();
    format!(
        "{doc}\n{DERIVE}\npub enum {} {{\n{}\n}}\n",
        def.name(),
        variants.join("\n")
    )
}

/// `impl From<small> for big`: each variant to the variant of the same tag.
fn from_code(small: &str, big: &str, variants: &[TypeVariant]) -> String {
    let arms: Vec<String> = variants
        .iter()
        .map(|v| {
            let fields: Vec<String> = v.fields().iter().map(|f| snake(f.name())).collect();
            let inner = fields.join(", ");
            format!(
                "            {} => {},",
                variant(small, v.tag(), &inner),
                variant(big, v.tag(), &inner)
            )
        })
        .collect();
    format!(
        "impl From<{small}> for {big} {{\n    fn from(x: {small}) -> Self {{\n        match x {{\n{}\n        }}\n    }}\n}}\n",
        arms.join("\n")
    )
}
