// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Comment- and string-aware extraction of `Lemma states_agree` counts from `States_<k>.v`.

/// Parses `Lemma states_agree : compare' cases' = Agree <n> <s>.` after stripping nested comments
/// and string literals.
pub(super) fn parse_agree_counts(src: &str, fname: &str) -> Result<(u64, u64), String> {
    let toks = tokenize_coq(src);
    for i in 0..toks.len().saturating_sub(9) {
        if toks[i] == "Lemma"
            && toks[i + 1] == "states_agree"
            && toks[i + 2] == ":"
            && toks[i + 3] == "compare'"
            && toks[i + 4] == "cases'"
            && toks[i + 5] == "="
            && toks[i + 6] == "Agree"
            && toks[i + 9] == "."
        {
            let states = parse_num(&toks[i + 7], "Agree states")?;
            let steps = parse_num(&toks[i + 8], "Agree steps")?;
            return Ok((states, steps));
        }
    }
    Err(format!(
        "{fname} is missing `Lemma states_agree : compare' cases' = Agree <states> <steps>.`"
    ))
}

fn tokenize_coq(src: &str) -> Vec<String> {
    let mut out = Vec::new();
    let bytes = src.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'(' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            i = skip_coq_comment(bytes, i + 2);
            continue;
        }
        let b = bytes[i];
        if b == b'"' {
            i = skip_coq_string(bytes, i + 1);
            continue;
        }
        if b.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if matches!(b, b'(' | b')' | b'.' | b':') {
            out.push(String::from(char::from(b)));
            i += 1;
            continue;
        }
        let start = i;
        while i < bytes.len()
            && !bytes[i].is_ascii_whitespace()
            && !matches!(bytes[i], b'(' | b')' | b'.' | b':' | b'"')
        {
            i += 1;
        }
        out.push(src[start..i].to_owned());
    }
    out
}

fn skip_coq_comment(bytes: &[u8], mut i: usize) -> usize {
    let mut depth = 1usize;
    while i < bytes.len() && depth > 0 {
        if bytes[i] == b'(' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            depth += 1;
            i += 2;
        } else if bytes[i] == b'*' && i + 1 < bytes.len() && bytes[i + 1] == b')' {
            depth -= 1;
            i += 2;
        } else if bytes[i] == b'"' {
            i = skip_coq_string(bytes, i + 1);
        } else {
            i += 1;
        }
    }
    i
}

fn skip_coq_string(bytes: &[u8], mut i: usize) -> usize {
    while i < bytes.len() {
        if bytes[i] == b'"' {
            if bytes.get(i + 1) == Some(&b'"') {
                i += 2;
                continue;
            }
            return i + 1;
        }
        i += 1;
    }
    i
}

pub(super) fn parse_num(raw: &str, label: &str) -> Result<u64, String> {
    raw.parse::<u64>()
        .map_err(|_| format!("invalid {label} `{raw}`"))
}
