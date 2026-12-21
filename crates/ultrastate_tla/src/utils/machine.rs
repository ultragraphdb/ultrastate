// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The module that makes a single state machine a model: its state is one node.

use std::path::{Path, PathBuf};

use tla_tools_checker::load::Library;
use tla_tools_parser::ModelConfig;
use tla_tools_resolve::Spec;
use tla_tools_value::Symbol;

use crate::LoadError;

/// The definitions the module adds to the machine's, in the order it writes them.
const DEFINITIONS: [&str; 3] = ["TypeOK", "Init", "Next"];

/// A machine's model as `tla-rs` reads it: the specification, the configuration and TLC's order
/// of the variables.
pub(crate) type Machine = (Spec, ModelConfig, Option<Vec<String>>);

/// The text of the module `<root>Machine`, which extends the module `root`.
fn wrapper(root: &str) -> String {
    format!(
        "---- MODULE {root}Machine ----\nEXTENDS {root}\nVARIABLE node\nTypeOK == node \\in Node\n\
         Init == node = InitNode\nNext == \\E e \\in Event : node' = Step(node, e).node\n====\n"
    )
}

/// The machine's model of the module at `root` under the configuration `config_file`: the module
/// [`wrapper`] writes, which no file holds, checked from `Init` by `Next` with the invariant
/// `TypeOK`. Modules resolve from beside `root`, then from the folders `library`.
///
/// # Errors
/// [`LoadError::Load`] when `tla-rs` cannot read, parse or resolve a module or the
/// configuration, and when the configuration names a behaviour, which the machine's model fixes.
pub(crate) fn load(
    root: &Path,
    config_file: &Path,
    library: &[PathBuf],
) -> Result<Machine, LoadError> {
    let text = std::fs::read_to_string(config_file)
        .map_err(|error| LoadError::Load(format!("{}: {error}", config_file.display())))?;
    let mut config =
        tla_tools_parser::parse_config(&text).map_err(|error| LoadError::Load(error.message))?;
    if config.init.is_some() || config.next.is_some() || config.specification.is_some() {
        return Err(LoadError::Load(
            "the configuration names INIT, NEXT or SPECIFICATION, which a single state machine \
             does not have: its model starts at InitNode and applies Step"
                .to_owned(),
        ));
    }
    let root_name = root.file_stem().unwrap_or_default().to_string_lossy();
    let source = wrapper(&root_name);
    let library = Library::new(library);
    let mut loader = |name: &str| {
        let beside = std::fs::read_to_string(root.with_file_name(format!("{name}.tla")));
        beside
            .or_else(|error| match library.get(name) {
                Some(path) => std::fs::read_to_string(path),
                None => Err(error),
            })
            .ok()
    };
    // As `tla-rs` reads a model: the order of its strings is set before a value is built.
    if let Ok(order) = tla_tools_resolve::tlc_string_order(&source, &config, &mut loader) {
        tla_tools_eval::value::set_order(order.iter().map(String::as_str));
    }
    let variable_order = tla_tools_resolve::tlc_variable_order(&source, &mut loader).ok();
    let analysis = tla_tools_resolve::analyze(&source, &mut loader);
    let error = analysis.errors().next().map(ToString::to_string);
    let spec = analysis
        .spec
        .ok_or_else(|| LoadError::Load(error.unwrap_or_default()))?;
    let [invariant, init, next] = DEFINITIONS.map(Symbol::intern);
    config.invariants.push(invariant);
    (config.init, config.next) = (Some(init), Some(next));
    Ok((spec, config, variable_order))
}
