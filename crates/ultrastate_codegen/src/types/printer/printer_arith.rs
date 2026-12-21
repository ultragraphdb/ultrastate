// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::{DefId, Expr};

use super::{Printed, Printer};
use crate::types::env::Env;
use crate::utils::code::{bare, is_untyped, paren};
use crate::{GenError, IntRange, RustType};

/// The bitsets' widest possible domain: `Cardinality` of a `Set` never exceeds it.
const MAX_SET_BITS: i64 = 64;

impl Printer<'_> {
    /// A standard operator of `Integers` or `FiniteSets` applied to `args`, with the values its
    /// result may take; refused when an intermediate may leave `i32`.
    pub(crate) fn std_op(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        name: &str,
        args: &[Expr],
        env: &mut Env,
    ) -> Result<Printed, GenError> {
        match name {
            "+" | "-" | "*" | "<" | ">" | "\\leq" | "\\geq" => {
                let (a, ar) = self.int_operand(ctx, expr, args, 0, env)?;
                let (b, br) = self.int_operand(ctx, expr, args, 1, env)?;
                let (op, range) = match name {
                    "+" => ("+", ar.add(&br)),
                    "-" => ("-", ar.sub(&br)),
                    "*" => ("*", ar.mul(&br)),
                    "<" => return Ok(compare(&a, "<", &b)),
                    ">" => return Ok(compare(&a, ">", &b)),
                    "\\leq" => return Ok(compare(&a, "<=", &b)),
                    _ => return Ok(compare(&a, ">=", &b)),
                };
                let code = format!("{} {op} {}", paren(&a), paren(&b));
                self.checked(ctx, expr, code, range)
            }
            "%" | "\\div" => {
                let (a, ar) = self.int_operand(ctx, expr, args, 0, env)?;
                let (b, br) = self.int_operand(ctx, expr, args, 1, env)?;
                let (method, range) = if name == "%" {
                    ("rem_euclid", ar.rem(&br))
                } else {
                    ("div_euclid", ar.div(&br))
                };
                // A method on literals alone does not compile: `7.rem_euclid(3)` has no type.
                let code = if is_untyped(&a) {
                    format!("i32::{method}({}, {})", bare(&a), bare(&b))
                } else {
                    format!("{}.{method}({})", paren(&a), bare(&b))
                };
                if br.lo() < 1 {
                    return Err(GenError::Range {
                        what: format!("`{code}`, whose divisor may be zero or negative"),
                        location: Some(self.at(ctx, expr)),
                    });
                }
                self.checked(ctx, expr, code, range)
            }
            "-." => {
                let (a, ar) = self.int_operand(ctx, expr, args, 0, env)?;
                self.checked(ctx, expr, format!("-{}", paren(&a)), ar.neg())
            }
            "Cardinality" => self.cardinality(ctx, expr, args, env),
            ".." => Err(self.refuse(
                ctx,
                expr,
                "a range a..b other than the set of a bound or of a set filter",
            )),
            other => Err(self.refuse(
                ctx,
                expr,
                &format!("the standard operator {other}, which is not in TLA-core here"),
            )),
        }
    }

    /// `Cardinality` of a set: of a `Set` through `card`, of a bitset struct through `len`.
    fn cardinality(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        args: &[Expr],
        env: &mut Env,
    ) -> Result<Printed, GenError> {
        let set = self.arg(ctx, expr, args, 0)?;
        let (s, ty) = self.ex(ctx, set, env, None)?;
        self.check_whole(ctx, set, &ty, "Cardinality of")?;
        if let RustType::Subset(name, _) = &ty {
            let count = i64::try_from(self.table.set_count(name)?).unwrap_or(i64::MAX);
            return Ok((
                format!("i32::try_from({}.len()).unwrap_or(i32::MAX)", paren(&s)),
                RustType::Int(IntRange::new(0, count)),
            ));
        }
        let RustType::Bits(domain) = &ty else {
            return Err(self.refuse(ctx, expr, "Cardinality of other than a bitset"));
        };
        let bits = i64::try_from(domain.len()).unwrap_or(MAX_SET_BITS);
        Ok((
            format!("card({})", bare(&s)),
            RustType::Int(IntRange::new(0, bits)),
        ))
    }

    /// The `index`th of `args` as an integer, with its values.
    fn int_operand(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        args: &[Expr],
        index: usize,
        env: &mut Env,
    ) -> Result<(String, IntRange), GenError> {
        let (code, ty) = self.ex(ctx, self.arg(ctx, expr, args, index)?, env, None)?;
        match ty.range() {
            Some(range) => Ok((code, range)),
            None => Err(self.refuse(ctx, expr, "arithmetic on other than integers")),
        }
    }

    /// `code` as an integer of `range`, refused when the range may leave `i32`.
    fn checked(
        &self,
        ctx: DefId,
        expr: &Expr,
        code: String,
        range: Option<IntRange>,
    ) -> Result<Printed, GenError> {
        let storage = self.table.storage();
        match range.filter(|range| storage.computes(range)) {
            Some(range) => Ok((code, RustType::Int(range))),
            None => Err(GenError::Range {
                what: format!("`{code}` may take values outside {}", storage.compute()),
                location: Some(self.at(ctx, expr)),
            }),
        }
    }
}

/// The comparison `a op b`.
fn compare(a: &str, op: &str, b: &str) -> Printed {
    (format!("{} {op} {}", paren(a), paren(b)), RustType::Bool)
}
