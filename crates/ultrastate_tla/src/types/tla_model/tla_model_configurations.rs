// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::{Path, PathBuf};

use tla_tools_checker::load::{self, Library};

use crate::utils::process_guard;
use crate::{LoadError, TlaModel, TlaModule};

impl TlaModel {
    /// The models that the configurations `configs` set, in their order, all of the module at
    /// `root`, whose modules resolve from beside it or from the folders `library`. The process
    /// holds them together, and loads them again, as [`TlaModel::load`] does its one model.
    ///
    /// # Errors
    /// - [`LoadError::SecondModel`] when the process holds another model, or when two
    ///   configurations make `tla-rs` order strings differently, as other strings or model values
    ///   among their constants do;
    /// - the other errors of [`TlaModel::load`].
    pub fn load_configurations(
        root: &Path,
        library: &[PathBuf],
        configs: &[PathBuf],
    ) -> Result<Vec<Self>, LoadError> {
        let paths: Vec<&Path> = configs.iter().map(PathBuf::as_path).collect();
        let names: Vec<String> = paths
            .iter()
            .map(|path| std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf()))
            .map(|path| path.display().to_string())
            .collect();
        let mut folders = library.to_vec();
        folders.push(root.to_path_buf());
        let key = format!("{} of {}", names.join(", "), root.display());
        let files = process_guard::files_of(&paths, &folders);
        process_guard::load_once(&key, files, || {
            let mut first: Option<(&String, Vec<String>)> = None;
            let mut models = Vec::new();
            for (config, name) in paths.iter().zip(&names) {
                let order = string_order(root, library, config)?;
                match &first {
                    Some((held, known)) if *known != order => {
                        return Err(LoadError::SecondModel {
                            held: (*held).clone(),
                            requested: name.clone(),
                        });
                    }
                    Some(_) => {}
                    None => first = Some((name, order)),
                }
                let loaded = load::load(root, config, &Library::new(library))
                    .map_err(|error| LoadError::Load(error.message().to_owned()))?;
                let module = TlaModule::from_spec(loaded.spec, root);
                models.push(Self::bound(module, loaded.config, loaded.variable_order)?);
            }
            Ok(models)
        })
    }
}

/// The strings `tla-rs` orders before it checks the module at `root` under `config`, in order.
fn string_order(root: &Path, library: &[PathBuf], config: &Path) -> Result<Vec<String>, LoadError> {
    let read = |path: &Path| {
        std::fs::read_to_string(path)
            .map_err(|error| LoadError::Load(format!("{}: {error}", path.display())))
    };
    let parsed = tla_tools_parser::parse_config(&read(config)?)
        .map_err(|error| LoadError::Load(error.message))?;
    let library = Library::new(library);
    let mut loader = |name: &str| {
        let beside = std::fs::read_to_string(root.with_file_name(format!("{name}.tla"))).ok();
        beside.or_else(|| std::fs::read_to_string(library.get(name)?).ok())
    };
    tla_tools_resolve::tlc_string_order(&read(root)?, &parsed, &mut loader).map_err(LoadError::Load)
}
