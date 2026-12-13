// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::types::const_value::ConstValue;
use crate::types::generated_crate::CrateItems;
use crate::utils::names::cite;
use crate::{GenError, IntRange, Printer};

/// The crate's items once `printer` has printed `step` and `init_node`: the constants (the
/// local events last), the aliases `Int` and `Set`, the types with `Message`'s `index`, the
/// functions and the helpers they call.
pub(super) fn items(
    printer: &Printer<'_>,
    local_events: Option<String>,
    index: &str,
    multiple: bool,
) -> Result<CrateItems, GenError> {
    let table = printer.table();
    let range = table.int_range();
    let int_type = int_type(range)?;
    let widest = table
        .domains()
        .values()
        .filter(|values| values.iter().all(|x| (0..64).contains(x)))
        .map(Vec::len)
        .max()
        .unwrap_or(1);
    let (set_type, set_bits) = set_type(widest);
    let mut constants = constants(printer);
    if let Some(local_events) = local_events {
        constants.push(("LOCAL_EVENT".to_owned(), local_events));
    }
    let aliases = vec![
        (
            "Int".to_owned(),
            format!(
                "/// An integer as a field stores it: the smallest signed type holding every value of the\n\
                 /// model's integer domains, {}..={}. Expressions compute in `i32`.\npub type Int = {int_type};\n",
                range.lo(),
                range.hi()
            ),
        ),
        (
            "Set".to_owned(),
            format!(
                "/// A subset of a domain of at most {set_bits} integers in `0..{set_bits}`, as a bitset.\n\
                 pub type Set = {set_type};\n"
            ),
        ),
    ];
    let mut types = table.type_items(if multiple { "pub(crate) " } else { "" })?;
    if let Some(message) = types.iter_mut().find(|t| t.name() == "Message") {
        message.add_impl("index", index);
    }
    let fns = printer.functions().to_vec();
    let mut all_code: String = types
        .iter()
        .map(|t| {
            t.def().to_owned()
                + &t.impls()
                    .iter()
                    .map(|(_, c)| c.as_str())
                    .collect::<String>()
        })
        .collect();
    all_code.extend(constants.iter().map(|(_, c)| c.clone()));
    Ok(CrateItems {
        constants,
        aliases,
        types,
        fns,
        helpers: printer.helpers(&all_code, set_bits),
        storage: (int_type.to_owned(), set_type.to_owned()),
    })
}

/// The model's integer constants, the constant operators with an integer value, and the
/// domains, by name.
fn constants(printer: &Printer<'_>) -> Vec<(String, String)> {
    let mut constants = Vec::new();
    for (name, value) in printer.consts() {
        if let ConstValue::Int(value) = value {
            let code = format!("/// The model's `{name}`.\npub const {name}: i32 = {value};\n");
            constants.push((name.clone(), code));
        }
    }
    for (name, value, at) in printer.sentinels() {
        let code = format!(
            "/// From `{name}` ({}).\npub const {name}: i32 = {value};\n",
            cite(at)
        );
        constants.push((name.clone(), code));
    }
    for (name, values) in printer.table().domains() {
        let vs: Vec<String> = values.iter().map(i64::to_string).collect();
        let code = format!(
            "/// The domain `{name}`.\npub const {name}: [i32; {}] = [{}];\n",
            values.len(),
            vs.join(", ")
        );
        constants.push((name.clone(), code));
    }
    constants
}

/// The smallest signed type holding `range`.
fn int_type(range: IntRange) -> Result<&'static str, GenError> {
    let within = |lo: i64, hi: i64| lo <= range.lo() && range.hi() <= hi;
    if within(i8::MIN.into(), i8::MAX.into()) {
        Ok("i8")
    } else if within(i16::MIN.into(), i16::MAX.into()) {
        Ok("i16")
    } else if range.fits_i32() {
        Ok("i32")
    } else {
        Err(GenError::Range {
            what: format!("integer domains {}..={}, past i32", range.lo(), range.hi()),
            location: None,
        })
    }
}

/// The smallest unsigned type with at least `bits` bits, and its bits.
fn set_type(bits: usize) -> (&'static str, u32) {
    match bits {
        0..=8 => ("u8", 8),
        9..=16 => ("u16", 16),
        17..=32 => ("u32", 32),
        _ => ("u64", 64),
    }
}
