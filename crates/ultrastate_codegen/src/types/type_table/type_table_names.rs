// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The names of a union's private methods, which no constructor takes, and of the locals a
//! type's methods bind its fields to, which hide nothing the methods name.

use std::collections::BTreeSet;

use crate::types::index_names::IndexNames;
use crate::utils::code::{constructor_name, free_name};
use crate::utils::helpers::helpers;
use crate::utils::names::{snake, variant_name};
use crate::{TypeField, TypeTable, TypeVariant};

/// The public methods of a union besides its constructors.
const METHODS: [&str; 3] = ["case", "index", "from_index"];

/// The local a checked constructor binds besides its parameters.
const CHECKED: &str = "valid";

impl TypeTable {
    /// The function that narrows a value of the union `big` to the union `small`, a private
    /// one of `small`: `of_<big>`, or the first free name after it when a constructor of
    /// `small` takes that.
    pub(crate) fn narrowing_name(&self, small: &str, big: &str) -> String {
        let variants = self.union_variants(small).unwrap_or_default();
        free_name(&format!("of_{}", snake(big)), &mut public_names(variants))
    }
}

/// The names of the private methods of the index of the union of `variants`.
pub(super) fn index_names(variants: &[TypeVariant]) -> IndexNames {
    let mut taken = public_names(variants);
    let decode = free_name("at_index", &mut taken);
    let per_variant = variants
        .iter()
        .map(|v| {
            let tag = snake(&variant_name(v.tag()));
            (
                free_name(&format!("index_{tag}"), &mut taken),
                free_name(&format!("at_{tag}"), &mut taken),
            )
        })
        .collect();
    IndexNames {
        decode,
        per_variant,
    }
}

/// The local each of `fields` binds, in their order: the field's name, or the first free name
/// after it when it is a helper's, the local of a checked constructor, or one a closure over the
/// items of a field may bind.
pub(super) fn locals(fields: &[TypeField]) -> Vec<String> {
    let all = helpers(0);
    let hides = |name: &str| {
        name == CHECKED || is_numbered(name) || all.iter().any(|(helper, _)| *helper == name)
    };
    let names: Vec<String> = fields.iter().map(|f| snake(f.name())).collect();
    let mut taken: BTreeSet<String> = names.iter().cloned().collect();
    taken.extend(all.iter().map(|(helper, _)| (*helper).to_owned()));
    names
        .into_iter()
        .map(|name| {
            if hides(&name) {
                free_name(&name, &mut taken)
            } else {
                name
            }
        })
        .collect()
}

/// Whether `name` is one a closure over the items of a field binds: `acc0`, `item1`.
fn is_numbered(name: &str) -> bool {
    ["acc", "item"]
        .iter()
        .filter_map(|stem| name.strip_prefix(stem))
        .any(|rest| !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit()))
}

/// The names of the public methods of the union of `variants`.
fn public_names(variants: &[TypeVariant]) -> BTreeSet<String> {
    METHODS
        .iter()
        .map(|name| (*name).to_owned())
        .chain(variants.iter().map(|v| constructor_name(v.tag())))
        .collect()
}
