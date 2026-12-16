// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::PathBuf;

use crate::utils::code::without_literals;

/// A module file of the multi-file layout.
pub(crate) struct ModFile {
    /// The module's path below the crate root; empty for `lib.rs`.
    pub path: Vec<String>,
    /// Whether the module has children, so its file is `<path>/mod.rs`.
    pub dir: bool,
    /// The module's documentation.
    pub doc: String,
    /// The names the file defines, each with whether the crate exports it.
    pub names: Vec<(String, bool)>,
    /// The module's items.
    pub code: String,
}

impl ModFile {
    pub(crate) fn new(
        path: &[&str],
        dir: bool,
        doc: &str,
        names: Vec<(String, bool)>,
        code: String,
    ) -> Self {
        Self {
            path: path.iter().map(|p| (*p).to_owned()).collect(),
            dir,
            doc: doc.to_owned(),
            names,
            code,
        }
    }

    /// The file's path below `src/`.
    pub(crate) fn file(&self) -> PathBuf {
        if self.path.is_empty() {
            return PathBuf::from("lib.rs");
        }
        let joined = self.path.join("/");
        PathBuf::from(if self.dir {
            format!("{joined}/mod.rs")
        } else {
            format!("{joined}.rs")
        })
    }

    /// The code without its comment lines, the text of its string literals and the names its
    /// enums declare, as the `Set` of a variant line `    Set { l: Int },`: what the module
    /// uses.
    pub(crate) fn code_without_comments(&self) -> String {
        let lines: Vec<&str> = self
            .code
            .lines()
            .filter(|l| !l.trim_start().starts_with("//"))
            .map(without_variant_name)
            .collect();
        without_literals(&lines.join("\n"))
    }
}

/// `line` without the name it declares when it opens a variant of an enum: four spaces, a name
/// in upper camel case, and `,` or ` {` to the end of the line.
fn without_variant_name(line: &str) -> &str {
    let Some(rest) = line.strip_prefix("    ") else {
        return line;
    };
    let name_len = rest
        .find(|c: char| !c.is_ascii_alphanumeric())
        .unwrap_or(rest.len());
    let (name, tail) = rest.split_at(name_len);
    let declares = name.starts_with(|c: char| c.is_ascii_uppercase()) && matches!(tail, "," | " {");
    if declares { tail } else { line }
}
