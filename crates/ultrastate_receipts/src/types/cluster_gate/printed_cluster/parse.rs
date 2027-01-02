// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Low-level parsers for Rocq-printed `Record`, `Init`, and `Module Proof.Exec` output.

use std::collections::BTreeSet;

use crate::types::core_gate::printed_core::split_top_arrows;

pub(super) fn extract_decl(output: &str, prefix: &str) -> Result<String, String> {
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

pub(super) fn parse_record_fields(decl: &str) -> Result<Vec<(String, String)>, String> {
    let Some((_, body)) = decl.split_once('{') else {
        return Err(format!("declaration is not a Record: `{decl}`"));
    };
    let Some((inner, _)) = body.rsplit_once('}') else {
        return Err(format!("unterminated Record field list: `{decl}`"));
    };
    let mut fields = Vec::new();
    for raw in inner.split(';') {
        let entry = raw.trim();
        if entry.is_empty() {
            continue;
        }
        let Some((name, ty)) = entry.split_once(" : ") else {
            return Err(format!("Record field `{entry}` has no type"));
        };
        fields.push((name.trim().to_owned(), ty.trim().to_owned()));
    }
    Ok(fields)
}

pub(super) fn extract_init_conjuncts(output: &str) -> Result<Vec<String>, String> {
    let Some(pos) = output.find("Proof.Spec.Init =") else {
        return Err("missing `Print Proof.Spec.Init.` output".to_owned());
    };
    let rest = &output[pos + "Proof.Spec.Init =".len()..];
    let end = rest
        .find("\n     :")
        .or_else(|| rest.find("\nArguments "))
        .unwrap_or(rest.len());
    let joined = rest[..end].split_whitespace().collect::<Vec<_>>().join(" ");
    let mut body = joined.as_str();
    let mut peeled = false;
    while body.trim_start().starts_with("fun ") {
        let Some((_, after)) = body.split_once("=>") else {
            return Err("Proof.Spec.Init has `fun` without `=>`".to_owned());
        };
        body = after.trim();
        peeled = true;
    }
    if !peeled {
        return Err("Proof.Spec.Init has no `=>` body".to_owned());
    }
    Ok(split_top_and(body)
        .into_iter()
        .map(strip_outer_parens)
        .map(str::to_owned)
        .collect())
}

pub(super) fn parse_member_pred(conjunct: &str, nodes_field: &str) -> Result<String, String> {
    let (binders, body) = parse_leading_forall(conjunct)?;
    let Some(var) = binders.first() else {
        return Err("Proof.Spec.Init conjunct 1 has no binder".to_owned());
    };
    let arrows = split_top_arrows(body);
    if arrows.len() < 2 || !arrows[1].contains(&format!("Proof.Spec.{nodes_field} ")) {
        return Err(format!(
            "Proof.Spec.Init conjunct 1 does not constrain `{nodes_field}`: `{conjunct}`"
        ));
    }
    Ok(rename_ident(&arrows[0], var, "q"))
}

pub(super) fn parse_history_indices(
    conjunct: &str,
    arity: usize,
    h_name: &str,
) -> Result<Vec<(String, String)>, String> {
    if arity == 0 {
        return Ok(Vec::new());
    }
    let mut cur = strip_outer_parens(conjunct);
    let mut binders = Vec::new();
    let mut domains = Vec::new();
    let mut idx = 0usize;
    while domains.len() < arity {
        if idx == binders.len() && strip_outer_parens(cur).starts_with("forall ") {
            let (new_binders, body) = parse_leading_forall(cur)?;
            binders.extend(new_binders);
            cur = strip_outer_parens(body);
        }
        let Some((head, tail)) = split_first_arrow(cur) else {
            break;
        };
        if idx >= binders.len() {
            return Err(format!(
                "Init conjunct for `{h_name}` has {} binders, expected at least {arity}",
                binders.len()
            ));
        }
        domains.push(head.to_owned());
        idx += 1;
        cur = strip_outer_parens(tail);
    }
    if domains.len() < arity {
        return Err(format!(
            "Init conjunct for `{h_name}` has {} implications, expected at least {arity}",
            domains.len()
        ));
    }
    let mut renames = Vec::new();
    let mut indices = Vec::with_capacity(arity);
    for (i, dom_raw) in domains.into_iter().enumerate() {
        let new_var = format!("q{i}");
        renames.push((binders[i].clone(), new_var.clone()));
        let mut dom = dom_raw;
        for (old, new_name) in &renames {
            dom = rename_ident(&dom, old, new_name);
        }
        indices.push((new_var, dom));
    }
    Ok(indices)
}

fn split_first_arrow(expr: &str) -> Option<(&str, &str)> {
    let mut depth = 0usize;
    let bytes = expr.as_bytes();
    let mut i = 0usize;
    while i + 1 < bytes.len() {
        match bytes[i] {
            b'(' => depth += 1,
            b')' => depth = depth.saturating_sub(1),
            b'-' if depth == 0 && bytes[i + 1] == b'>' => {
                return Some((expr[..i].trim(), expr[i + 2..].trim()));
            }
            _ => {}
        }
        i += 1;
    }
    None
}

fn parse_leading_forall(expr: &str) -> Result<(Vec<String>, &str), String> {
    let trimmed = strip_outer_parens(expr);
    let Some(after) = trimmed.strip_prefix("forall ") else {
        return Err(format!("expected `forall ...`, got `{trimmed}`"));
    };
    let Some((header, body)) = after.split_once(',') else {
        return Err(format!("`forall` missing `,`: `{trimmed}`"));
    };
    let mut binders = Vec::new();
    let mut rest = header.trim();
    while !rest.is_empty() {
        let group = if rest.starts_with('(') {
            let close = find_matching_paren(rest)
                .ok_or_else(|| format!("unclosed binder group `{rest}`"))?;
            let g = &rest[1..close];
            rest = rest[close + 1..].trim();
            g
        } else {
            let g = rest;
            rest = "";
            g
        };
        let Some((names_part, _ty)) = group.split_once(':') else {
            return Err(format!("binder group missing `:`: `{group}`"));
        };
        for name in names_part.split_whitespace() {
            binders.push(name.to_owned());
        }
    }
    Ok((binders, body.trim()))
}

fn find_matching_paren(text: &str) -> Option<usize> {
    let mut depth = 0usize;
    for (i, ch) in text.char_indices() {
        if ch == '(' {
            depth += 1;
        } else if ch == ')' {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                return Some(i);
            }
        }
    }
    None
}

pub(super) fn extract_module_exec(output: &str) -> Result<String, String> {
    let Some(pos) = output.find("Module Proof.Exec := Struct") else {
        return Err("missing `Module Proof.Exec := Struct` output".to_owned());
    };
    let rest = &output[pos..];
    let end = rest
        .rfind(" End")
        .map_or(rest.len(), |idx| idx + " End".len());
    Ok(rest[..end].to_owned())
}

pub(super) fn collect_exec_defs(block: &str) -> BTreeSet<String> {
    let mut defs = BTreeSet::new();
    for kw in [
        "Definition ",
        "Fixpoint ",
        "Parameter ",
        "Theorem ",
        "Lemma ",
        "Record ",
        "Inductive ",
    ] {
        let mut rest = block;
        while let Some(pos) = rest.find(kw) {
            let after = &rest[pos + kw.len()..];
            let name: String = after
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '\''))
                .collect();
            if !name.is_empty() {
                let _i = defs.insert(name);
            }
            rest = after;
        }
    }
    defs
}

fn split_top_and(text: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0usize;
    let mut start = 0usize;
    let bytes = text.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        match bytes[i] {
            b'(' => depth += 1,
            b')' => depth = depth.saturating_sub(1),
            b'/' if depth == 0 && bytes.get(i + 1) == Some(&b'\\') => {
                parts.push(text[start..i].trim());
                i += 2;
                start = i;
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    parts.push(text[start..].trim());
    parts
}

fn strip_outer_parens(text: &str) -> &str {
    let mut cur = text.trim();
    while cur.starts_with('(') && cur.ends_with(')') {
        if find_matching_paren(cur) == Some(cur.len() - 1) {
            cur = cur[1..cur.len() - 1].trim();
        } else {
            break;
        }
    }
    cur
}

fn rename_ident(text: &str, old: &str, new_name: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut cur = text;
    while let Some(pos) = cur.find(old) {
        let prev_ok = pos == 0
            || (!is_ident_char(cur[..pos].chars().next_back().unwrap_or(' '))
                && cur.as_bytes()[pos - 1] != b'.');
        let after = pos + old.len();
        let next_ok =
            after >= cur.len() || !is_ident_char(cur[after..].chars().next().unwrap_or(' '));
        out.push_str(&cur[..pos]);
        if prev_ok && next_ok {
            out.push_str(new_name);
        } else {
            out.push_str(old);
        }
        cur = &cur[after..];
    }
    out.push_str(cur);
    out
}

const fn is_ident_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '_' | '\'')
}
