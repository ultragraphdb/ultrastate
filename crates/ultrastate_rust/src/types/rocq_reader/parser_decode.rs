// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Helpers for `Arguments` parsing, signatures, and binary `Z` decoding in Rocq `Print` output.

use super::ast::{Arg, AstTerm, Binder};
use super::ast_items::{PrintedInductive, PrintedVariant};

const Z_POS: &str = "Corelib.Numbers.BinNums.Zpos";
const Z_NEG: &str = "Corelib.Numbers.BinNums.Zneg";
const POS_XH: &str = "Corelib.Numbers.BinNums.xH";
const POS_XO: &str = "Corelib.Numbers.BinNums.xO";
const POS_XI: &str = "Corelib.Numbers.BinNums.xI";
const I64_MAX_U128: u128 = 9_223_372_036_854_775_807;
const I64_MIN_ABS_U128: u128 = 9_223_372_036_854_775_808;

pub(super) fn split_arguments(text: &str) -> (&str, Vec<&str>) {
    let mut arg_lines = Vec::new();
    let mut cut = text.len();
    let mut offset = 0usize;
    for line in text.split('\n') {
        if line.trim_start().starts_with("Arguments ") {
            if cut == text.len() {
                cut = offset;
            }
            arg_lines.push(line.trim());
        }
        offset += line.len() + 1;
    }
    (text[..cut].trim(), arg_lines)
}

pub(super) fn apply_arguments(ind: &mut PrintedInductive, lines: &[&str]) {
    let skip_params = ind.params().len();
    let mut parsed: Vec<(String, Vec<String>)> = Vec::new();
    for line in lines {
        let Some(rest) = line.strip_prefix("Arguments ") else {
            continue;
        };
        let mut parts = rest.split_whitespace();
        let Some(ctor) = parts.next() else {
            continue;
        };
        let short = short_name(ctor).to_owned();
        let names: Vec<String> = parts
            .take_while(|raw| *raw != ":")
            .skip(skip_params)
            .map(|raw| {
                raw.split('%')
                    .next()
                    .unwrap_or("")
                    .trim_matches(|c| matches!(c, '(' | ')' | '{' | '}' | '[' | ']'))
                    .to_owned()
            })
            .collect();
        parsed.push((short, names));
    }
    let updated: Vec<PrintedVariant> = ind
        .variants()
        .iter()
        .cloned()
        .map(|mut variant| {
            if let Some((_, names)) = parsed.iter().find(|(c, _)| c == variant.name()) {
                variant.apply_arg_names(names);
            }
            variant
        })
        .collect();
    *ind = PrintedInductive::new(
        ind.name().to_owned(),
        ind.params().to_vec(),
        ind.sort().to_owned(),
        ind.is_coinductive(),
        updated,
    );
}

pub(super) fn short_name(qname: &str) -> &str {
    qname.rsplit('.').next().unwrap_or(qname)
}

pub(super) fn split_def_signature(rest: &str) -> Option<(&str, &str)> {
    let idx = rest.rfind("\n     : ")?;
    Some((rest[..idx].trim(), rest[idx + "\n     : ".len()..].trim()))
}

pub(super) fn peel_ctor_params(mut ty: AstTerm) -> Vec<Binder> {
    let mut out = Vec::new();
    while let AstTerm::Forall { binders, body } = ty {
        out.extend(binders);
        ty = *body;
    }
    out
}

pub(super) fn decode_literal(head: AstTerm, args: Vec<Arg>, explicit_implicit: bool) -> AstTerm {
    if let (AstTerm::Ident(name), [arg]) = (&head, args.as_slice()) {
        if name == Z_POS {
            if let Some(decoded) = decode_pos(arg.term()) {
                return match decoded {
                    Ok(val) if val <= I64_MAX_U128 => i64::try_from(val)
                        .map_or_else(|_| AstTerm::BigInt(val.to_string()), AstTerm::Int),
                    Ok(val) => AstTerm::BigInt(val.to_string()),
                    Err(raw) => AstTerm::BigInt(raw),
                };
            }
        } else if name == Z_NEG {
            if let Some(decoded) = decode_pos(arg.term()) {
                return match decoded {
                    Ok(I64_MIN_ABS_U128) => AstTerm::Int(i64::MIN),
                    Ok(val) if val <= I64_MAX_U128 => i64::try_from(val)
                        .ok()
                        .and_then(i64::checked_neg)
                        .map_or_else(|| AstTerm::BigInt(format!("-{val}")), AstTerm::Int),
                    Ok(val) => AstTerm::BigInt(format!("-{val}")),
                    Err(raw) => AstTerm::BigInt(format!("-{raw}")),
                };
            }
        }
    }
    AstTerm::App {
        head: Box::new(head),
        args,
        explicit_implicit,
    }
}

fn decode_pos(term: &AstTerm) -> Option<Result<u128, String>> {
    match term {
        AstTerm::Ident(name) if name == POS_XH => Some(Ok(1)),
        AstTerm::App { head, args, .. } => {
            let AstTerm::Ident(name) = head.as_ref() else {
                return None;
            };
            let [arg] = args.as_slice() else {
                return None;
            };
            let inner = decode_pos(arg.term())?;
            if name != POS_XO && name != POS_XI {
                return None;
            }
            let Ok(val) = inner else {
                return Some(Err("over_u128".to_owned()));
            };
            let doubled = val.checked_mul(2);
            let next = if name == POS_XI {
                doubled.and_then(|d| d.checked_add(1))
            } else {
                doubled
            };
            Some(next.ok_or_else(|| "over_u128".to_owned()))
        }
        AstTerm::Ident(_)
        | AstTerm::Int(_)
        | AstTerm::BigInt(_)
        | AstTerm::Bool(_)
        | AstTerm::Fun { .. }
        | AstTerm::Forall { .. }
        | AstTerm::Let { .. }
        | AstTerm::Match { .. }
        | AstTerm::Fix { .. }
        | AstTerm::Sort(_) => None,
    }
}
