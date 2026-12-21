// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Code that reads nodes by value, reading them behind references.

use syn::visit_mut::{self, VisitMut};
use syn::{Block, Expr, Ident, Macro, parse_quote};

use super::InPlace;
use super::in_place_syntax::{identifiers, is_variable};
use crate::GenError;

/// Rewrites the uses of the variables `nodes`, which are references to nodes: a field is read
/// through the reference, a function of the core that takes the node takes the reference, unless a
/// node is small, and any other use copies the node.
struct Reader<'a, 'f> {
    in_place: &'a mut InPlace<'f>,
    nodes: &'a [Ident],
    failure: Option<GenError>,
}

impl InPlace<'_> {
    /// `expr`, in which the variables `nodes` are references to nodes.
    pub(super) fn read(&mut self, expr: &Expr, nodes: &[Ident]) -> Result<Expr, GenError> {
        let mut read = expr.clone();
        let mut reader = Reader {
            in_place: self,
            nodes,
            failure: None,
        };
        reader.visit_expr_mut(&mut read);
        reader.failure.map_or(Ok(read), Err)
    }

    /// Rewrites `block`, in which the variables `nodes` are references to nodes.
    pub(super) fn read_block(
        &mut self,
        block: &mut Block,
        nodes: &[Ident],
    ) -> Result<(), GenError> {
        let mut reader = Reader {
            in_place: self,
            nodes,
            failure: None,
        };
        reader.visit_block_mut(block);
        reader.failure.map_or(Ok(()), Err)
    }
}

impl Reader<'_, '_> {
    fn is_node(&self, expr: &Expr) -> bool {
        self.nodes.iter().any(|node| is_variable(expr, node))
    }

    /// Passes the nodes among `args` to the function `name` by reference, and calls the version of
    /// it that takes them so.
    fn call(&mut self, name: &str, call: &mut syn::ExprCall) {
        let nodes = self.in_place.nodes(name);
        for (k, arg) in call.args.iter_mut().enumerate() {
            if nodes.contains(&k) {
                if !self.is_node(arg) {
                    self.visit_expr_mut(arg);
                    *arg = parse_quote!(&#arg);
                }
            } else {
                self.visit_expr_mut(arg);
            }
        }
        match self.in_place.reading(name) {
            Ok(reading) => *call.func = parse_quote!(#reading),
            Err(error) => self.failure = Some(error),
        }
    }
}

impl VisitMut for Reader<'_, '_> {
    fn visit_expr_mut(&mut self, expr: &mut Expr) {
        if self.is_node(expr) {
            *expr = parse_quote!(*#expr);
            return;
        }
        if let Expr::Field(field) = expr
            && self.is_node(&field.base)
        {
            return;
        }
        if let Expr::Reference(shared) = expr
            && shared.mutability.is_none()
            && self.is_node(&shared.expr)
        {
            *expr = (*shared.expr).clone();
            return;
        }
        if let Expr::MethodCall(call) = expr
            && self.is_node(&call.receiver)
        {
            call.args
                .iter_mut()
                .for_each(|arg| self.visit_expr_mut(arg));
            return;
        }
        if let Expr::Call(call) = expr
            && let Some(name) = self.in_place.callee(&call.func)
            && !self.in_place.small_node
            && !self.in_place.nodes(&name).is_empty()
        {
            self.call(&name, call);
            return;
        }
        visit_mut::visit_expr_mut(self, expr);
    }

    /// The text of a macro is not parsed, so one that names a node is refused.
    fn visit_macro_mut(&mut self, call: &mut Macro) {
        let names = identifiers(call);
        if self
            .nodes
            .iter()
            .any(|node| names.contains(&node.to_string()))
        {
            self.failure = Some(GenError::Internal("a macro that reads the node".to_owned()));
        }
    }
}
