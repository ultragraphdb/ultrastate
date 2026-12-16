// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod printer_arith;
mod printer_attempt;
mod printer_bound;
mod printer_builtin;
mod printer_call;
mod printer_case;
mod printer_except;
mod printer_expr;
mod printer_fields;
mod printer_function;
mod printer_helpers;
mod printer_instance;
mod printer_let;
mod printer_let_closure;
mod printer_quant;
mod printer_record;
mod printer_scoped;
mod printer_seq;
mod printer_set_map;
mod printer_subset;
mod printer_union;

use std::collections::{HashMap, HashSet};

use tla_tools_resolve::{DefId, Expr, ModuleId, RootName, Spec};
use ultrastate_tla::{Location, TlaModel};

use crate::types::const_item::ConstItem;
use crate::types::const_value::ConstValue;
use crate::types::let_groups::LetGroups;
use crate::types::top_case::TopCase;
use crate::utils::helpers::helpers;
use crate::utils::names::{is_keyword, upper};
use crate::{FnItem, GenError, RustType, TypeTable};

/// Printed Rust and its type.
pub(crate) type Printed = (String, RustType);

/// An instance of a module-level definition: the definition, and the sequence struct or bitset
/// struct its call expects, if any.
type InstanceKey = (DefId, Option<String>);

/// A printed instance: its Rust name, result type and parameter types.
type Instance = (String, RustType, Vec<RustType>);

/// What an attempt that fails rolls back to: the types, the number of functions, sentinels and
/// bound values, and the instances.
type Checkpoint = (
    TypeTable,
    (usize, usize, usize),
    HashMap<InstanceKey, Vec<Instance>>,
);

/// The calls of a `LET` definition met: each one's argument types and expected type.
type Calls = Vec<(Vec<RustType>, Option<RustType>)>;

/// The printer: Rust for the definitions of a model, each operator a function, with the types
/// it meets added to its [`TypeTable`].
pub struct Printer<'m> {
    model: &'m TlaModel,
    table: TypeTable,
    consts: Vec<ConstItem>,
    fns: Vec<FnItem>,
    /// The constant operators with an integer value met, each the crate's `pub const`.
    sentinels: Vec<ConstItem>,
    /// The local names the function being printed has taken and not released.
    used: HashSet<String>,
    /// Every local name the function being printed has taken, released or not.
    taken: HashSet<String>,
    /// The functions the definition being printed calls, and the names of instances a local
    /// once hid: no local takes one of them.
    hidden: HashSet<String>,
    /// The printed instances of each operator and expected sequence or bitset struct, in
    /// the order printed; instances whose code is the same share one function.
    instances: HashMap<InstanceKey, Vec<Instance>>,
    top: Option<TopCase>,
    /// The definitions of each `LET`, by where its `IN` body starts.
    lets: LetGroups,
    /// The `LET`s whose `IN` body the printer is in.
    entered: HashSet<usize>,
    /// The `LET` definitions without parameters whose `IN` body the printer is in, each with
    /// its frame, in the order written.
    open: Vec<(DefId, usize)>,
    /// The values of the `LET` definitions bound to a local, in the order bound.
    bound: Vec<String>,
    /// The calls met of each `LET` definition that may become a closure.
    seen: HashMap<DefId, Calls>,
}

impl<'m> Printer<'m> {
    /// A printer of `model`'s definitions over the types of `table`.
    ///
    /// # Errors
    /// [`GenError::Unsupported`] when a constant of the root module is neither an integer nor a
    /// boolean.
    pub fn new(model: &'m TlaModel, table: TypeTable) -> Result<Self, GenError> {
        let module = model.module();
        let spec = module.spec();
        let mut consts = Vec::new();
        for (constant, declared) in model.constants().iter().zip(&spec.constants) {
            if !matches!(spec.lookup(constant.name()), Some(RootName::Const(_))) {
                continue;
            }
            let value = match constant.value() {
                "TRUE" => ConstValue::Bool(true),
                "FALSE" => ConstValue::Bool(false),
                text => ConstValue::Int(text.parse().map_err(|_| {
                    GenError::unsupported(format!("the constant {constant}"), None)
                })?),
            };
            consts.push(ConstItem {
                name: upper(constant.name()),
                tla: constant.name().to_owned(),
                value,
                at: module.location(declared.module, declared.span.start),
            });
        }
        Ok(Self {
            model,
            table,
            consts,
            fns: Vec::new(),
            sentinels: Vec::new(),
            used: HashSet::new(),
            taken: HashSet::new(),
            hidden: HashSet::new(),
            instances: HashMap::new(),
            top: None,
            lets: LetGroups::new(spec),
            entered: HashSet::new(),
            open: Vec::new(),
            bound: Vec::new(),
            seen: HashMap::new(),
        })
    }

    /// Prints the module-level definition `name` with parameters of `params` as a function, and
    /// every operator it calls; returns the function's name and result type. A definition
    /// already printed is not printed again.
    ///
    /// # Errors
    /// The first construct the printer refuses, or a [`GenError::Range`] for an integer that may
    /// leave `i32`.
    pub fn print_definition(
        &mut self,
        name: &str,
        params: &[RustType],
    ) -> Result<(String, RustType), GenError> {
        let def = self.def_id(name)?;
        self.instance(def, params)
    }

    /// The state an attempt that fails rolls back to.
    fn checkpoint(&self) -> Checkpoint {
        (
            self.table.clone(),
            (self.fns.len(), self.sentinels.len(), self.bound.len()),
            self.instances.clone(),
        )
    }

    /// Drops what was printed since `saved`.
    fn rollback(&mut self, saved: Checkpoint) {
        let (table, (fns, sentinels, bound), instances) = saved;
        (self.table, self.instances) = (table, instances);
        self.fns.truncate(fns);
        self.sentinels.truncate(sentinels);
        self.bound.truncate(bound);
    }

    /// The functions printed, each after the functions it calls.
    #[must_use]
    pub fn functions(&self) -> &[FnItem] {
        &self.fns
    }

    /// The types, with the structs record literals added.
    #[must_use]
    pub fn table(&self) -> &TypeTable {
        &self.table
    }

    /// The types, to add to.
    pub(crate) fn table_mut(&mut self) -> &mut TypeTable {
        &mut self.table
    }

    /// The model's constants of the root module, in declaration order.
    pub(crate) fn consts(&self) -> &[ConstItem] {
        &self.consts
    }

    /// The constant operators with an integer value met, in the order met.
    pub(crate) fn sentinels(&self) -> &[ConstItem] {
        &self.sentinels
    }

    /// The model.
    pub(crate) fn model(&self) -> &'m TlaModel {
        self.model
    }

    /// The resolved specification.
    fn spec(&self) -> &'m Spec {
        self.model.module().spec()
    }

    /// The module-level definition `name`.
    fn def_id(&self, name: &str) -> Result<DefId, GenError> {
        self.model
            .module()
            .definition(name)
            .ok_or_else(|| GenError::unsupported(format!("the missing definition {name}"), None))
    }

    /// A local named after `stem`: `stem`, with `_value` appended while it is a Rust keyword or
    /// the name of a helper or of a function the definition calls, which the local would hide;
    /// then with `_2`, `_3`, ... while the function already uses it. No local shadows another.
    fn fresh(&mut self, stem: &str) -> String {
        let mut stem = stem.to_owned();
        while self.hides(&stem) {
            stem.push_str("_value");
        }
        let mut name = stem.clone();
        let mut k = 1;
        while self.used.contains(&name) || self.hides(&name) {
            k += 1;
            name = format!("{stem}_{k}");
        }
        let _new = self.used.insert(name.clone());
        let _taken = self.taken.insert(name.clone());
        name
    }

    /// Whether a local named `name` is refused: a Rust keyword, or the name of a helper or of a
    /// function the definition being printed calls.
    fn hides(&self, name: &str) -> bool {
        is_keyword(name)
            || self.hidden.contains(name)
            || helpers(0).iter().any(|(helper, _)| *helper == name)
    }

    /// Frees `name` once its scope has ended: a sibling scope may take it again.
    fn release(&mut self, name: &str) {
        let _was = self.used.remove(name);
    }

    /// Where byte `offset` of `module` stands.
    fn location(&self, module: ModuleId, offset: u32) -> Location {
        self.model.module().location(module, offset)
    }

    /// Where `expr`, written in the definition `ctx`, stands.
    fn at(&self, ctx: DefId, expr: &Expr) -> Location {
        self.location(self.spec().def(ctx).module, expr.span.start)
    }

    /// The refusal of `construct` at `expr`, written in the definition `ctx`.
    fn refuse(&self, ctx: DefId, expr: &Expr, construct: &str) -> GenError {
        GenError::unsupported(construct, Some(self.at(ctx, expr)))
    }

    /// Whether `def` belongs to the specification rather than a standard module.
    fn is_user(&self, def: DefId) -> bool {
        !self.model.module().is_standard(def)
    }

    /// Refuses the function `name` for `what` when another function or a helper takes the name.
    fn claim_fn(&self, name: &str, what: &str, at: Option<Location>) -> Result<(), GenError> {
        let taken = if self.fns.iter().any(|f| f.name() == name) {
            "another operator or arm"
        } else if helpers(0).iter().any(|(helper, _)| *helper == name) {
            "a helper of the crate"
        } else {
            return Ok(());
        };
        Err(GenError::unsupported(
            format!("{what}, whose function {name} {taken} already takes"),
            at,
        ))
    }

    /// The `index`th of `args`.
    fn arg<'e>(
        &self,
        ctx: DefId,
        expr: &Expr,
        args: &'e [Expr],
        index: usize,
    ) -> Result<&'e Expr, GenError> {
        args.get(index)
            .ok_or_else(|| self.refuse(ctx, expr, "an operator applied to too few arguments"))
    }
}
