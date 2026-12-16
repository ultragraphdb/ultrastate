// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The pieces of generated code the dense index of `type_table_dense` is built from.

use ultrastate_tla::{IntDomain, TlaType};

use crate::GenError;
use crate::utils::code::paren;

/// The number of values of `tla`.
///
/// # Errors
/// [`GenError::Range`] when it exceeds `i64`.
pub(super) fn count_of(tla: &TlaType) -> Result<i64, GenError> {
    tla.cardinality()
        .and_then(|n| i64::try_from(n).ok())
        .ok_or_else(|| too_many("a type"))
}

/// Whether `domain`'s values have no gap.
pub(super) fn is_contiguous(domain: &IntDomain) -> bool {
    match (domain.lower(), domain.upper()) {
        (Some(lo), Some(hi)) => i64::try_from(domain.values().len()).ok() == Some(hi - lo + 1),
        _ => false,
    }
}

/// The position of the integer `x` among the values of `domain`.
pub(super) fn int_index(domain: &IntDomain, x: &str) -> String {
    let (lo, hi) = (domain.lower().unwrap_or(0), domain.upper().unwrap_or(0));
    if !is_contiguous(domain) {
        return format!("int_index({x}, &{})?", ints(domain.values()));
    }
    if lo == hi {
        return format!("({x} == {lo}).then_some(0)?");
    }
    // An offset may overflow outside the domain, so only a value inside it computes one.
    let offset = match lo {
        0 => format!("then_some({x})"),
        l if l < 0 => format!("then(|| {x} + {})", -l),
        l => format!("then(|| {x} - {l})"),
    };
    format!("({lo}..={hi}).contains(&{x}).{offset}?")
}

/// The storage code of the integer of `domain` at the digit `r / radix`.
pub(super) fn int_value(domain: &IntDomain, r: &str, radix: i64) -> String {
    let lo = domain.lower().unwrap_or(0);
    if is_contiguous(domain) {
        format!("digit({r}, {radix}, {}, {lo})", domain.values().len())
    } else {
        format!("int_at({r}, {radix}, &{})", ints(domain.values()))
    }
}

/// The items of `iter` folded into a number from 0, each by `step` of the number so far `acc`
/// and the item `item`; through `try_fold` when `step` may give `None`.
pub(super) fn fold(iter: &str, (acc, item): (&str, &str), step: &str) -> String {
    if step.contains('?') {
        format!("{iter}.try_fold(0_i32, |{acc}, {item}| Some({step}))?")
    } else {
        format!("{iter}.fold(0_i32, |{acc}, {item}| {step})")
    }
}

/// `code` times `radix`, as an operand.
pub(super) fn scaled(code: &str, radix: i64) -> String {
    if radix == 1 {
        paren(code)
    } else {
        format!("{} * {radix}", paren(code))
    }
}

/// The `usize` code of the digit `r / radix % count`.
pub(super) fn digit_code(r: &str, radix: i64, count: i64) -> String {
    if radix == 1 {
        format!("{} % {count}", paren(r))
    } else {
        format!("{} / {radix} % {count}", paren(r))
    }
}

/// The condition that `code` equals the Rust literal `value`.
pub(super) fn equals(code: &str, value: &str) -> String {
    match value {
        "true" => code.to_owned(),
        "false" => format!("!{code}"),
        _ => format!("{code} == {value}"),
    }
}

/// The integers of the set `element` as a Rust array literal, ascending.
///
/// # Errors
/// [`GenError::Internal`] for other elements, which the index refuses before it prints.
pub(super) fn set_values(element: &TlaType) -> Result<String, GenError> {
    match element {
        TlaType::Int(domain) => Ok(ints(domain.values())),
        TlaType::Bool(_)
        | TlaType::Enum(_)
        | TlaType::Subset(_)
        | TlaType::Function(_)
        | TlaType::Tuple(_)
        | TlaType::Record(_)
        | TlaType::Union(_)
        | TlaType::Seq(_) => Err(GenError::Internal(
            "an index over a set of other than integers".to_owned(),
        )),
    }
}

/// `values` as a Rust array literal.
pub(super) fn ints(values: &[i64]) -> String {
    let all: Vec<String> = values.iter().map(ToString::to_string).collect();
    format!("[{}]", all.join(", "))
}

/// The refusal of `what`, which has more values than `i64` counts.
pub(super) fn too_many(what: &str) -> GenError {
    GenError::Range {
        what: format!("{what} with more values than i64 counts, in an index"),
        location: None,
    }
}
