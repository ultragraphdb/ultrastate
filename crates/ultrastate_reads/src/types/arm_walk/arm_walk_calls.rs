// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use syn::punctuated::Punctuated;
use syn::{Expr, ExprCall, ExprLit, Lit, Macro, Token};

use super::{ArmWalk, Scope};
use crate::types::core_source::parameters;
use crate::types::value_source::ValueSource;

impl ArmWalk<'_> {
    /// The source of a call's value. A function of the core is followed into its body; a
    /// constructor or an associated function reads its arguments; any other is not known.
    pub(super) fn call(&mut self, call: &ExprCall) -> ValueSource {
        let Expr::Path(callee) = &*call.func else {
            return self.unknown("a call of a value");
        };
        let Some(name) = callee.path.get_ident().map(ToString::to_string) else {
            return self.consume(&call.args);
        };
        if name.starts_with(char::is_uppercase) {
            return self.consume(&call.args);
        }
        if self.scope.iter().any(|(known, _)| *known == name) {
            return self.unknown("a call of a variable");
        }
        let source = self.source;
        let Some(function) = source.function(&name) else {
            return self.unknown(&format!("the function {name}"));
        };
        let Some(names) = parameters(function).filter(|names| names.len() == call.args.len())
        else {
            return self.unknown(&format!("the signature of {name}"));
        };
        if self.entered.contains(&name) {
            return self.unknown(&format!("the recursion of {name}"));
        }
        let args: Vec<ValueSource> = call.args.iter().map(|arg| self.value(arg)).collect();
        let scope: Scope = names.into_iter().zip(args).collect();
        let outer = std::mem::replace(&mut self.scope, scope);
        self.entered.push(name);
        let result = self.block(&function.block);
        let _left = self.entered.pop();
        self.scope = outer;
        result
    }

    /// `assert!` or `debug_assert!`: its arguments read. Any other macro is not known, nor is one
    /// whose text may name a variable in braces.
    pub(super) fn assertion(&mut self, call: &Macro) -> ValueSource {
        let known = ["assert", "debug_assert"];
        let args = call.parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated);
        match args {
            Ok(args)
                if known.iter().any(|name| call.path.is_ident(name))
                    && !args.iter().any(captures) =>
            {
                self.consume(&args)
            }
            Ok(_) | Err(_) => self.unknown("a macro"),
        }
    }
}

/// Whether `arg` is a text with a brace.
fn captures(arg: &Expr) -> bool {
    matches!(arg, Expr::Lit(ExprLit { lit: Lit::Str(text), .. }) if text.value().contains('{'))
}
