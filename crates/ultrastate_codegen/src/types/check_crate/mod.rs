// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod check_crate_alpha;
mod check_crate_files;
mod check_crate_model;

use crate::utils::names::snake;
use crate::{GenError, GeneratedCluster, GeneratedCrate};

/// The `std` crate generated beside a core that holds a cluster: α of each of the core's types,
/// the cluster as an `ultrastate_sweep` model, step agreement with `Step`, equal successor sets
/// against `Next`, and the binary that runs them, all through `ultrastate_tla`'s oracle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckCrate<'g> {
    generated: &'g GeneratedCrate,
    cluster: &'g GeneratedCluster,
    core: String,
    config: String,
}

impl<'g> CheckCrate<'g> {
    /// The check crate of `generated`, the crate named `core`, whose oracle loads the model
    /// configuration `config`, a path from the check crate's folder.
    ///
    /// # Errors
    /// [`GenError::Unsupported`] when the crate holds no cluster.
    pub fn new(generated: &'g GeneratedCrate, core: &str, config: &str) -> Result<Self, GenError> {
        let cluster = generated.cluster().ok_or_else(|| {
            GenError::unsupported(
                format!(
                    "a check crate of {}.tla, which is not a cluster: the checks explore one",
                    generated.source_module()
                ),
                None,
            )
        })?;
        Ok(Self {
            generated,
            cluster,
            core: core.to_owned(),
            config: config.to_owned(),
        })
    }

    /// The check crate's name and folder: the core's name with `_check`.
    #[must_use]
    pub fn name(&self) -> String {
        format!("{}_check", self.core)
    }

    /// The name of the model of the cluster: the state's name with `Model`.
    #[must_use]
    pub fn model_name(&self) -> String {
        format!("{}Model", self.cluster.name())
    }

    /// The module of the model of the cluster.
    fn model_module(&self) -> String {
        snake(&self.model_name())
    }
}
