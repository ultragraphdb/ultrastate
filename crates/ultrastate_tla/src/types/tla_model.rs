// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use tla_tools_checker::load::{self, Library};
use tla_tools_eval::{ConstBinding, Evaluator, Frames, SpecExpr, Value, bind_model};
use tla_tools_parser::ModelConfig;
use tla_tools_resolve::{ConstId, DefBody, DefId, Expr, Spec};

use crate::utils::constant_int;
use crate::utils::frame_reads::reads_outside;
use crate::utils::machine;
use crate::utils::process_guard;
use crate::utils::reach;
use crate::utils::typer::Typer;
use crate::utils::unbound_read::{UnboundRead, unbound_read};
use crate::{IntSet, LoadError, ModelConstant, Replacement, SubsetError, TlaModule, TlaType};

/// The definitions every generated core and its check crate read.
const CORE: [&str; 9] = [
    "Node", "Event", "Message", "NodeOut", "InitNode", "Step", "Init", "Next", "TypeOK",
];

/// A specification loaded under a model configuration, with its constants bound and an
/// evaluator: what typing, the obligations and the oracle read. A process holds one model;
/// clones share its specification and evaluator.
#[derive(Clone)]
pub struct TlaModel {
    module: TlaModule,
    evaluator: Evaluator,
    constants: Vec<ModelConstant>,
    bindings: Vec<ConstBinding>,
    overrides: Vec<(DefId, ConstBinding)>,
    invariants: Vec<String>,
    properties: Vec<String>,
    config: Arc<ModelConfig>,
    variable_order: Option<Vec<String>>,
}

impl TlaModel {
    /// The commit of `tla-rs` this crate is built against: its parser, evaluator and checker.
    pub const TLA_RS_REV: &'static str = "f1f6c668965d044d0e055e080f4ce932b3903b46";

    /// The model the configuration `config` sets: its root module is the `.tla` file of the same
    /// stem beside it, as with TLC, and modules resolve from the folders of
    /// [`TlaModule::library_of`].
    ///
    /// The process may load the model it holds again while the configuration and every module
    /// in those folders read as they did when it first loaded; that load returns a clone of the held
    /// model and reads nothing again.
    ///
    /// # Errors
    /// - [`LoadError::SecondModel`] when the process holds another model;
    /// - [`LoadError::Changed`] when the process holds this model but its files have changed;
    /// - [`LoadError::Load`] when `tla-rs` cannot read, parse or resolve a module or the
    ///   configuration;
    /// - [`LoadError::Bind`] when the configuration does not bind the constants;
    /// - [`LoadError::Paths`] when the file that names the specification's folders cannot be used.
    pub fn load(config: &Path) -> Result<Self, LoadError> {
        let key = std::fs::canonicalize(config).unwrap_or_else(|_| config.to_path_buf());
        let root = config.with_extension("tla");
        let files = process_guard::files_of(config, &TlaModule::library_of(&root)?);
        process_guard::load_once(&key.display().to_string(), files, || {
            let loaded = load::load(&root, config, &Library::new(&TlaModule::library_of(&root)?))
                .map_err(|error| LoadError::Load(error.message().to_owned()))?;
            let module = TlaModule::from_spec(loaded.spec, &root);
            Self::bound(module, loaded.config, loaded.variable_order)
        })
    }

    /// The model of the single state machine the root module of the configuration `config` defines
    /// with `Node`, `Event`, `Step` and `InitNode`, which takes no parameter. Its one variable,
    /// `node`, holds the machine's state: `Init` is `node = InitNode`, `Next` is
    /// `\E e \in Event : node' = Step(node, e).node`, and the invariant `TypeOK` is
    /// `node \in Node`. The process holds it as [`TlaModel::load`] holds a model, and as another
    /// one than that of the root module alone.
    ///
    /// # Errors
    /// The errors of [`TlaModel::load`]; [`LoadError::Load`] also when the root module defines
    /// one of these names itself, and when the configuration names `INIT`, `NEXT` or
    /// `SPECIFICATION`.
    pub fn load_machine(config: &Path) -> Result<Self, LoadError> {
        let key = std::fs::canonicalize(config).unwrap_or_else(|_| config.to_path_buf());
        let root = config.with_extension("tla");
        let library = TlaModule::library_of(&root)?;
        let files = process_guard::files_of(config, &library);
        let key = format!("{} as a machine", key.display());
        process_guard::load_once(&key, files, || {
            let (spec, config, variable_order) = machine::load(&root, config, &library)?;
            Self::bound(TlaModule::from_machine(spec, &root), config, variable_order)
        })
    }

    /// The model of `module` under `config`, its constants bound.
    fn bound(
        module: TlaModule,
        config: ModelConfig,
        variable_order: Option<Vec<String>>,
    ) -> Result<Self, LoadError> {
        let bound =
            bind_model(module.spec(), &config).map_err(|error| LoadError::Bind(error.message))?;
        let invariants: Vec<String> = (config.invariants.iter())
            .map(|name| name.as_str().to_owned())
            .collect();
        let properties: Vec<String> = (config.properties.iter())
            .map(|name| name.as_str().to_owned())
            .collect();
        let constants = constants(&module, &bound.constants);
        let evaluator = Evaluator::new(module.shared_spec(), bound.constants.clone())
            .with_overrides(bound.overrides.clone());
        Ok(Self {
            module,
            evaluator,
            constants,
            bindings: bound.constants,
            overrides: bound.overrides,
            invariants,
            properties,
            config: Arc::new(config),
            variable_order,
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

    /// An evaluator over `spec`, as [`TlaModel::evaluator_over`], which declares one constant
    /// more than the model, the last, bound to `value`.
    pub(crate) fn evaluator_with(&self, spec: Arc<Spec>, value: Value) -> Evaluator {
        let mut bindings = self.bindings.clone();
        bindings.push(ConstBinding::Value(value));
        Evaluator::new(spec, bindings).with_overrides(self.overrides.clone())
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

    /// The integers of the set `expr` when it is written `a..b`, its bounds literals and integer
    /// constants under `+`, `-` and `*`: computed from the constants, without `tla-rs` and
    /// without listing them. `None` for any other set, which `tla-rs` evaluates.
    #[must_use]
    pub fn interval(&self, expr: &Expr) -> Option<IntSet> {
        constant_int::interval(self, expr)
    }

    /// [`TlaModel::interval`] of the body of the definition `def`, which takes no parameters and
    /// the configuration does not replace; `None` for any other definition.
    #[must_use]
    pub fn interval_named(&self, def: DefId) -> Option<IntSet> {
        let info = self.module.spec().def(def);
        match &info.body {
            DefBody::Expr(body) if info.params.is_empty() && self.override_of(def).is_none() => {
                self.interval(body)
            }
            DefBody::Expr(_) | DefBody::Function { .. } => None,
        }
    }

    /// The value of the constant `id`, if it is an integer.
    pub(crate) fn integer_constant(&self, id: ConstId) -> Option<i64> {
        match self.bindings.get(id.index())? {
            ConstBinding::Value(value) => value.as_int().map(i64::from),
            ConstBinding::Def(_) | ConstBinding::Table(_) => None,
        }
    }

    /// The definitions the configuration checks as invariants (`INVARIANT`), in its order.
    #[must_use]
    pub fn invariants(&self) -> &[String] {
        &self.invariants
    }

    /// The definitions the configuration checks as temporal properties (`PROPERTY`), in its
    /// order.
    #[must_use]
    pub fn properties(&self) -> &[String] {
        &self.properties
    }

    /// Whether the configuration replaces the definition `name` (`name <- other` or
    /// `name = value`).
    #[must_use]
    pub fn overrides(&self, name: &str) -> bool {
        self.module
            .definition(name)
            .is_some_and(|def| self.override_of(def).is_some())
    }

    /// The definitions the configuration replaces, in the order it does. `translated` names the
    /// invariants the generated core holds: each replacement states whether the core may read it.
    #[must_use]
    pub fn replacements(&self, translated: &[String]) -> Vec<Replacement> {
        let mut roots = CORE.to_vec();
        roots.extend(translated.iter().map(String::as_str));
        let reached = reach::reached(self, &roots);
        let mut found: Vec<Replacement> = Vec::new();
        for (def, _) in &self.overrides {
            let name = self.module.definition_name(*def).to_owned();
            let in_core = self.module.definition(&name) == Some(*def) || reached.contains(def);
            let line = self.replacement_of(*def).unwrap_or_default();
            let replacement = Replacement::new(name, line, in_core);
            if !found.contains(&replacement) {
                found.push(replacement);
            }
        }
        found
    }

    /// The replacement of the definition `def`, if the configuration replaces it, as a
    /// configuration writes it.
    pub(crate) fn replacement_of(&self, def: DefId) -> Option<String> {
        let name = self.module.definition_name(def);
        let scope = if self.module.definition(name) == Some(def) {
            String::new()
        } else {
            let module = self.module.spec().def(def).module;
            let module = self.module.spec().modules.get(module.index());
            module.map_or_else(String::new, |module| format!("[{}]", module.name))
        };
        Some(match self.override_of(def)? {
            ConstBinding::Def(target) => {
                format!("{name} <-{scope} {}", self.module.definition_name(*target))
            }
            ConstBinding::Value(value) => format!("{name} ={scope} {value}"),
            ConstBinding::Table(table) => format!("{name} ={scope} {table}"),
        })
    }

    /// The configuration, as `tla-rs` parsed it.
    pub(crate) fn config(&self) -> &ModelConfig {
        &self.config
    }

    /// TLC's order of the variables, which `tla-rs` reads from the specification.
    pub(crate) fn variable_order(&self) -> Option<&[String]> {
        self.variable_order.as_deref()
    }

    /// The definitions the configuration replaces with other definitions.
    pub(crate) fn definition_overrides(&self) -> HashMap<DefId, DefId> {
        (self.overrides.iter())
            .filter_map(|(def, binding)| match binding {
                ConstBinding::Def(target) => Some((*def, *target)),
                ConstBinding::Value(_) | ConstBinding::Table(_) => None,
            })
            .collect()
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

    /// The value of `expr`, written in the body of the definition `def`, which must not read
    /// what only a call of `def` binds: a parameter of `def`, a variable bound around `expr`,
    /// or a frame around `def`'s own. `def` may be defined inside another definition, as a `LET`
    /// definition is.
    ///
    /// # Errors
    /// A message when `expr` is not part of `def`; when it reads a parameter of `def` or a
    /// variable bound around it, naming it as the module writes it; when it applies a `LET`
    /// definition, a `LAMBDA` or an operator of a parameterized `INSTANCE`, which read the
    /// frame they are written in; when `def` is defined inside another definition and `expr`
    /// reads its locals; `tla-rs`'s message when the evaluation fails.
    pub fn eval_in(&self, def: DefId, expr: &Expr) -> Result<Value, String> {
        let handle = self.handle(def, expr)?;
        let info = self.module.spec().def(def);
        if reads_outside(expr) {
            return Err(if info.depth > 0 {
                format!(
                    "{} is defined inside another definition, whose locals the expression reads",
                    info.name
                )
            } else {
                format!(
                    "the expression applies a LET definition, LAMBDA or instance operator of {}, \
                     which reads its frame",
                    info.name
                )
            });
        }
        if let Some(read) = unbound_read(expr, info.params.len()) {
            let (local, what, outside) = match read {
                UnboundRead::Parameter(local) => (local, "a parameter of", "a call"),
                UnboundRead::Variable(local) => {
                    (local, "a variable bound around it in", "its binder")
                }
            };
            let written = self.module.written(def, local).unwrap_or("a local");
            return Err(format!(
                "the expression reads `{written}`, {what} {}, which has no value outside {outside}",
                info.name
            ));
        }
        self.evaluator
            .eval_in(&self.evaluator.module_frames(def), &handle, None, None)
            .map_err(|error| error.message)
    }

    /// The definition, or the value, the configuration replaces the definition `def` with.
    pub(crate) fn override_of(&self, def: DefId) -> Option<&ConstBinding> {
        self.overrides
            .iter()
            .rev()
            .find_map(|(replaced, binding)| (*replaced == def).then_some(binding))
    }

    /// The frame of the module-level definition `def`, with no parameter bound.
    pub(crate) fn module_frames(&self, def: DefId) -> Result<Frames, String> {
        let info = self.module.spec().def(def);
        if info.depth > 0 {
            return Err(format!(
                "{} is defined inside another definition",
                info.name
            ));
        }
        Ok(self.evaluator.module_frames(def))
    }

    /// The frames of the definition `def` applied by the call `call`, written in the body of
    /// `ctx`, whose frames are `caller`.
    pub(crate) fn call_frames(
        &self,
        caller: &Frames,
        ctx: DefId,
        call: &Expr,
        def: DefId,
    ) -> Result<Frames, String> {
        let handle = self.handle(ctx, call)?;
        self.evaluator
            .call_frames(caller, &handle, def)
            .map_err(|error| error.message)
    }

    /// The value of `expr`, written in the body of `ctx`, in `ctx`'s frames `frames`.
    pub(crate) fn eval_with(
        &self,
        frames: &Frames,
        ctx: DefId,
        expr: &Expr,
    ) -> Result<Value, String> {
        let handle = self.handle(ctx, expr)?;
        self.evaluator
            .eval_in(frames, &handle, None, None)
            .map_err(|error| error.message)
    }

    fn handle(&self, def: DefId, expr: &Expr) -> Result<SpecExpr, String> {
        self.evaluator.spec_expr(def, expr).ok_or_else(|| {
            format!(
                "the expression is not part of {}",
                self.module.definition_name(def)
            )
        })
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
