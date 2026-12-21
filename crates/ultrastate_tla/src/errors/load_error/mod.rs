// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod load_error_display;

/// Why a specification or model could not be loaded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoadError {
    /// `tla-rs` could not read, parse or resolve the module or its configuration: its message.
    Load(String),
    /// The configuration does not bind the constants as `tla-rs` requires: its message.
    Bind(String),
    /// The file `config.path` that names the specification's folders cannot be used: which file,
    /// and why.
    Paths(String),
    /// The sizes of a core cannot be used.
    Sizes {
        /// The file that gives them.
        file: String,
        /// Why.
        message: String,
    },
    /// The process already holds another model: `tla-rs` orders strings for the whole process.
    SecondModel {
        /// The configuration of the model the process holds.
        held: String,
        /// The configuration of the model that was refused.
        requested: String,
    },
    /// The process holds the model of this configuration, and the configuration or a module
    /// beside it has changed since it loaded: a reload could order strings differently.
    Changed(String),
}
