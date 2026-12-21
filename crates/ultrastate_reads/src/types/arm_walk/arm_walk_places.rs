// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use syn::{Expr, ExprAssign, ItemFn, Member, Pat, UnOp};

use super::ArmWalk;
use crate::types::value_source::ValueSource;

impl ArmWalk<'_> {
    /// An assignment: its value read. It may write a field of a copy of the node, or the item a
    /// place names or a field of it; the parts beside it stay as they were.
    pub(super) fn assign(&mut self, assignment: &ExprAssign) -> ValueSource {
        let _other = self.consume([&*assignment.right]);
        let written = match &*assignment.left {
            Expr::Field(access) if matches!(access.member, Member::Named(_)) => {
                match self.value(&access.base) {
                    ValueSource::Place(_) => !of_a_sequence(&access.member),
                    ValueSource::Node | ValueSource::Other => true,
                    ValueSource::Field(_) | ValueSource::Holds => false,
                }
            }
            Expr::Unary(place) if matches!(place.op, UnOp::Deref(_)) => {
                let place = self.value(&place.expr);
                matches!(place, ValueSource::Place(_) | ValueSource::Other)
            }
            _ => false,
        };
        if !written {
            return self.unknown("an assignment");
        }
        ValueSource::Other
    }

    /// The variable and source that `if let Some(v) = f(&mut a, i)` binds, where `a` is a field of
    /// a copy of the node, or a variable, and `f` is [`PLACE`]. The index is read, and so is a variable's value.
    pub(super) fn place(&mut self, pat: &Pat, expr: &Expr) -> Option<(String, ValueSource)> {
        let Pat::TupleStruct(some) = pat else {
            return None;
        };
        let (true, Some(Pat::Ident(name)), 1) = (
            some.path.is_ident("Some"),
            some.elems.first(),
            some.elems.len(),
        ) else {
            return None;
        };
        let Expr::Call(call) = expr else {
            return None;
        };
        let (Expr::Path(callee), 2) = (&*call.func, call.args.len()) else {
            return None;
        };
        let function = self
            .source
            .function(&callee.path.get_ident()?.to_string())?;
        if !gives_a_place(function) {
            return None;
        }
        let (Some(Expr::Reference(array)), Some(index)) = (call.args.first(), call.args.get(1))
        else {
            return None;
        };
        let source = match (&*array.expr, self.value(&array.expr)) {
            // A field of the node itself, not a part of one.
            (Expr::Field(access), ValueSource::Field(field))
                if self.value(&access.base) == ValueSource::Node =>
            {
                ValueSource::Place(field)
            }
            (Expr::Path(_), source @ (ValueSource::Field(_) | ValueSource::Other)) => {
                self.used(source);
                ValueSource::Other
            }
            _ => return None,
        };
        let _other = self.consume([index]);
        Some((name.ident.to_string(), source))
    }
}

/// The one function through which an arm may write an item of an array without reading the array.
/// `T` has no bound, so its body cannot read an item, and it only passes on the place of one: it
/// neither writes an item nor moves one.
const PLACE: &str = r#"
fn at_mut<T, const L: usize>(a: &mut [T; L], i: i32) -> Option<&mut T> {
    let found = usize::try_from(i).ok().filter(|&k| k < L);
    debug_assert!(found.is_some(), "a key in the function's domain (T3)");
    found.and_then(|k| a.get_mut(k))
}
"#;

/// Whether `member` has the name of a field of a sequence's struct. A write to one changes a part
/// of a sequence, which the comparison of `step` with `Step` takes as one value.
fn of_a_sequence(member: &Member) -> bool {
    matches!(member, Member::Named(name) if name == "len" || name == "items")
}

/// Whether `function` is [`PLACE`], or the one of a core that computes in `i64`, whatever its
/// visibility and documentation.
fn gives_a_place(function: &ItemFn) -> bool {
    [PLACE, &PLACE.replace("i: i32", "i: i64")]
        .into_iter()
        .filter_map(|place| syn::parse_str::<ItemFn>(place).ok())
        .any(|place| function.sig == place.sig && function.block == place.block)
}
