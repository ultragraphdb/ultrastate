// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_eval::Value;
use tla_tools_resolve::{DefId, Expr};

use super::Typer;
use super::typer_values::is_record;
use crate::{Refusal, Sentinel, SubsetError};

impl Typer<'_> {
    /// The integer sentinel of the set `what`: the value of `def`, which the part `part = {def}`
    /// of the union `parts` writes; refused if another part holds it. `None` if the value is not
    /// an integer, which leaves the union to be refused as a set of integers.
    pub(super) fn int_sentinel(
        &self,
        ctx: DefId,
        parts: &[&Expr],
        part: &Expr,
        def: DefId,
        what: &str,
    ) -> Result<Option<Sentinel>, SubsetError> {
        let Some(value) = self.single_value(ctx, part) else {
            return Ok(None);
        };
        let Some(int) = value.as_int() else {
            return Ok(None);
        };
        let name = self.model.module().definition_name(def);
        let inside = parts
            .iter()
            .filter(|other| !std::ptr::eq(**other, part))
            .any(|other| {
                self.eval(ctx, other)
                    .is_ok_and(|set| set.contains(&value).unwrap_or(false))
            });
        if inside {
            let refusal = format!("{what}, whose sentinel {name} lies inside its domain");
            return Err(self.refuse(ctx, part, Refusal::UnsupportedType(refusal)));
        }
        Ok(Some(Sentinel::new(name, i64::from(int))))
    }

    /// Refuses the sentinel record of the set `what`, the value of `def`, which the part
    /// `part = {def}` writes beside the record set `record`, unless it is a record outside
    /// `record`.
    pub(super) fn record_sentinel(
        &self,
        ctx: DefId,
        record: &Expr,
        part: &Expr,
        def: DefId,
        what: &str,
    ) -> Result<(), SubsetError> {
        let name = self.model.module().definition_name(def);
        let refuse = |why: &str| {
            let refusal = Refusal::UnsupportedType(format!("{what}, whose sentinel {name} {why}"));
            self.refuse(ctx, part, refusal)
        };
        let Some(value) = self.single_value(ctx, part).filter(is_record) else {
            return Err(refuse("is not a record"));
        };
        let inside = self
            .eval(ctx, record)
            .map_err(|message| refuse(&format!("cannot be compared: {message}")))?
            .contains(&value)
            .map_err(|error| refuse(&format!("cannot be compared: {}", error.0)))?;
        if inside {
            return Err(refuse("lies inside its record set"));
        }
        Ok(())
    }

    /// The one element of the set `part = {D}`, if it evaluates.
    fn single_value(&self, ctx: DefId, part: &Expr) -> Option<Value> {
        let elements = self.eval(ctx, part).ok()?.elements().ok()?;
        match elements.as_ref() {
            [value] => Some(value.clone()),
            _ => None,
        }
    }
}
