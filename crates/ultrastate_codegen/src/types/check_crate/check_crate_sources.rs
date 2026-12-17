// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::CheckCrate;
use crate::utils::code::case_name;
use crate::utils::names::{snake, variant_name};
use crate::{TypeField, TypeKind};

impl CheckCrate<'_> {
    /// The files that tie the check of the arms' reads to the core: the text of each of its
    /// source files, and the fields of its `Node`.
    pub(super) fn source_files(&self) -> Vec<(String, String)> {
        vec![
            ("utils/core_files.rs".to_owned(), self.core_files()),
            ("utils/node_fields.rs".to_owned(), self.node_fields()),
        ]
    }

    /// The file of `CORE_FILES`, the source files of the core as `include_str!` reads them where
    /// Cargo compiles them from.
    fn core_files(&self) -> String {
        let core = &self.core;
        let files: Vec<String> = (self.generated.crate_files(core).iter())
            .filter(|file| file.path().extension().is_some_and(|ext| ext == "rs"))
            .filter_map(|file| file.path().to_str().map(str::to_owned))
            .filter(|path| path.starts_with("src/"))
            .collect();
        let entries: String = files
            .iter()
            .map(|path| {
                format!("    (\n        {path:?},\n        include_str!(\"../../../{core}/{path}\"),\n    ),\n")
            })
            .collect();
        format!(
            "//! The source of `{core}`, as Cargo compiles it.\n\n/// Each source file of `{core}`: its \
             path and its text.\npub(crate) const CORE_FILES: [(&str, &str); {}] = [\n{entries}];\n",
            files.len()
        )
    }

    /// The structs and variants α reads, each with its fields, as entries of `TYPE_FIELDS`.
    fn type_fields(&self) -> Vec<String> {
        let entry = |name: String, fields: &[TypeField]| {
            let names: Vec<String> = (fields.iter())
                .map(|field| format!("{:?}", snake(field.name())))
                .collect();
            format!("    ({name:?}, &[{}]),\n", names.join(", "))
        };
        let mut entries = Vec::new();
        for def in self.generated.type_defs() {
            let name = def.name();
            match def.kind() {
                TypeKind::Struct(fields) => entries.push(entry(name.to_owned(), fields)),
                TypeKind::Union(variants) => {
                    entries.push(format!("    ({name:?}, &[\"0\"]),\n"));
                    entries.extend(variants.iter().map(|variant| {
                        let case = format!("{}::{}", case_name(name), variant_name(variant.tag()));
                        entry(case, variant.fields())
                    }));
                }
                TypeKind::Enum(_) | TypeKind::Seq(..) | TypeKind::BitSet(..) => {}
            }
        }
        entries
    }

    /// How a function takes a `Node`: by value if it may fit in eight bytes, else by reference, `&`.
    pub(super) fn node_ref(&self) -> &'static str {
        if self.generated.has_small_node() {
            ""
        } else {
            "&"
        }
    }

    /// The file of the fields of `Node`: their names and their equality, by position; and of the
    /// fields of every type.
    fn node_fields(&self) -> String {
        let node = (self.generated.type_defs().iter()).find(|def| def.name() == "Node");
        let fields = match node.map(crate::TypeDef::kind) {
            Some(TypeKind::Struct(fields)) => fields.as_slice(),
            Some(
                TypeKind::Enum(_) | TypeKind::Union(_) | TypeKind::Seq(..) | TypeKind::BitSet(..),
            )
            | None => &[],
        };
        let names: String = (fields.iter())
            .map(|field| format!("    ({:?}, {:?}),\n", snake(field.name()), field.name()))
            .collect();
        let arms: String = (fields.iter().enumerate())
            .map(|(at, field)| {
                let getter = snake(field.name());
                format!("        {at} => a.{getter}() == b.{getter}(),\n")
            })
            .collect();
        let types = self.type_fields();
        format!(
            "//! The fields of `Node`, by position, and of each type α reads.\n\nuse {core}::Node;\n\n/// The name of each field \
             of `Node` in the core and in the specification, in order.\npub(crate) const NODE_FIELDS: \
             [(&str, &str); {n}] = [\n{names}];\n\n/// Each struct and \
             variant α reads, with the names of the fields it reads.\npub(crate) const TYPE_FIELDS: \
             [(&str, &[&str]); {count}] = [\n{entries}];\n\n/// Whether `a` and `b` have the same value in the \
             field at the position `field`; false past the last.\npub(crate) fn same_field(a: {by}Node, b: \
             {by}Node, field: usize) -> bool {{\n    match field {{\n{arms}        _ => false,\n    }}\n}}\n",
            core = self.core,
            by = self.node_ref(),
            n = fields.len(),
            count = types.len(),
            entries = types.concat()
        )
    }
}
