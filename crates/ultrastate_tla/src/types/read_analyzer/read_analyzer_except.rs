// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::{ExceptKey, ExceptUpdate, Expr};
use tla_tools_value::Symbol;

use super::{Frame, ReadAnalyzer};
use crate::TlaType;
use crate::types::read_source::ReadSource;

impl ReadAnalyzer<'_> {
    /// `[base EXCEPT ...]`: the value keeps what the updates leave of `base`, so its source is
    /// that of `base`. Each update's value is read whole, and `@` stands for the old value.
    pub(super) fn except(
        &mut self,
        base: &Expr,
        updates: &[ExceptUpdate],
        ctx: &mut Vec<Frame>,
    ) -> ReadSource {
        let base = self.value(base, ctx);
        for update in updates {
            for key in &update.path {
                if let ExceptKey::Apply(args) = key {
                    self.read_all(args, ctx);
                }
            }
            let at = self.old_value(base, &update.path);
            if let Some(frame) = ctx.last_mut() {
                let _previous = frame.insert(update.at, at);
            }
            let src = self.value(&update.value, ctx);
            self.used(src);
        }
        base
    }

    /// The source of `@` in an update at `path` of a value of source `base`, recording what
    /// the update reads of the part it keeps: a field of `s` updated in part is read unless
    /// [`ReadAnalyzer::kept_apart`] holds; `s`, or a record holding it, updated below its first
    /// level is read whole.
    fn old_value(&mut self, base: ReadSource, path: &[ExceptKey]) -> ReadSource {
        match (base, path) {
            (ReadSource::Node, [ExceptKey::Field(field), rest @ ..]) => {
                if !rest.is_empty() && !self.kept_apart(*field, rest) {
                    self.used(ReadSource::Field(*field));
                }
                ReadSource::Field(*field)
            }
            (ReadSource::Node | ReadSource::Holds, [_]) => base,
            (ReadSource::Node | ReadSource::Holds, _) => {
                let _other = self.whole();
                base
            }
            (ReadSource::Field(_) | ReadSource::Other, _) => base,
        }
    }

    /// Whether a value of the field `field` of `Node`, updated at `path` below it, is in the
    /// field's type whatever the parts the update keeps, as long as they are: each level the
    /// path enters is a function, a tuple or a record without a sentinel, whose membership
    /// holds part by part. A sequence's membership depends on its length, so a path into one
    /// is never kept apart.
    fn kept_apart(&self, field: Symbol, path: &[ExceptKey]) -> bool {
        let Some(mut ty) = self.node.field(field.as_str()).map(crate::Field::ty) else {
            return false;
        };
        for (position, key) in path.iter().enumerate() {
            let next = match (ty, key) {
                (TlaType::Function(function), ExceptKey::Apply(args)) if !args.is_empty() => {
                    Some(function.range())
                }
                (TlaType::Tuple(items), ExceptKey::Apply(args)) if args.len() == 1 => {
                    items.split_first().and_then(|(first, rest)| {
                        rest.iter().all(|item| item == first).then_some(first)
                    })
                }
                (TlaType::Record(record), ExceptKey::Field(name))
                    if record.sentinel().is_none() =>
                {
                    let Some(part) = record.field(name.as_str()) else {
                        return false;
                    };
                    Some(part.ty())
                }
                (
                    TlaType::Bool(_)
                    | TlaType::Int(_)
                    | TlaType::Enum(_)
                    | TlaType::Subset(_)
                    | TlaType::Function(_)
                    | TlaType::Tuple(_)
                    | TlaType::Record(_)
                    | TlaType::Union(_)
                    | TlaType::Seq(_),
                    _,
                ) => return false,
            };
            match next {
                Some(inner) => ty = inner,
                None if position + 1 == path.len() => {}
                None => return false,
            }
        }
        true
    }
}
