// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::Path;
use std::sync::Arc;

use tla_tools_checker::load::{self, Library};
use tla_tools_eval::{ConstBinding, Evaluator, Value, bind_model};
use tla_tools_resolve::{DefId, Expr, Spec};

use crate::types::tla_module::library_of;
use crate::utils::process_guard;
use crate::utils::typer::Typer;
use crate::{LoadError, ModelConstant, SubsetError, TlaModule, TlaType};

/// A specification loaded under a model configuration, with its constants bound and an
/// evaluator: what typing, the obligations and the oracle read. A process holds one model.
pub struct TlaModel {
    module: TlaModule,
    evaluator: Evaluator,
    constants: Vec<ModelConstant>,
    bindings: Vec<ConstBinding>,
    overrides: Vec<(DefId, ConstBinding)>,
}

impl TlaModel {
    /// The model the configuration `config` sets: its root module is the `.tla` file of the same
    /// stem beside it, as with TLC, and modules resolve from the configuration's folder and that
    /// folder's `lib/`.
    ///
    /// # Errors
    /// - [`LoadError::SecondModel`] when the process holds another model;
    /// - [`LoadError::Load`] when `tla-rs` cannot read, parse or resolve a module or the
    ///   configuration;
    /// - [`LoadError::Bind`] when the configuration does not bind the constants.
    pub fn load(config: &Path) -> Result<Self, LoadError> {
        let key = std::fs::canonicalize(config).unwrap_or_else(|_| config.to_path_buf());
        process_guard::load_once(&key.display().to_string(), || Self::load_unguarded(config))
    }

    fn load_unguarded(config: &Path) -> Result<Self, LoadError> {
        let root = config.with_extension("tla");
        let loaded = load::load(&root, config, &Library::new(&library_of(&root)))
            .map_err(|error| LoadError::Load(format!("{error:?}")))?;
        let bound = bind_model(&loaded.spec, &loaded.config)
            .map_err(|error| LoadError::Bind(format!("{error:?}")))?;
        let module = TlaModule::from_spec(loaded.spec, &root);
        let constants = constants(&module, &bound.constants);
        let evaluator = Evaluator::new(module.shared_spec(), bound.constants.clone())
            .with_overrides(bound.overrides.clone());
        Ok(Self {
            module,
            evaluator,
            constants,
            bindings: bound.constants,
            overrides: bound.overrides,
        })
    }

    /// The resolved specification.
    #[must_use]
    pub fn module(&self) -> &TlaModule {
        &self.module
    }

    /// `tla-rs`'s evaluator over the model.
    #[must_use]
    pub fn evaluator(&self) -> &Evaluator {
        &self.evaluator
    }

    /// An evaluator over `spec`, a rewritten copy of the model's specification with the same
    /// definitions and constants, bound as the model binds them.
    pub(crate) fn evaluator_over(&self, spec: Arc<Spec>) -> Evaluator {
        Evaluator::new(spec, self.bindings.clone()).with_overrides(self.overrides.clone())
    }

    /// The constants and the values the configuration gives them, in declaration order.
    #[must_use]
    pub fn constants(&self) -> &[ModelConstant] {
        &self.constants
    }

    /// The constant `name`.
    #[must_use]
    pub fn constant(&self, name: &str) -> Option<&ModelConstant> {
        self.constants
            .iter()
            .find(|constant| constant.name() == name)
    }

    /// The `TLA-core` type of the set the definition `name` names.
    ///
    /// # Errors
    /// A [`SubsetError`] when the definition is missing, takes parameters, or names a set
    /// without a finite type.
    pub fn type_of(&self, name: &str) -> Result<TlaType, SubsetError> {
        Typer::new(self).named(name)
    }

    /// The value of the definition `def`, which takes no parameters.
    ///
    /// # Errors
    /// `tla-rs`'s message when the evaluation fails.
    pub fn eval_definition(&self, def: DefId) -> Result<Value, String> {
        self.evaluator
            .eval_def(def, None)
            .map_err(|error| error.message)
    }

    /// The value of `expr`, written in the body of the definition `def`, which takes no
    /// parameters.
    ///
    /// # Errors
    /// `tla-rs`'s message when `expr` is not part of `def` or its evaluation fails.
    pub fn eval_in(&self, def: DefId, expr: &Expr) -> Result<Value, String> {
        let Some(handle) = self.evaluator.spec_expr(def, expr) else {
            return Err(format!(
                "{expr:?} is not part of {}",
                self.module.definition_name(def)
            ));
        };
        let frames = self.evaluator.module_frames(def);
        self.evaluator
            .eval_in(&frames, &handle, None, None)
            .map_err(|error| error.message)
    }
}

/// Each declared constant with the value `bindings` gives it, as `tla-rs` prints it.
fn constants(module: &TlaModule, bindings: &[ConstBinding]) -> Vec<ModelConstant> {
    let spec = module.spec();
    spec.constants
        .iter()
        .zip(bindings)
        .map(|(declaration, binding)| {
            let value = match binding {
                ConstBinding::Value(value) => value.to_string(),
                ConstBinding::Def(def) => format!("<- {}", spec.def(*def).name),
                ConstBinding::Table(_) => "<- a table of values".to_owned(),
            };
            ModelConstant::new(declaration.name.as_str(), &value)
        })
        .collect()
}
