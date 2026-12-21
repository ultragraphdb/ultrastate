// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::types::const_value::ConstValue;
use crate::types::generated_crate::CrateItems;
use crate::utils::names::cite;
use crate::{GenError, GeneratedCluster, IntRange, Printer};

/// The aliases `Int`, the type `int_type` holding `range`, and `Set`, the type `set_type` of
/// `set_bits` bits.
fn aliases(
    range: IntRange,
    int_type: &str,
    (set_type, set_bits): (&str, u32),
) -> Vec<(String, String)> {
    vec![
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
                "/// A set of integers in `0..{set_bits}` as a bitset: bit `x` holds the value `x`.\n\
                 pub type Set = {set_type};\n"
            ),
        ),
    ]
}

/// The crate's items once `printer` has printed `step` and `init_node`: the constants (the
/// local events last), the aliases `Int` and `Set`, the types before the `first_type`th with
/// `Message`'s `index`, the functions and the helpers they and `cluster` call. The cluster is
/// left out.
pub(super) fn items(
    printer: &Printer<'_>,
    (local_events, index): (Option<String>, Option<&str>),
    multiple: bool,
    (first_type, cluster): (usize, Option<&GeneratedCluster>),
) -> Result<CrateItems, GenError> {
    let table = printer.table();
    let range = table.int_range();
    let int_type = int_type(range)?;
    // Bit `x` holds the value `x`, so `Set` needs a bit for every value up to the greatest.
    let positions = table
        .set_values()
        .map_or(1, |values| values.hi().saturating_add(1));
    let (set_type, set_bits) = set_type(positions);
    let mut constants = constants(printer)?;
    if let Some(local_events) = local_events {
        claim(
            &mut constants,
            "LOCAL_EVENT",
            "the definition LocalEvent",
            local_events,
        )?;
    }
    let constants: Vec<(String, String)> =
        constants.into_iter().map(|(n, (_, c))| (n, c)).collect();
    let aliases = aliases(range, int_type, (set_type, set_bits));
    let mut types = table.type_items(if multiple { "pub(crate) " } else { "" })?;
    types.truncate(first_type);
    if let Some(index) = index
        && let Some(message) = types.iter_mut().find(|t| t.name() == "Message")
    {
        message.add_impl("index", index);
    }
    for union in table.set_unions() {
        if (union != "Message" || index.is_none())
            && let Some(item) = types.iter_mut().find(|t| t.name() == union)
        {
            item.add_impl("index", &table.index_impl(&union)?);
        }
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
    if let Some(cluster) = cluster {
        all_code.push_str(&cluster_code(cluster));
    }
    Ok(CrateItems {
        constants,
        aliases,
        types,
        fns,
        helpers: printer.helpers(&all_code, set_bits),
        storage: (int_type.to_owned(), set_type.to_owned()),
        values: (range, table.set_values(), table.domains().clone()),
        cluster: None,
        omitted: Vec::new(),
        defs: printer.table().defs().to_vec(),
        small_node: printer.table().node_may_be_small(),
    })
}

/// Every item of `cluster`.
fn cluster_code(cluster: &GeneratedCluster) -> String {
    let types = cluster
        .types()
        .iter()
        .flat_map(|t| std::iter::once(t.def()).chain(t.impls().iter().map(|(_, c)| c.as_str())));
    let impls = cluster.impls().iter().map(|(_, c)| c.as_str());
    let mut code: String = types.chain(impls).collect();
    code.push_str(cluster.state());
    if let Some((_, events)) = cluster.events() {
        code.push_str(events);
    }
    code
}

/// The crate's constants by Rust name, each with what it comes from and its code.
type Constants = Vec<(String, (String, String))>;

/// The model's integer constants, the constant operators with an integer value, and the
/// domains, by name, each citing where the specification declares or defines it.
///
/// # Errors
/// [`GenError::Unsupported`] when two of them print as the same name.
fn constants(printer: &Printer<'_>) -> Result<Constants, GenError> {
    let mut constants = Vec::new();
    for c in printer.consts() {
        if let ConstValue::Int(value) = c.value {
            let (name, at) = (&c.name, cite(&c.at));
            let code = format!(
                "/// The model's `{}` ({at}).\npub const {name}: i32 = {value};\n",
                c.tla
            );
            claim(
                &mut constants,
                name,
                &format!("the constant {}", c.tla),
                code,
            )?;
        }
    }
    for c in printer.sentinels() {
        if let ConstValue::Int(value) = c.value {
            let (name, at) = (&c.name, cite(&c.at));
            let code = format!(
                "/// From `{}` ({at}).\npub const {name}: i32 = {value};\n",
                c.tla
            );
            claim(
                &mut constants,
                name,
                &format!("the definition {}", c.tla),
                code,
            )?;
        }
    }
    let table = printer.table();
    for (name, values) in table.domains() {
        let source = table
            .domain_source(name)
            .ok_or_else(|| GenError::Internal(format!("the domain {name} without a source")))?;
        let doc = match &source.owner {
            Some(owner) => format!("The values of `{owner}` ({})", cite(&source.at)),
            None => format!("The values of the set at {}", cite(&source.at)),
        };
        let code = if let Some((lo, hi)) = table.wide_span(name) {
            format!("/// {doc}.\npub const {name}: core::ops::RangeInclusive<i32> = {lo}..={hi};\n")
        } else {
            let vs: Vec<String> = values.iter().map(|value| value.to_string()).collect();
            format!(
                "/// {doc}.\npub const {name}: [i32; {}] = [{}];\n",
                values.count(),
                vs.join(", ")
            )
        };
        claim(&mut constants, name, &source.describe(), code)?;
    }
    Ok(constants)
}

/// Adds the constant `name`, from `owner`, with `code` to `constants`.
///
/// # Errors
/// [`GenError::Unsupported`] when another constant of that name comes from elsewhere.
fn claim(constants: &mut Constants, name: &str, owner: &str, code: String) -> Result<(), GenError> {
    if let Some((_, (known, _))) = constants.iter().find(|(n, _)| n == name) {
        return Err(GenError::unsupported(
            format!("{known} and {owner}, which both print as the constant {name}"),
            None,
        ));
    }
    constants.push((name.to_owned(), (owner.to_owned(), code)));
    Ok(())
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
fn set_type(bits: i64) -> (&'static str, u32) {
    match bits {
        i64::MIN..=8 => ("u8", 8),
        9..=16 => ("u16", 16),
        17..=32 => ("u32", 32),
        _ => ("u64", 64),
    }
}

#[cfg(test)]
#[path = "../../../tests/types/generator/generator_items_tests.rs"]
mod generator_items_tests;
