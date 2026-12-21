// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What a TLA+ module extends and instantiates, read from its text as `scripts/tla_text.py` reads
//! it: the code between the header and the end, without comments and with every string emptied.

use std::collections::BTreeSet;

/// Whether `c` counts as a character of a word, as `\w` does.
fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// How many of `chars`, from `at` on, satisfy `test`.
fn run(chars: &[char], at: usize, test: impl Fn(char) -> bool) -> usize {
    chars
        .get(at..)
        .unwrap_or_default()
        .iter()
        .take_while(|c| test(**c))
        .count()
}

/// Where the module's header ends: the characters `\s*-{4,}[ \t]*MODULE[ \t]+\w+[ \t]*-{4,}`
/// at the start of `chars`; `None` without such a header.
fn header_end(chars: &[char]) -> Option<usize> {
    let blank = |c: char| c == ' ' || c == '\t';
    let mut at = run(chars, 0, char::is_whitespace);
    let dashes = run(chars, at, |c| c == '-');
    if dashes < 4 {
        return None;
    }
    at += dashes;
    at += run(chars, at, blank);
    let keyword: Vec<char> = "MODULE".chars().collect();
    if chars.get(at..at + keyword.len()) != Some(&keyword[..]) {
        return None;
    }
    at += keyword.len();
    let spaces = run(chars, at, blank);
    let name = run(chars, at + spaces, is_word);
    if spaces == 0 || name == 0 {
        return None;
    }
    at += spaces + name;
    at += run(chars, at, blank);
    let closing = run(chars, at, |c| c == '-');
    (closing >= 4).then_some(at + closing)
}

/// The code of the module in the file `text`: what follows the header (all of `text` without
/// one), stripped of comments and strings, up to the first line of four or more `=`.
#[must_use]
pub fn module_code(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let start = header_end(&chars).unwrap_or(0);
    let code = strip(&chars[start..]);
    let mut line_start = 0;
    for line in code.split_inclusive('\n') {
        if line.chars().take_while(|c| *c == '=').count() >= 4 {
            return code[..line_start].to_owned();
        }
        line_start += line.len();
    }
    code
}

/// `chars` with each comment, which may nest, as one space and every string as `""`. A line
/// comment ends before its line break; the line breaks of a block comment stay.
#[must_use]
pub fn strip(chars: &[char]) -> String {
    let mut out = String::new();
    let (mut depth, mut i) = (0_usize, 0_usize);
    while let Some(&c) = chars.get(i) {
        let next = chars.get(i + 1).copied();
        if c == '(' && next == Some('*') {
            out.push(' ');
            depth += 1;
            i += 2;
        } else if depth > 0 && c == '*' && next == Some(')') {
            depth -= 1;
            i += 2;
        } else if depth > 0 {
            if c == '\n' {
                out.push('\n');
            }
            i += 1;
        } else if c == '\\' && next == Some('*') {
            i += run(chars, i, |each| each != '\n');
        } else if c == '"' {
            i = string_end(chars, i + 1);
            out.push_str("\"\"");
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

/// Where the string whose text starts at `at` ends: after its closing quote, or where a line
/// break or the text ends it. A backslash takes the next character with it, but no line break.
fn string_end(chars: &[char], mut at: usize) -> usize {
    loop {
        match (chars.get(at), chars.get(at + 1)) {
            (Some('"'), _) => return at + 1,
            (Some('\\'), Some(next)) if *next != '\n' => at += 2,
            (Some('\\' | '\n') | None, _) => return at,
            (Some(_), _) => at += 1,
        }
    }
}

/// The names that follow each `keyword` of `code` that starts a word: the first after white
/// space, and with `list`, every further one after a comma.
fn following(code: &str, keyword: &str, list: bool) -> BTreeSet<String> {
    let chars: Vec<char> = code.chars().collect();
    let word: Vec<char> = keyword.chars().collect();
    let mut found = BTreeSet::new();
    let mut at = 0;
    while at + word.len() <= chars.len() {
        let starts = chars[at..at + word.len()] == word[..];
        let bounded = at == 0 || !is_word(chars[at - 1]);
        let spaces = run(&chars, at + word.len(), char::is_whitespace);
        let first = run(&chars, at + word.len() + spaces, is_word);
        if !(starts && bounded && spaces > 0 && first > 0) {
            at += 1;
            continue;
        }
        let mut end = at + word.len() + spaces;
        let _first = found.insert(chars[end..end + first].iter().collect::<String>());
        end += first;
        while list_more(&chars, list, &mut end, &mut found) {}
        at = end;
    }
    found
}

/// Takes the name after a comma at `end` into `found` and moves `end` past it, if `list` and
/// there is one; whether it took one.
fn list_more(chars: &[char], list: bool, end: &mut usize, found: &mut BTreeSet<String>) -> bool {
    if !list {
        return false;
    }
    let before = run(chars, *end, char::is_whitespace);
    if chars.get(*end + before) != Some(&',') {
        return false;
    }
    let after = run(chars, *end + before + 1, char::is_whitespace);
    let start = *end + before + 1 + after;
    let name = run(chars, start, is_word);
    if name == 0 {
        return false;
    }
    let _new = found.insert(chars[start..start + name].iter().collect::<String>());
    *end = start + name;
    true
}

/// The modules the module's `code` extends.
#[must_use]
pub fn extended(code: &str) -> BTreeSet<String> {
    following(code, "EXTENDS", true)
}

/// The modules the module's `code` instantiates.
#[must_use]
pub fn instantiated(code: &str) -> BTreeSet<String> {
    following(code, "INSTANCE", false)
}
