// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use syn::{Block, Expr, ExprIf, ExprMatch, ExprStruct, Local, Member, Pat, Stmt, UnOp};

use super::ArmWalk;
use crate::types::value_source::ValueSource;

impl ArmWalk<'_> {
    /// The source of `expr`'s value; records every read on the way.
    pub(super) fn value(&mut self, expr: &Expr) -> ValueSource {
        match expr {
            Expr::Lit(_) => ValueSource::Other,
            Expr::Path(path) => match path.path.get_ident() {
                Some(name) => self.variable(&name.to_string()),
                None => ValueSource::Other,
            },
            Expr::Paren(inner) => self.value(&inner.expr),
            Expr::Group(inner) => self.value(&inner.expr),
            Expr::Reference(inner) if inner.mutability.is_none() => self.value(&inner.expr),
            Expr::Unary(inner) if matches!(inner.op, UnOp::Deref(_)) => self.value(&inner.expr),
            Expr::Unary(inner) => self.consume([&*inner.expr]),
            Expr::Field(access) => {
                let base = self.value(&access.base);
                self.field(base, &access.member)
            }
            Expr::Binary(operation) if is_assignment(&operation.op) => {
                self.unknown("a compound assignment")
            }
            Expr::Binary(operation) => self.consume([&*operation.left, &*operation.right]),
            Expr::Index(access) => self.consume([&*access.expr, &*access.index]),
            Expr::Range(range) => self.consume(range.start.iter().chain(&range.end).map(|e| &**e)),
            Expr::Tuple(items) => self.consume(&items.elems),
            Expr::Array(items) => self.consume(&items.elems),
            Expr::Repeat(array) => self.consume([&*array.expr]),
            Expr::Block(block) if block.label.is_none() => self.block(&block.block),
            Expr::If(choice) => self.choice(choice),
            Expr::Match(cases) => self.cases(cases),
            Expr::Struct(record) => self.record(record),
            Expr::Closure(closure) => {
                let outer = self.scope.len();
                closure.inputs.iter().for_each(|input| self.bind(input));
                let result = self.value(&closure.body);
                self.used(result);
                self.scope.truncate(outer);
                ValueSource::Other
            }
            Expr::Call(call) => self.call(call),
            Expr::MethodCall(call) => {
                let receiver = self.value(&call.receiver);
                self.used(receiver);
                self.consume(&call.args)
            }
            Expr::Assign(assignment) => self.assign(assignment),
            Expr::Macro(call) => self.assertion(&call.mac),
            // Evaluated at compile time, so it names no variable.
            Expr::Const(_) => ValueSource::Other,
            _ => self.unknown("an expression"),
        }
    }

    /// Reads the values of `exprs`; what is made of them carries nothing more of the node.
    pub(super) fn consume<'e>(&mut self, exprs: impl IntoIterator<Item = &'e Expr>) -> ValueSource {
        for expr in exprs {
            let source = self.value(expr);
            self.used(source);
        }
        ValueSource::Other
    }

    /// The source of the variable `name`; a name not in scope is a constant's.
    fn variable(&self, name: &str) -> ValueSource {
        let found = self.scope.iter().rev().find(|(known, _)| known == name);
        found.map_or(ValueSource::Other, |(_, source)| source.clone())
    }

    /// The source of the member `member` of a value of source `base`.
    fn field(&mut self, base: ValueSource, member: &Member) -> ValueSource {
        match (base, member) {
            (ValueSource::Node, Member::Named(name)) => ValueSource::Field(name.to_string()),
            (ValueSource::Field(field) | ValueSource::Place(field), _) => ValueSource::Field(field),
            (ValueSource::Other, _) => ValueSource::Other,
            (base @ (ValueSource::Node | ValueSource::Holds), _) => {
                self.used(base);
                ValueSource::Other
            }
        }
    }

    /// The source of the block's value.
    pub(super) fn block(&mut self, block: &Block) -> ValueSource {
        let outer = self.scope.len();
        let mut result = ValueSource::Other;
        for (position, statement) in block.stmts.iter().enumerate() {
            match statement {
                Stmt::Local(local) => self.local(local),
                Stmt::Expr(expr, None) if position + 1 == block.stmts.len() => {
                    result = self.value(expr);
                }
                Stmt::Expr(expr, _) => {
                    let _dropped = self.value(expr);
                }
                Stmt::Item(_) => {
                    let _other = self.unknown("an item in a block");
                }
                Stmt::Macro(call) => {
                    let _unit = self.assertion(&call.mac);
                }
            }
        }
        self.scope.truncate(outer);
        result
    }

    fn local(&mut self, local: &Local) {
        let Some(init) = &local.init else {
            let _other = self.unknown("a variable without a value");
            return;
        };
        if init.diverge.is_some() {
            let _other = self.unknown("let ... else");
        }
        let source = self.value(&init.expr);
        let pat = match &local.pat {
            Pat::Type(typed) => &*typed.pat,
            pat => pat,
        };
        match pat {
            Pat::Ident(name) if name.subpat.is_none() && name.by_ref.is_none() => {
                self.scope.push((name.ident.to_string(), source));
            }
            pat => {
                self.used(source);
                self.bind(pat);
            }
        }
    }

    /// `if`: the condition read, the branches merged. `if let` reads what it takes apart, but for
    /// a place to write to.
    fn choice(&mut self, choice: &ExprIf) -> ValueSource {
        let outer = self.scope.len();
        match &*choice.cond {
            Expr::Let(binding) => match self.place(&binding.pat, &binding.expr) {
                Some(place) => self.scope.push(place),
                None => {
                    let _other = self.consume([&*binding.expr]);
                    self.bind(&binding.pat);
                }
            },
            cond => {
                let _other = self.consume([cond]);
            }
        }
        let then = self.block(&choice.then_branch);
        self.scope.truncate(outer);
        match &choice.else_branch {
            Some((_, otherwise)) => {
                let otherwise = self.value(otherwise);
                self.merge(then, otherwise)
            }
            None => ValueSource::Other,
        }
    }

    /// `match`: the value matched and the guards read, the arms merged.
    fn cases(&mut self, cases: &ExprMatch) -> ValueSource {
        let _matched = self.consume([&*cases.expr]);
        let outer = self.scope.len();
        let mut result: Option<ValueSource> = None;
        for arm in &cases.arms {
            self.bind(&arm.pat);
            if let Some((_, guard)) = &arm.guard {
                let _guard = self.consume([&**guard]);
            }
            let source = self.value(&arm.body);
            self.scope.truncate(outer);
            result = Some(match result {
                None => source,
                Some(before) => self.merge(before, source),
            });
        }
        result.unwrap_or(ValueSource::Other)
    }

    /// A struct: a field of the node placed in it is read; the node placed in it makes it hold
    /// the node.
    fn record(&mut self, record: &ExprStruct) -> ValueSource {
        if record.rest.is_some() {
            return self.unknown("a struct update");
        }
        let mut holds = false;
        for field in &record.fields {
            match self.value(&field.expr) {
                ValueSource::Node => holds = true,
                source => self.used(source),
            }
        }
        if holds {
            ValueSource::Holds
        } else {
            ValueSource::Other
        }
    }

    /// The source of a value that is `left` or `right`: their common source, or else neither, both
    /// then read.
    fn merge(&mut self, left: ValueSource, right: ValueSource) -> ValueSource {
        if left == right {
            return left;
        }
        self.used(left);
        self.used(right);
        ValueSource::Other
    }
}

/// Whether `op` writes to its left side.
fn is_assignment(op: &syn::BinOp) -> bool {
    use syn::BinOp::{
        AddAssign, BitAndAssign, BitOrAssign, BitXorAssign, DivAssign, MulAssign, RemAssign,
        ShlAssign, ShrAssign, SubAssign,
    };
    matches!(
        op,
        AddAssign(_)
            | SubAssign(_)
            | MulAssign(_)
            | DivAssign(_)
            | RemAssign(_)
            | BitXorAssign(_)
            | BitAndAssign(_)
            | BitOrAssign(_)
            | ShlAssign(_)
            | ShrAssign(_)
    )
}
