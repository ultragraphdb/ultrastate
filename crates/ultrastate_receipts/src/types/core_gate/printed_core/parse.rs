// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Parsers for Rocq's printed `Proof.Spec` output.

use std::collections::{BTreeMap, BTreeSet};

use super::{CoreField, CoreFieldKind, CoreVariant, PrintedCoreSpec};

/// Parses the output of `spec_print_probe` into a [`PrintedCoreSpec`].
pub(crate) fn parse_spec_print(output: &str) -> Result<PrintedCoreSpec, String> {
    let node_decl = extract_decl(output, "Record Node ")?;
    let event_decl = extract_decl(output, "Inductive Event ")?;
    let out_decl = extract_decl(output, "Record NodeOut ")?;
    let module_block = extract_module_block(output)?;
    let defs = module_definitions(&module_block);
    if !defs.contains("Assumptions") {
        return Err("Proof.Spec defines no `Assumptions`".to_owned());
    }
    let has_node_eq = defs.contains("NodeEq");
    let is_cluster =
        defs.contains("LocalEventOK") && defs.contains("MessageOK") && defs.contains("of_message");
    if !is_cluster && !defs.contains("EventOK") {
        return Err(
            "Proof.Spec defines neither `EventOK` nor (`LocalEventOK`, `MessageOK`, `of_message`)"
                .to_owned(),
        );
    }
    let node_fields = parse_node_fields(&node_decl)?;
    let event_variants = parse_event_variants(&event_decl)?;
    let out_elem_type = parse_out_elem_type(&out_decl)?;
    let init_takes_param = parse_init_arity(output)?;
    let assumptions_unfolds = extract_assumption_unfolds(output, &defs);
    Ok(PrintedCoreSpec::new(
        node_fields,
        event_variants,
        out_elem_type,
        is_cluster,
        has_node_eq,
        init_takes_param,
        assumptions_unfolds,
    ))
}

/// Parses the output of `of_message_print_probe` into `EventVariant -> MessageConstructor`.
pub(crate) fn parse_of_message(output: &str) -> Result<BTreeMap<String, String>, String> {
    let Some(start) = output.find("match ") else {
        return Err("Proof.Spec.of_message is not a `match` expression".to_owned());
    };
    let rest = &output[start..];
    let Some(end) = find_end_keyword(rest) else {
        return Err("Proof.Spec.of_message match has no `end`".to_owned());
    };
    let body = &rest[..end];
    let Some((_, raw_branches)) = body.split_once(" with") else {
        return Err("Proof.Spec.of_message match has no `with`".to_owned());
    };
    let trimmed = raw_branches.trim().trim_start_matches('|');
    let mut map = BTreeMap::new();
    for raw in trimmed.split('|') {
        let Some((lhs, rhs)) = raw.split_once("=>") else {
            continue;
        };
        let Some(msg_ctor) = lhs
            .split_whitespace()
            .next()
            .map(strip_parens)
            .map(strip_spec_prefix)
        else {
            return Err("Proof.Spec.of_message branch has empty pattern".to_owned());
        };
        let Some(ev_ctor) = rhs
            .split_whitespace()
            .next()
            .map(strip_parens)
            .map(strip_spec_prefix)
        else {
            return Err("Proof.Spec.of_message branch has empty body".to_owned());
        };
        if map
            .insert(ev_ctor.to_owned(), msg_ctor.to_owned())
            .is_some()
        {
            return Err(format!(
                "Proof.Spec.of_message maps two messages to event `{ev_ctor}`"
            ));
        }
    }
    if map.is_empty() {
        return Err("Proof.Spec.of_message has no branches".to_owned());
    }
    Ok(map)
}

fn find_end_keyword(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut scan = text;
    while let Some(pos) = scan.rfind("end") {
        let prev_ok = pos == 0
            || (!bytes[pos - 1].is_ascii_alphanumeric()
                && bytes[pos - 1] != b'_'
                && bytes[pos - 1] != b'\'');
        let after = pos + 3;
        let next_ok = bytes
            .get(after)
            .is_none_or(|b| !b.is_ascii_alphanumeric() && *b != b'_' && *b != b'\'');
        if prev_ok && next_ok {
            return Some(pos);
        }
        scan = &text[..pos];
    }
    None
}

fn strip_parens(token: &str) -> &str {
    token.trim_matches(|c| c == '(' || c == ')')
}

/// Splits `ty` at top-level `->` arrows outside parentheses.
pub(crate) fn split_top_arrows(ty: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut depth = 0usize;
    let mut start = 0usize;
    let bytes = ty.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'(' => depth += 1,
            b')' => depth = depth.saturating_sub(1),
            b'-' if depth == 0 && bytes.get(i + 1) == Some(&b'>') => {
                parts.push(ty[start..i].trim().to_owned());
                i += 2;
                start = i;
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    parts.push(ty[start..].trim().to_owned());
    parts
}

fn extract_decl(output: &str, prefix: &str) -> Result<String, String> {
    let mut collecting = false;
    let mut buf = String::new();
    for line in output.lines() {
        let trimmed = line.trim();
        if !collecting {
            if trimmed.starts_with(prefix) {
                collecting = true;
            } else {
                continue;
            }
        }
        if !buf.is_empty() {
            buf.push(' ');
        }
        buf.push_str(trimmed);
        if trimmed.ends_with('.') {
            return Ok(buf);
        }
    }
    Err(format!("missing declaration `{prefix}...`"))
}

fn extract_module_block(output: &str) -> Result<String, String> {
    let mut collecting = false;
    let mut buf = String::new();
    for line in output.lines() {
        let trimmed = line.trim();
        if !collecting {
            if trimmed.starts_with("Module Proof.Spec := Struct") {
                collecting = true;
            } else {
                continue;
            }
        }
        if !buf.is_empty() {
            buf.push(' ');
        }
        buf.push_str(trimmed);
        if trimmed == "End" || trimmed.ends_with(" End") {
            return Ok(buf);
        }
    }
    if collecting {
        Ok(buf)
    } else {
        Err("missing `Module Proof.Spec := Struct` output".to_owned())
    }
}

fn module_definitions(block: &str) -> BTreeSet<String> {
    let mut defs = BTreeSet::new();
    for keyword in ["Definition ", "Fixpoint ", "Inductive "] {
        let mut rest = block;
        while let Some(pos) = rest.find(keyword) {
            let after = &rest[pos + keyword.len()..];
            let name: String = after
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '\'')
                .collect();
            if !name.is_empty() {
                let _ins = defs.insert(name);
            }
            rest = after;
        }
    }
    defs
}

fn parse_node_fields(decl: &str) -> Result<Vec<CoreField>, String> {
    let Some((_, body)) = decl.split_once('{') else {
        return Err("Proof.Spec.Node is not a Record with fields".to_owned());
    };
    let Some((inner, _)) = body.rsplit_once('}') else {
        return Err("Proof.Spec.Node has unterminated field list".to_owned());
    };
    let mut fields = Vec::new();
    for raw in inner.split(';') {
        let entry = raw.trim();
        if entry.is_empty() {
            continue;
        }
        let Some((name, ty)) = entry.split_once(" : ") else {
            return Err(format!("Proof.Spec.Node field `{entry}` has no type"));
        };
        let name = name.trim();
        let ty = ty.trim();
        let parts = split_top_arrows(ty);
        let kind = match parts.as_slice() {
            [_] => CoreFieldKind::Plain,
            [_, _] => CoreFieldKind::Fun1,
            [_, _, cod] if cod == "Corelib.Init.Datatypes.bool" => CoreFieldKind::Set2D,
            _ => {
                return Err(format!(
                    "Proof.Spec.Node field `{name}` has unsupported type `{ty}`"
                ));
            }
        };
        fields.push(CoreField::new(name.to_owned(), kind));
    }
    if fields.is_empty() {
        return Err("Proof.Spec.Node has no fields".to_owned());
    }
    Ok(fields)
}

fn parse_event_variants(decl: &str) -> Result<Vec<CoreVariant>, String> {
    let Some((_, after_eq)) = decl.split_once(":=") else {
        return Err("Proof.Spec.Event has no constructor list".to_owned());
    };
    let body = after_eq.trim().trim_end_matches('.');
    let mut variants = Vec::new();
    for raw in body.split('|') {
        let entry = raw.trim();
        if entry.is_empty() {
            continue;
        }
        let Some((name, ty)) = entry.split_once(" : ") else {
            return Err(format!("Proof.Spec.Event variant `{entry}` has no type"));
        };
        let parts = split_top_arrows(ty.trim());
        let Some((ret, params)) = parts.split_last() else {
            return Err(format!("Proof.Spec.Event variant `{name}` has empty type"));
        };
        if ret != "Proof.Spec.Event" {
            return Err(format!(
                "Proof.Spec.Event variant `{name}` returns `{ret}` instead of `Proof.Spec.Event`"
            ));
        }
        variants.push(CoreVariant::new(name.trim().to_owned(), params.to_vec()));
    }
    if variants.is_empty() {
        return Err("Proof.Spec.Event has no variants".to_owned());
    }
    Ok(variants)
}

fn parse_out_elem_type(decl: &str) -> Result<String, String> {
    let Some((_, body)) = decl.split_once('{') else {
        return Err("Proof.Spec.NodeOut is not a Record".to_owned());
    };
    let Some((inner, _)) = body.rsplit_once('}') else {
        return Err("Proof.Spec.NodeOut has unterminated field list".to_owned());
    };
    for raw in inner.split(';') {
        let entry = raw.trim();
        if let Some(ty) = entry.strip_prefix("out : ") {
            let trimmed = ty.trim();
            if let Some(elem) = trimmed.strip_prefix("Corelib.Init.Datatypes.list ") {
                let short = strip_spec_prefix(elem.trim());
                if !short.is_empty() {
                    return Ok(short.to_owned());
                }
            }
            return Err(format!(
                "Proof.Spec.NodeOut.out has unsupported type `{trimmed}`"
            ));
        }
    }
    Err("Proof.Spec.NodeOut is missing field `out`".to_owned())
}

fn parse_init_arity(output: &str) -> Result<bool, String> {
    let mut saw_init = false;
    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed == "Proof.Spec.InitNode" {
            saw_init = true;
            continue;
        }
        if saw_init {
            let Some(ty) = trimmed.strip_prefix(": ") else {
                continue;
            };
            return match ty.trim() {
                "Proof.Spec.Node" => Ok(false),
                "Corelib.Numbers.BinNums.Z -> Proof.Spec.Node" => Ok(true),
                other => Err(format!(
                    "Proof.Spec.InitNode has unsupported type `{other}`"
                )),
            };
        }
    }
    Err("missing `Check Proof.Spec.InitNode.` output".to_owned())
}

fn extract_assumption_unfolds(output: &str, defs: &BTreeSet<String>) -> Vec<String> {
    let Some(pos) = output.find("Assumptions =") else {
        return Vec::new();
    };
    let rest = &output[pos..];
    let end = rest.find("\n\n").unwrap_or(rest.len());
    let block = &rest[..end];
    let mut seen = BTreeSet::new();
    let mut unfolds = Vec::new();
    let mut scan = block;
    while let Some(idx) = scan.find("Proof.Spec.") {
        let after = &scan[idx + "Proof.Spec.".len()..];
        let name: String = after
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '\'')
            .collect();
        if !name.is_empty()
            && name != "Assumptions"
            && name != "Constants"
            && defs.contains(&name)
            && seen.insert(name.clone())
        {
            unfolds.push(format!("Proof.Spec.{name}"));
        }
        scan = after;
    }
    unfolds
}

fn strip_spec_prefix(name: &str) -> &str {
    name.strip_prefix("Proof.Spec.").unwrap_or(name)
}
