// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What `rocq dep` prints.

use std::collections::{BTreeMap, BTreeSet};

/// The files each file requires directly, by the paths `rocq dep` prints: `<file>.v` to the `.v`
/// files whose compiled forms it lists. A file that it loads as text is among them.
///
/// A line is `<file>.vo <file>.glob …: <file>.v <needed>.vo …`; a space in a path has a backslash
/// before it. The warnings between the lines hold no such target.
pub(super) fn read(output: &str) -> BTreeMap<String, BTreeSet<String>> {
    let mut found = BTreeMap::new();
    for line in output.lines() {
        let words = words(line);
        let Some(colon) = words.iter().position(|word| word.ends_with(':')) else {
            continue;
        };
        let Some((own, needed)) = words[colon + 1..].split_first() else {
            continue;
        };
        let targets = own.strip_suffix(".v").map(|stem| format!("{stem}.vo"));
        if targets.as_ref() != words.first() {
            continue;
        }
        let needed = needed.iter().filter_map(|word| {
            let source = word.strip_suffix('o').unwrap_or(word);
            source.ends_with(".v").then(|| plain(source))
        });
        let _twice = found.insert(plain(own), needed.collect());
    }
    found
}

/// `path` without a leading `./`.
fn plain(path: &str) -> String {
    path.strip_prefix("./").unwrap_or(path).to_owned()
}

/// The words of `line`, split at the spaces without a backslash before them.
fn words(line: &str) -> Vec<String> {
    let mut found = vec![String::new()];
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        let last = found.len() - 1;
        match c {
            '\\' => found[last].extend(chars.next()),
            ' ' if found[last].is_empty() => {}
            ' ' => found.push(String::new()),
            _ => found[last].push(c),
        }
    }
    found.retain(|word| !word.is_empty());
    found
}
