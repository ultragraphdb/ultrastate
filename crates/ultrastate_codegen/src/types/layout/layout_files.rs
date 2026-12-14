// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;

use super::Layout;
use crate::types::mod_file::ModFile;
use crate::utils::code::{calls_or_maps, uses};

/// A re-export a module makes: the child module, the name, and its visibility.
type Export = (String, String, &'static str);

impl Layout<'_> {
    /// Each file's path below `src/` and its text below the header: module doc, `mod`
    /// declarations, re-exports, the crate items it uses, and its code.
    pub(crate) fn files(&self) -> Vec<(PathBuf, String)> {
        let mods = self.modules();
        let fns = self.function_names();
        let exports = exports(&mods, &fns);
        let mut out = Vec::new();
        for m in &mods {
            let mut text = if m.path.is_empty() {
                self.generated.crate_doc()
            } else {
                format!("//! {}\n\n", m.doc)
            };
            let children = mods
                .iter()
                .filter(|c| c.path.len() == m.path.len() + 1 && c.path.starts_with(&m.path));
            for c in children {
                text.push_str(&format!(
                    "mod {};\n",
                    c.path.last().cloned().unwrap_or_default()
                ));
            }
            let mine = exports.get(&m.path).cloned().unwrap_or_default();
            let mut grouped: BTreeMap<(String, &str), Vec<String>> = BTreeMap::new();
            for (child, name, vis) in &mine {
                grouped
                    .entry((child.clone(), vis))
                    .or_default()
                    .push(name.clone());
            }
            for ((child, vis), names) in &grouped {
                text.push_str(&format!("{vis} use {child}::{{{}}};\n", names.join(", ")));
            }
            let code = m.code_without_comments();
            let mut imports: Vec<String> = mods
                .iter()
                .filter(|d| d.path != m.path)
                .flat_map(|d| d.names.iter().map(|(n, _)| n.clone()))
                .filter(|n| refers(&code, n, &fns) && !mine.iter().any(|(_, x, _)| x == n))
                .collect();
            imports.sort();
            imports.dedup();
            if !imports.is_empty() {
                text.push_str(&format!("use crate::{{{}}};\n", imports.join(", ")));
            }
            text.push('\n');
            text.push_str(&m.code);
            out.push((m.file(), text));
        }
        out
    }

    /// The names of the crate's functions and helpers.
    fn function_names(&self) -> HashSet<String> {
        let g = self.generated;
        let functions = g.functions().iter().map(|f| f.name().to_owned());
        functions
            .chain(g.helpers().iter().map(|(n, _)| n.clone()))
            .collect()
    }
}

/// Whether `code` refers to the item `name`: calls it or maps with it if `fns` holds it, a
/// function, and uses it otherwise.
fn refers(code: &str, name: &str, fns: &HashSet<String>) -> bool {
    if fns.contains(name) {
        calls_or_maps(code, name)
    } else {
        uses(code, name)
    }
}

/// The re-exports each module makes, `fns` naming the functions: a name climbs to the crate root if the crate exports it or
/// a module other than its parent uses it, else it stops at its parent.
fn exports(mods: &[ModFile], fns: &HashSet<String>) -> HashMap<Vec<String>, Vec<Export>> {
    let mut users: HashMap<String, Vec<Vec<String>>> = HashMap::new();
    for m in mods {
        let code = m.code_without_comments();
        for d in mods {
            for (name, _) in &d.names {
                if d.path != m.path && refers(&code, name, fns) {
                    users.entry(name.clone()).or_default().push(m.path.clone());
                }
            }
        }
    }
    let mut exports: HashMap<Vec<String>, Vec<Export>> = HashMap::new();
    for d in mods {
        let k = d.path.len();
        let parent = d
            .path
            .get(..k.saturating_sub(1))
            .unwrap_or_default()
            .to_vec();
        for (name, public) in &d.names {
            let user_paths = users.get(name).map(Vec::as_slice).unwrap_or_default();
            if !*public && user_paths.is_empty() {
                continue;
            }
            let to_root = *public || user_paths.iter().any(|u| *u != parent);
            let vis = if *public { "pub" } else { "pub(crate)" };
            let from = if to_root { 1 } else { k };
            for j in from..=k {
                let (Some(owner), Some(child)) = (d.path.get(..j - 1), d.path.get(j - 1)) else {
                    continue;
                };
                exports
                    .entry(owner.to_vec())
                    .or_default()
                    .push((child.clone(), name.clone(), vis));
            }
        }
    }
    exports
}
