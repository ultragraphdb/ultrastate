// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

/// The modules of the library that a file imports only where it uses them, each with its names.
/// No name of a specification is one of these.
const ON_USE: &[(&str, &[&str])] = &[
    ("Sequences", &["len", "elt", "nilb", "d_nil", "d_nil_left"]),
    ("Tables", &["tabulate", "look", "is_table"]),
];

/// The beginning of the line that imports the library.
const IMPORT: &str = "From UltraState Require Import ";

/// Whether the name `name` occurs in `text`.
pub(crate) fn uses(text: &str, name: &str) -> bool {
    text.split(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != '\'')
        .any(|word| word == name)
}

/// `text`, a Rocq file, with the modules of the library whose names it uses added to those that
/// it imports.
pub(crate) fn with_library(text: String) -> String {
    let used = ON_USE.iter();
    let used = used.filter(|(_, names)| names.iter().any(|name| uses(&text, name)));
    let modules: String = used.map(|(module, _)| format!(" {module}")).collect();
    let line = text.find(IMPORT);
    let end = line.and_then(|line| Some(line + text.get(line..)?.find(".\n")?));
    let mut text = text;
    if let Some(end) = end {
        text.insert_str(end, &modules);
    }
    text
}
