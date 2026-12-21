// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod check_crate_alpha;
mod check_crate_combine;
mod check_crate_decode;
mod check_crate_decode_root;
mod check_crate_files;
mod check_crate_in_place;
mod check_crate_machine;
mod check_crate_model;
mod check_crate_root;
mod check_crate_sizes;
mod check_crate_sources;
mod check_crate_structs;
mod check_crate_values;
mod check_crate_values_root;

use std::borrow::Cow;
use std::collections::BTreeMap;

use ultrastate_tla::{NodeTypes, ObligationSettings, Replacement, TlaModel, TlaType};

use self::check_crate_machine::machine;
use crate::utils::names::snake;
use crate::{GenError, GeneratedCluster, GeneratedCrate};

/// The `std` crate generated beside a core that holds a cluster: α of each of the core's types
/// and its inverse, every value of each type it can enumerate, the cluster as an
/// `ultrastate_sweep` model, the check of α on its own, step agreement with `Step` on the pairs
/// the exploration applies and on those the obligations admit, equal successor sets against
/// `Next`, and the binary that runs them, all through `ultrastate_tla`'s oracle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckCrate<'g> {
    generated: &'g GeneratedCrate,
    /// The core's cluster, or the machine as a cluster of one node.
    cluster: Cow<'g, GeneratedCluster>,
    core: String,
    config: String,
    tla_types: BTreeMap<String, TlaType>,
    budget: u64,
    /// The definitions the configuration replaces, but the core's `NodeOut`.
    replacements: Vec<Replacement>,
    /// Whether the specification's text gives the outbox's capacity.
    capacity_written: bool,
}

impl<'g> CheckCrate<'g> {
    /// The check crate of `generated`, generated from `model` as the crate named `core`, whose
    /// oracle loads the model configuration named `config`, from the folder `SpecPaths` gives.
    ///
    /// # Errors
    /// [`GenError::Subset`] when the model's types cannot be read. For a crate without a cluster,
    /// which is a single state machine, [`GenError::Unsupported`] when `InitNode` takes a parameter
    /// or the check crate cannot build every value of `Event`.
    pub fn new(
        generated: &'g GeneratedCrate,
        model: &TlaModel,
        core: &str,
        config: &str,
    ) -> Result<Self, GenError> {
        let cluster = match generated.cluster() {
            Some(cluster) => Cow::Borrowed(cluster),
            None => Cow::Owned(machine(generated, model)?),
        };
        // The TLA+ type of each type a definition of the model names: what enumerating its
        // values rests on. The core's `NodeOut` is the one the specification writes, so where
        // the configuration replaces it, its values are counted from the Rust type. The core
        // follows every other replacement, as the type does.
        let tla_types = generated
            .type_defs()
            .iter()
            .filter(|def| def.name() != "NodeOut" || !model.overrides(def.name()))
            .filter_map(|def| Some((def.name().to_owned(), model.type_of(def.name()).ok()?)))
            .collect();
        let replacements = model.replacements(cluster.claims());
        let check = Self {
            generated,
            cluster,
            core: core.to_owned(),
            config: config.to_owned(),
            tla_types,
            budget: ObligationSettings::new().budget(),
            replacements: (replacements.into_iter())
                .filter(|replaced| !(replaced.in_core() && replaced.name() == "NodeOut"))
                .collect(),
            capacity_written: NodeTypes::read(model)?.capacity_is_written(),
        };
        if check.is_machine() && !check.enumerable().contains_key("Event") {
            return Err(GenError::unsupported(
                format!(
                    "a check crate of {}.tla, whose events are more than 2^16 or hold a value it \
                     cannot build: a machine's model applies every event in every state",
                    generated.source_module()
                ),
                None,
            ));
        }
        Ok(check)
    }

    /// This check crate, whose obligations' checks run with at most `budget` evaluations a
    /// check, as `gen` checked the core; the obligations' default otherwise.
    #[must_use]
    pub fn with_budget(self, budget: u64) -> Self {
        Self { budget, ..self }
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
