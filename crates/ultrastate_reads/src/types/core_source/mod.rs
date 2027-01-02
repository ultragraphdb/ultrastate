// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod core_source_guard;
mod core_source_shapes;

use std::collections::HashMap;

use syn::{Arm, Expr, Fields, FnArg, ImplItem, Item, ItemFn, ItemImpl, Pat, Stmt, Type};

use crate::types::arm_walk::ArmWalk;
use crate::{ArmReads, SourceError};
use core_source_guard::Guard;
use core_source_shapes::{add_shapes, gives_its_argument, unfaithful, Shapes};

/// The parsed source of a generated core.
pub struct CoreSource {
    /// The free functions by name; `None` for a name two functions share.
    functions: HashMap<String, Option<ItemFn>>,
    /// The fields of `Node`, in order.
    fields: Vec<String>,
    /// The bodies of the methods of `Node` that take `&self` alone, by name.
    getters: HashMap<String, Expr>,
    /// The fields of every struct and variant.
    shapes: Shapes,
    /// Whether every function `widen` is the generator's, which gives the integer it takes; `None`
    /// without one.
    widens: Option<bool>,
    /// Whether `src/lib.rs` carries crate-level `#![forbid(unsafe_code)]`.
    forbids_unsafe: bool,
}

impl CoreSource {
    /// The source in `files`, each a name and its text. `files` must be all the core's files.
    ///
    /// # Errors
    /// - [`SourceError::Syntax`] for a file that does not parse;
    /// - [`SourceError::Forbidden`] for a form the analysis would misread: an item, attribute,
    ///   macro or implementation not known, an import that renames or takes every name, a
    ///   module without its file among `files`, or a file `src/lib.rs` without `no_std`;
    /// - [`SourceError::Shape`] without exactly one struct `Node` with named fields, for two types
    ///   of one name, for a method that has a field's name and gives anything else, or for a
    ///   conversion into `Event` that changes a variant or a field.
    pub fn parse(files: &[(&str, &str)]) -> Result<Self, SourceError> {
        let mut source = Self {
            functions: HashMap::new(),
            fields: Vec::new(),
            getters: HashMap::new(),
            shapes: Shapes::new(),
            widens: None,
            forbids_unsafe: false,
        };
        let names: Vec<&str> = files.iter().map(|(name, _)| *name).collect();
        let mut parsed = Vec::with_capacity(files.len());
        for (name, text) in files {
            let file = syn::parse_file(text).map_err(|error| SourceError::Syntax {
                file: (*name).to_owned(),
                message: error.to_string(),
            })?;
            parsed.push((*name, file));
        }
        for (name, file) in &parsed {
            if *name == "src/lib.rs" {
                source.forbids_unsafe = has_forbid_unsafe(&file.attrs);
            }
            if let Some(what) = Guard::refused((*name, file), &names) {
                return Err(SourceError::Forbidden {
                    file: (*name).to_owned(),
                    what,
                });
            }
        }
        for (_, file) in &parsed {
            source.add_types(&file.items)?;
        }
        for (_, file) in parsed {
            source.add(file.items)?;
        }
        if source.fields.is_empty() {
            return Err(SourceError::Shape("no struct Node with fields".to_owned()));
        }
        Ok(source)
    }

    /// The names of the fields of the struct `name`, or of the variant `name`, written
    /// `Enum::Variant`, in order; `None` when there is no such type.
    #[must_use]
    pub fn fields_of(&self, name: &str) -> Option<&[String]> {
        self.shapes.get(name).map(Vec::as_slice)
    }

    /// The names of `Node`'s fields, in order.
    #[must_use]
    pub fn fields(&self) -> &[String] {
        &self.fields
    }

    /// Whether `src/lib.rs` carries crate-level `#![forbid(unsafe_code)]`.
    #[must_use]
    pub const fn forbids_unsafe(&self) -> bool {
        self.forbids_unsafe
    }

    /// The reads of each arm of `step`, in order.
    ///
    /// # Errors
    /// [`SourceError::Shape`] unless `step(s, e)` is one `match` of `e` whose arms each name
    /// variants and have no guard.
    pub fn arm_reads(&self) -> Result<Vec<ArmReads>, SourceError> {
        let shape = |what: &str| SourceError::Shape(format!("step {what}"));
        let step = self.function("step").ok_or_else(|| shape("is missing"))?;
        let names = parameters(step).ok_or_else(|| shape("has a parameter that is a pattern"))?;
        let [node, event] = names.as_slice() else {
            return Err(shape("does not take a node and an event"));
        };
        let [Stmt::Expr(Expr::Match(cases), None)] = step.block.stmts.as_slice() else {
            return Err(shape("is not one match"));
        };
        if !matches!(&*cases.expr, Expr::Path(path) if path.path.is_ident(event)) {
            return Err(shape("does not match its event"));
        }
        let mut arms = Vec::new();
        for arm in &cases.arms {
            if arm.guard.is_some() {
                return Err(shape("has an arm with a guard"));
            }
            for tag in variants(&arm.pat).ok_or_else(|| shape("has an arm without a variant"))? {
                arms.push(self.reads_of(tag, node, arm));
            }
        }
        Ok(arms)
    }

    /// The reads of the method `name` of `Node`, which takes `&self` alone and is one expression;
    /// `None` without one.
    #[must_use]
    pub fn getter_reads(&self, name: &str) -> Option<ArmReads> {
        let body = self.getters.get(name)?;
        let mut walk = ArmWalk::new(self, name.to_owned());
        walk.arm("self", None, body);
        Some(walk.into_reads())
    }

    /// The function `name`, when the core has exactly one of that name.
    pub(crate) fn function(&self, name: &str) -> Option<&ItemFn> {
        self.functions.get(name).and_then(Option::as_ref)
    }

    /// The reads of `arm`, taken for the variant `tag`, of the node called `node`.
    fn reads_of(&self, tag: String, node: &str, arm: &Arm) -> ArmReads {
        let mut walk = ArmWalk::new(self, tag);
        walk.arm(node, Some(&arm.pat), &arm.body);
        walk.into_reads()
    }

    /// Adds the fields of the structs and enums of `items` and notes the functions `widen`, modules
    /// within included.
    fn add_types(&mut self, items: &[Item]) -> Result<(), SourceError> {
        for item in items {
            add_shapes(&mut self.shapes, item)
                .map_err(|name| SourceError::Shape(format!("two types {name}")))?;
            if let Item::Mod(module) = item {
                let inner = module.content.as_ref().map_or(&[][..], |(_, inner)| inner);
                self.add_types(inner)?;
            }
            if let Item::Fn(function) = item {
                if function.sig.ident == "widen" {
                    self.widens = Some(self.widens != Some(false) && gives_its_argument(function));
                }
            }
        }
        Ok(())
    }

    /// Adds the functions, the fields of `Node` and its getters among `items`.
    fn add(&mut self, items: Vec<Item>) -> Result<(), SourceError> {
        for item in items {
            match item {
                Item::Fn(function) => {
                    let _slot = self
                        .functions
                        .entry(function.sig.ident.to_string())
                        .and_modify(|known| *known = None)
                        .or_insert(Some(function));
                }
                Item::Struct(found) if found.ident == "Node" => {
                    let Fields::Named(fields) = found.fields else {
                        return Err(SourceError::Shape("Node has no named fields".to_owned()));
                    };
                    let names = fields.named.into_iter().filter_map(|field| field.ident);
                    self.fields = names.map(|name| name.to_string()).collect();
                }
                Item::Mod(module) => {
                    if let Some((_, inner)) = module.content {
                        self.add(inner)?;
                    }
                }
                Item::Impl(methods) => {
                    if let Some(name) =
                        unfaithful(&self.shapes, self.widens == Some(true), &methods)
                    {
                        let what = format!("{name} gives another value than its name says");
                        return Err(SourceError::Shape(what));
                    }
                    if of_node(&methods) {
                        self.add_getters(methods);
                    }
                }
                // Types, constants and imports: the walk reads their uses.
                _ => {}
            }
        }
        Ok(())
    }

    fn add_getters(&mut self, methods: ItemImpl) {
        for item in methods.items {
            let ImplItem::Fn(method) = item else {
                continue;
            };
            let alone = method.sig.inputs.len() == 1 && method.sig.receiver().is_some();
            if let (true, [Stmt::Expr(body, None)]) = (alone, method.block.stmts.as_slice()) {
                let _other = self
                    .getters
                    .insert(method.sig.ident.to_string(), body.clone());
            }
        }
    }
}

/// Whether `attrs` contains a crate-level `#![forbid(... unsafe_code ...)]` inner attribute.
fn has_forbid_unsafe(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|attr| {
        if !matches!(attr.style, syn::AttrStyle::Inner(_)) || !attr.path().is_ident("forbid") {
            return false;
        }
        let Ok(nested) = attr.parse_args_with(
            syn::punctuated::Punctuated::<syn::Meta, syn::Token![,]>::parse_terminated,
        ) else {
            return false;
        };
        nested
            .iter()
            .any(|meta| matches!(meta, syn::Meta::Path(path) if path.is_ident("unsafe_code")))
    })
}

/// Whether `methods` are those of `Node` itself, not of a trait.
fn of_node(methods: &ItemImpl) -> bool {
    methods.trait_.is_none()
        && matches!(&*methods.self_ty, Type::Path(path) if path.path.is_ident("Node"))
}

/// The names of `function`'s parameters; `None` when one is a pattern or `self`.
pub(crate) fn parameters(function: &ItemFn) -> Option<Vec<String>> {
    function
        .sig
        .inputs
        .iter()
        .map(|input| match input {
            FnArg::Typed(typed) => match &*typed.pat {
                Pat::Ident(name) if name.subpat.is_none() => Some(name.ident.to_string()),
                _ => None,
            },
            FnArg::Receiver(_) => None,
        })
        .collect()
}

/// The variants `pat` names, each within any number of tuple structs; `None` for a pattern that
/// may match another variant.
fn variants(pat: &Pat) -> Option<Vec<String>> {
    let last = |path: &syn::Path| {
        (path.segments.len() > 1)
            .then(|| path.segments.last().map(|s| vec![s.ident.to_string()]))?
    };
    match pat {
        Pat::TupleStruct(outer) if outer.elems.len() == 1 && outer.path.segments.len() == 1 => {
            outer.elems.first().and_then(variants)
        }
        Pat::TupleStruct(variant) => last(&variant.path),
        Pat::Struct(variant) => last(&variant.path),
        Pat::Path(variant) => last(&variant.path),
        Pat::Paren(inner) => variants(&inner.pat),
        Pat::Or(cases) => cases
            .cases
            .iter()
            .map(variants)
            .collect::<Option<Vec<_>>>()
            .map(|found| found.concat()),
        _ => None,
    }
}
