// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The code of a crate that computes in `i64`, from the code printed for `i32`. The two differ in
//! the names of the types alone but for a field read, `i32::from(x)`, which becomes `widen(x)`:
//! `i64` has no `From` for the widest `Int`, `u64`.

use crate::types::generated_crate::CrateItems;
use crate::utils::tidy::regex;
use crate::{FnItem, GenError, GeneratedCluster, TypeItem};

/// The helper that reads a field, by name.
const WIDEN: &str = "widen";

/// The code of [`WIDEN`]. It converts through `u128`, which is wider than every `Int`.
const WIDEN_CODE: &str = "/// `x`, as a field stores it, as expressions compute it. Every stored value lies in its domain, \
which\n/// `i64` holds, so the fallback is never taken.\nfn widen(x: Int) -> i64 {\n    \
i64::try_from(u128::from(x)).unwrap_or(i64::MAX)\n}\n";

/// The count of a set's elements as `i64` replaced for `i32`, and as Rust converts it: every `u32`
/// is an `i64`.
const COUNTED: (&str, &str) = (
    "i64::try_from(s.count_ones()).unwrap_or(i64::MAX)",
    "i64::from(s.count_ones())",
);

/// `items`, printed for `i32`, with every expression computed in `i64`.
///
/// # Errors
/// [`GenError::Unsupported`] when the specification gives the code a name `widen`.
pub(super) fn widened(items: CrateItems) -> Result<CrateItems, GenError> {
    let field = regex(r"\bi32::from\(")?;
    let suffix = regex(r"\b(\d+)_i32\b")?;
    let name = regex(r"\bi32\b")?;
    let taken = regex(r"\bwiden\b")?;
    let widen = |code: &str| -> Result<String, GenError> {
        if taken.is_match(code) {
            return Err(GenError::unsupported(
                "the name widen, which --unsigned gives a helper of the crate",
                None,
            ));
        }
        let code = field.replace_all(code, "widen(");
        let code = suffix.replace_all(&code, "${1}_i64");
        let code = name.replace_all(&code, "i64");
        Ok(code.replace(COUNTED.0, COUNTED.1))
    };
    let named = |all: Vec<(String, String)>| -> Result<Vec<(String, String)>, GenError> {
        all.into_iter()
            .map(|(item, code)| Ok((item, widen(&code)?)))
            .collect()
    };
    let types = |all: Vec<TypeItem>| -> Result<Vec<TypeItem>, GenError> {
        all.iter().map(|item| item.rewritten(widen)).collect()
    };
    let fns = |all: Vec<FnItem>| -> Result<Vec<FnItem>, GenError> {
        all.iter().map(|item| item.rewritten(widen)).collect()
    };
    let cluster = items.cluster.map(GeneratedCluster::into_parts);
    let cluster = match cluster {
        Some(mut parts) => {
            parts.types = types(parts.types)?;
            parts.state = widen(&parts.state)?;
            parts.events = named(parts.events.into_iter().collect())?.pop();
            parts.impls = named(parts.impls)?;
            Some(GeneratedCluster::new(parts))
        }
        None => None,
    };
    let mut widened = CrateItems {
        constants: named(items.constants)?,
        aliases: named(items.aliases)?,
        types: types(items.types)?,
        fns: fns(items.fns)?,
        helpers: named(items.helpers)?,
        cluster,
        ..items
    };
    if widened.texts().any(|code| code.contains("widen(")) {
        let helper = (WIDEN.to_owned(), WIDEN_CODE.to_owned());
        widened.helpers.insert(0, helper);
    }
    Ok(widened)
}
