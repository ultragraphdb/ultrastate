// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::Printer;
use crate::types::ir::{Ty, UnionTy};

impl Printer<'_> {
    /// The Rocq type of `ty`, in parentheses where it is an argument and has parts.
    pub(crate) fn ty(&self, ty: &Ty, is_argument: bool) -> String {
        let (text, has_parts) = match ty {
            Ty::Int => ("Z".to_owned(), false),
            Ty::Bool => ("bool".to_owned(), false),
            Ty::Enum(name) | Ty::Record(name) => (name.clone(), false),
            Ty::Union(UnionTy::Message) => ("Message".to_owned(), false),
            Ty::Union(UnionTy::Event) => ("Event".to_owned(), false),
            Ty::Out => ("NodeOut".to_owned(), false),
            Ty::Fun(_, to) => (format!("Z -> {}", self.ty(to, false)), true),
            Ty::Subset(_) => ("Z -> bool".to_owned(), true),
            Ty::SetOf(element) if self.is_list => {
                (format!("list {}", self.ty(element, true)), true)
            }
            Ty::SetOf(element) => (format!("{} -> Prop", self.operand(element)), true),
            Ty::Seq(element) => (format!("list {}", self.ty(element, true)), true),
            Ty::Table(of) => (format!("list {}", self.ty(&of.at_key(), true)), true),
            Ty::Tuple(types) => {
                let first = types.iter().take(1).map(|part| self.operand(part));
                let rest = types.iter().skip(1).map(|part| self.ty(part, true));
                let parts: Vec<String> = first.chain(rest).collect();
                (parts.join(" * "), true)
            }
            Ty::Str | Ty::Empty => {
                let _noted = self.refuse(&format!(
                    "a value of the type {ty:?}, of which nothing tells more"
                ));
                ("REFUSED".to_owned(), false)
            }
        };
        if is_argument && has_parts {
            format!("({text})")
        } else {
            text
        }
    }

    /// The type of the first component, or of the elements of a set: a product needs no
    /// parentheses there, since `*` groups to the left and binds closer than `->`.
    fn operand(&self, ty: &Ty) -> String {
        let is_product = matches!(ty, Ty::Tuple(_));
        self.ty(ty, !is_product && matches!(ty, Ty::Fun(..) | Ty::Subset(_)))
    }
}
