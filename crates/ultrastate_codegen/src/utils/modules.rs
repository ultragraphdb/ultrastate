// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The files of a specification's modules, where the loader finds them.

use std::path::{Path, PathBuf};

use ultrastate_tla::TlaModel;

/// The file of the module `name` of the specification whose root module is `root`: beside the
/// root module, or in that folder's `lib/`, the folders `ultrastate_tla` resolves modules from.
pub(crate) fn module_file(root: &Path, name: &str) -> Option<PathBuf> {
    let folder = root.parent().map_or_else(PathBuf::new, Path::to_path_buf);
    let file = format!("{name}.tla");
    [folder.join(&file), folder.join("lib").join(&file)]
        .into_iter()
        .find(|path| path.is_file())
}

/// The file of every module of `model` outside `tla-rs`'s standard modules: the root module and
/// every module it extends or instantiates.
pub(crate) fn module_files(model: &TlaModel) -> Vec<PathBuf> {
    let module = model.module();
    module
        .spec()
        .modules
        .iter()
        .filter(|info| !info.is_standard)
        .filter_map(|info| module_file(module.root(), info.name.as_str()))
        .collect()
}
