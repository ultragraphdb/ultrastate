// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Reads the resolved specification into terms and sets, by one rule for each construct.

mod frame;
mod lets;
mod reader_at;
mod reader_builtin;
mod reader_call;
mod reader_case;
mod reader_coerce;
mod reader_declare;
mod reader_definition;
mod reader_except;
mod reader_expr;
mod reader_function;
mod reader_operator;
mod reader_quantifier;
mod reader_record;
mod reader_table;
mod value;

use std::collections::{BTreeSet, HashMap};

use tla_tools_resolve::{ConstId, DefBody, DefId, Expr, ExprKind};
use ultrastate_tla::TlaModule;

pub(crate) use frame::Frame;
pub(crate) use value::Value;

use crate::RocqError;
use crate::types::ir::{Set, Ty};
use crate::types::names::Names;
use crate::types::schema::Schema;
use lets::Lets;

pub(crate) type Read<T> = Result<T, RocqError>;

/// The reader of one specification.
pub(crate) struct Reader<'m> {
    pub(crate) module: &'m TlaModule,
    pub(crate) names: Names,
    pub(crate) schema: Schema,
    /// The type of each state variable, in declaration order.
    pub(crate) variables: Vec<(String, Ty)>,
    /// The definitions a configuration replaces, with the replacement.
    replaced: HashMap<DefId, DefId>,
    /// The definitions whose value is known without reading them, as the `r` of `Take`.
    pub(crate) known: HashMap<DefId, Value>,
    /// The sets of definitions without parameters.
    sets: HashMap<DefId, Set>,
    /// The definitions read, by their place in the schema.
    read: HashMap<DefId, usize>,
    lets: Lets,
    /// How often the state was read: a definition during which it grew speaks of the state.
    state_reads: usize,
    /// The definitions whose bodies are being read: one among them again is a recursion.
    path: Vec<DefId>,
    /// The set of the local events.
    pub(crate) events: Option<DefId>,
    /// Whether the initial values and the action are being read.
    pub(crate) is_in_action: bool,
}

impl<'m> Reader<'m> {
    /// The reader of `module`, whose constants have the types `constants` gives by name.
    pub(crate) fn new(
        module: &'m TlaModule,
        constants: &HashMap<String, Ty>,
        replaced: HashMap<DefId, DefId>,
    ) -> Read<Self> {
        let mut names = Names::new(foreseen(module));
        let mut schema = Schema::default();
        for constant in &module.spec().constants {
            let name = constant.name.as_str();
            let Some(ty) = constants.get(name) else {
                let what = format!(
                    "the constant {name}, to which no configuration gives a number or a truth value"
                );
                let location = module.location(constant.module, constant.span.start);
                return Err(RocqError::new(&what, Some(location)));
            };
            let rocq = names.global(name, &format!("{name}_const"));
            schema.constants.push((rocq, ty.clone()));
        }
        Ok(Self {
            module,
            names,
            schema,
            variables: Vec::new(),
            replaced,
            known: HashMap::new(),
            sets: HashMap::new(),
            read: HashMap::new(),
            lets: Lets::default(),
            state_reads: 0,
            path: Vec::new(),
            events: None,
            is_in_action: false,
        })
    }

    /// The name and the type of the constant `id`.
    fn constant(&self, id: ConstId) -> Option<&(String, Ty)> {
        self.schema.constants.get(id.index())
    }

    /// The refusal of `what` at `expr`, which `frame` reads.
    pub(crate) fn refuse(&self, frame: &Frame, expr: &Expr, what: &str) -> RocqError {
        let module = self.module.spec().def(frame.def()).module;
        RocqError::new(what, Some(self.module.location(module, expr.span.start)))
    }

    /// The refusal of `what` at the definition `def`.
    pub(crate) fn refuse_def(&self, def: DefId, what: &str) -> RocqError {
        RocqError::new(what, Some(self.module.definition_location(def)))
    }

    /// The definition that stands for `def` under the configurations.
    pub(crate) fn resolve(&self, def: DefId) -> DefId {
        self.replaced.get(&def).copied().unwrap_or(def)
    }

    /// The body of the definition `def`.
    pub(crate) fn body(&self, def: DefId) -> Read<&'m Expr> {
        match &self.module.spec().def(def).body {
            DefBody::Expr(body) => Ok(body),
            DefBody::Function { .. } => {
                let name = self.module.definition_name(def);
                Err(self.refuse_def(def, &format!("{name}, a function definition")))
            }
        }
    }

    /// The definition of the name `name` without parameters.
    pub(crate) fn named(&self, name: &str) -> Read<DefId> {
        let found = self.module.definition(name);
        let def = found.ok_or_else(|| RocqError::new(&format!("no definition {name}"), None))?;
        if self.module.spec().def(def).params.is_empty() {
            Ok(def)
        } else {
            Err(self.refuse_def(def, &format!("{name}, which takes parameters")))
        }
    }
}

/// The names of the definitions, constants, variables and fields of the modules that are not
/// standard ones, without the fields of messages and events, which no projection names.
fn foreseen(module: &TlaModule) -> BTreeSet<String> {
    let spec = module.spec();
    let declared = spec.constants.iter().chain(&spec.variables);
    let mut names: BTreeSet<String> = declared.map(|item| item.name.as_str().to_owned()).collect();
    for (index, def) in spec.defs.iter().enumerate() {
        let id = u32::try_from(index).map(DefId);
        if id.is_ok_and(|id| module.is_standard(id)) || def.depth > 0 {
            continue;
        }
        let _is_new = names.insert(def.name.as_str().to_owned());
        if let DefBody::Expr(body) = &def.body {
            fields(body, &mut names);
        }
    }
    names
}

fn fields(expr: &Expr, names: &mut BTreeSet<String>) {
    if let ExprKind::RecordSet(items) = &expr.kind
        && !items.iter().any(|(name, _)| name.as_str() == "tag")
    {
        names.extend(items.iter().map(|(name, _)| name.as_str().to_owned()));
    }
    for child in ultrastate_tla::children(expr) {
        fields(child, names);
    }
}
