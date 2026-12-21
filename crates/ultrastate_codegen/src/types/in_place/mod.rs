// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

#![expect(
    clippy::wildcard_enum_match_arm,
    reason = "syn's enums may grow: a form not named is computed as `step` computes it"
)]

mod in_place_apply;
mod in_place_out;
mod in_place_read;
mod in_place_syntax;
mod in_place_update;

use std::collections::{BTreeMap, BTreeSet, HashMap};

use quote::ToTokens;
use syn::{
    Block, Expr, FnArg, Ident, ItemFn, Pat, ReturnType, Stmt, Type, Visibility, parse_quote,
};

use self::in_place_syntax::{identifiers, mentions};
use crate::utils::token_text::token_text;
use crate::{FnGroup, FnItem, GenError};

/// The name of the type `step_in_place` gives.
pub(crate) const OUT: &str = "Out";

/// The functions that change a node where it lies, derived from the functions of `step`.
///
/// Each function that gives a `NodeOut` gets a version that takes the node as `&mut Node`, assigns
/// the fields its results change, and gives the output alone. Each function that reads a node gets
/// a version that takes it as `&Node`. A result the derivation has no form for is computed as
/// `step` computes it and assigned whole.
pub(crate) struct InPlace<'f> {
    functions: BTreeMap<String, (ItemFn, &'f FnItem)>,
    node_out: &'f str,
    made: Vec<FnItem>,
    /// The version of each function that changes the node, once derived.
    changing: HashMap<String, Changing>,
    /// The functions that have a version reading a node behind a reference.
    reading: BTreeSet<String>,
}

/// The version of a function that changes the node.
#[derive(Clone)]
struct Changing {
    name: Ident,
    /// Whether it takes the node: a function that only gives an output does not.
    takes_node: bool,
    /// Its value, when it takes nothing: written in place of a call.
    value: Option<Expr>,
}

/// What the expressions of the function being derived are read against.
struct Place {
    /// The node, `&mut Node`.
    node: Ident,
    /// Every name the function uses.
    taken: BTreeSet<String>,
}

impl Place {
    /// A name after `stem` that the function does not use yet.
    fn fresh(&mut self, stem: &str) -> Ident {
        let mut name = stem.to_owned();
        let mut k = 1;
        while !self.taken.insert(name.clone()) {
            k += 1;
            name = format!("{stem}_{k}");
        }
        Ident::new(&name, proc_macro2::Span::call_site())
    }
}

impl<'f> InPlace<'f> {
    /// `step_in_place` and the functions it calls, derived from `functions`, those of `step`, which
    /// gives a `node_out`.
    ///
    /// # Errors
    /// [`GenError::Unsupported`] when the specification gives a function the name of a derived one;
    /// [`GenError::Internal`] for code that does not parse, or a function that binds the name of its
    /// node again.
    pub(crate) fn derive(
        functions: &'f [FnItem],
        node_out: &'f str,
    ) -> Result<Vec<FnItem>, GenError> {
        let mut parsed = BTreeMap::new();
        for item in functions {
            let function = syn::parse_str::<ItemFn>(item.code())
                .map_err(|error| GenError::Internal(format!("{}: {error}", item.name())))?;
            let _new = parsed.insert(item.name().to_owned(), (function, item));
        }
        let mut derived = Self {
            functions: parsed,
            node_out,
            made: Vec::new(),
            changing: HashMap::new(),
            reading: BTreeSet::new(),
        };
        let _step = derived.changing("step")?;
        Ok(derived.made)
    }

    /// The position of the one parameter of the function `name` that is a node, when it gives a
    /// `NodeOut`: then it has a version that changes the node.
    fn changed(&self, name: &str) -> Option<usize> {
        let (function, _) = self.functions.get(name)?;
        let gives = matches!(&function.sig.output, ReturnType::Type(_, ty)
            if is_type(ty, self.node_out));
        match self.nodes(name).as_slice() {
            [node] if gives => Some(*node),
            _ => None,
        }
    }

    /// The positions of the parameters of the function `name` that are nodes.
    fn nodes(&self, name: &str) -> Vec<usize> {
        let params = self.functions.get(name).map(|(f, _)| &f.sig.inputs);
        let is_node = |arg: &FnArg| matches!(arg, FnArg::Typed(arg) if is_type(&arg.ty, "Node"));
        (params.into_iter().flatten().enumerate())
            .filter(|(_, arg)| is_node(arg))
            .map(|(k, _)| k)
            .collect()
    }

    /// The names of the parameters of the function `name`.
    fn params(&self, name: &str) -> Vec<Ident> {
        let params = self.functions.get(name).map(|(f, _)| &f.sig.inputs);
        (params.into_iter().flatten())
            .filter_map(param_name)
            .cloned()
            .collect()
    }

    /// The version of the function `name` that changes its node, derived unless it is known.
    fn changing(&mut self, name: &str) -> Result<Changing, GenError> {
        if let Some(known) = self.changing.get(name) {
            return Ok(known.clone());
        }
        let node = self.changed(name);
        let (Some(node), Some((function, item))) = (node, self.functions.get(name)) else {
            return Err(GenError::Internal(format!("{name} changes no node")));
        };
        let (mut function, group, public) = (function.clone(), item.group(), item.is_public());
        let params = self.params(name);
        let node = params
            .get(node)
            .cloned()
            .ok_or_else(|| GenError::Internal(format!("{name} takes a pattern")))?;
        let made = Changing {
            name: self.derived_name(name, "in_place")?,
            takes_node: true,
            value: None,
        };
        self.refuse_bound(name, std::slice::from_ref(&node))?;
        // Known before its body is derived: a call of itself finds it and is no endless descent.
        let _slot = self.changing.insert(name.to_owned(), made.clone());
        let mut place = Place {
            taken: identifiers(&function),
            node: node.clone(),
        };
        let body = self.out_of_block(&function.block, &mut place)?;
        let takes_node = name == "step" || mentions(&body, &node);
        let taken = &mut function.sig.inputs;
        if takes_node {
            for arg in taken
                .iter_mut()
                .filter(|arg| param_name(arg) == Some(&node))
            {
                *arg = parse_quote!(#node: &mut Node);
            }
        } else {
            *taken = (taken.iter())
                .filter(|arg| param_name(arg) != Some(&node))
                .cloned()
                .collect();
        }
        let value = match body.stmts.as_slice() {
            [Stmt::Expr(value, None)] if taken.is_empty() => Some(value.clone()),
            _ => None,
        };
        let made = Changing {
            takes_node,
            value,
            ..made
        };
        let _known = self.changing.insert(name.to_owned(), made.clone());
        if made.value.is_none() {
            let out = Ident::new(OUT, proc_macro2::Span::call_site());
            function.sig.output = parse_quote!(-> #out);
            function.sig.ident = made.name.clone();
            *function.block = body;
            let doc = format!(
                "/// `{name}`, which changes `{node}` where it lies and gives the output alone.\n"
            );
            self.push(&doc, &function, group, public);
        }
        Ok(made)
    }

    /// The name of the version of the function `name` that reads its nodes behind references,
    /// derived unless it is known.
    fn reading(&mut self, name: &str) -> Result<Ident, GenError> {
        let ident = self.derived_name(name, "ref")?;
        if !self.reading.insert(name.to_owned()) {
            return Ok(ident);
        }
        let nodes: Vec<Ident> = {
            let params = self.params(name);
            let nodes = self.nodes(name).into_iter();
            nodes.filter_map(|k| params.get(k).cloned()).collect()
        };
        let Some((function, _)) = self.functions.get(name) else {
            return Err(GenError::Internal(format!("no function {name}")));
        };
        let mut function = function.clone();
        self.refuse_bound(name, &nodes)?;
        self.read_block(&mut function.block, &nodes)?;
        for arg in &mut function.sig.inputs {
            if let Some(node) = param_name(arg).filter(|n| nodes.contains(n)).cloned() {
                *arg = parse_quote!(#node: &Node);
            }
        }
        function.sig.ident = ident.clone();
        let doc = format!("/// `{name}`, which reads the node where it lies.\n");
        // Clippy wants a node of a few bytes by value, but for a function that is always inlined. A
        // resized model's code must not depend on how many bytes its node takes.
        function.attrs = vec![parse_quote!(#[inline(always)])];
        self.push(&doc, &function, FnGroup::Op, false);
        Ok(ident)
    }

    /// Refuses the function `name` when its body binds one of `nodes`, its parameters, again: there
    /// the name is another variable.
    fn refuse_bound(&self, name: &str, nodes: &[Ident]) -> Result<(), GenError> {
        let Some((function, _)) = self.functions.get(name) else {
            return Ok(());
        };
        let bound = in_place_syntax::bound_in(&function.block.stmts);
        match nodes.iter().find(|node| bound.contains(&node.to_string())) {
            Some(node) => Err(GenError::Internal(format!(
                "{name} binds the name {node} of its node again"
            ))),
            None => Ok(()),
        }
    }

    /// Adds `function`, documented by `doc`.
    fn push(&mut self, doc: &str, function: &ItemFn, group: FnGroup, public: bool) {
        let attributes: String = (function.attrs.iter())
            .filter(|attribute| !attribute.path().is_ident("doc"))
            .map(|attribute| token_text(attribute.to_token_stream()) + "\n")
            .collect();
        let visible = if matches!(function.vis, Visibility::Public(_)) {
            "pub "
        } else {
            ""
        };
        let code = format!(
            "{doc}{attributes}{visible}{}{}\n",
            token_text(function.sig.to_token_stream()),
            token_text(function.block.to_token_stream())
        );
        let name = function.sig.ident.to_string();
        self.made.push(FnItem::new(&name, code, group, public));
    }

    /// The name of the version `kind` of the function `name`, which no other function has.
    fn derived_name(&self, name: &str, kind: &str) -> Result<Ident, GenError> {
        let derived = format!("{name}_{kind}");
        if self.functions.contains_key(&derived) {
            return Err(GenError::unsupported(
                format!("a definition printed as {derived}, the name --in_place gives a function"),
                None,
            ));
        }
        Ok(Ident::new(&derived, proc_macro2::Span::call_site()))
    }

    /// The function `expr` calls by its name alone, when the core has it.
    fn callee(&self, expr: &Expr) -> Option<String> {
        let Expr::Path(path) = expr else {
            return None;
        };
        let name = path.path.get_ident()?.to_string();
        self.functions.contains_key(&name).then_some(name)
    }

    /// The body `block` of a function that gives a `NodeOut`, giving the output alone.
    fn out_of_block(&mut self, block: &Block, place: &mut Place) -> Result<Block, GenError> {
        let value = Expr::Block(parse_quote!(#block));
        let out = self.out(&value, place)?;
        Ok(in_place_syntax::block_of(out))
    }
}

/// The name of the parameter `arg`.
fn param_name(arg: &FnArg) -> Option<&Ident> {
    match arg {
        FnArg::Typed(arg) => match &*arg.pat {
            Pat::Ident(name) => Some(&name.ident),
            _ => None,
        },
        FnArg::Receiver(_) => None,
    }
}

/// Whether `ty` is the type `name`.
fn is_type(ty: &Type, name: &str) -> bool {
    matches!(ty, Type::Path(path) if path.path.is_ident(name))
}
