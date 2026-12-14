// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::types::variant_index::VariantIndex;
use crate::utils::code::{bare, variant};
use crate::utils::names::snake;
use crate::{GenError, TypeTable, TypeVariant};

impl TypeTable {
    /// The inherent `impl` of the union `of`: `COUNT`, `index` and its inverse `from_index`, by
    /// mixed-radix arithmetic over the domains of the fields, so no table of values is needed.
    ///
    /// # Errors
    /// - [`GenError::Unsupported`] when a field is not an integer of a contiguous domain;
    /// - [`GenError::Range`] when the union has more values than `i32` counts.
    pub fn index_impl(&self, of: &str) -> Result<String, GenError> {
        let mut offset: i64 = 0;
        let (mut to_index, mut from_index) = (Vec::new(), Vec::new());
        for v in self.union_variants(of)? {
            let arms = self.variant_index(of, v, offset)?;
            to_index.push(arms.to_arm);
            from_index.push(arms.from_arm);
            offset = offset
                .checked_add(arms.count)
                .filter(|count| i32::try_from(*count).is_ok())
                .ok_or_else(|| GenError::Range {
                    what: format!("{of} has more values than i32 counts"),
                    location: None,
                })?;
        }
        Ok(format!(
            "impl {of} {{\n    /// The number of values of `{of}`.\n    pub const COUNT: usize = {offset};\n\n    \
             /// The position of `self` among all values of `{of}`, in `0..{of}::COUNT`: a mixed-radix\n    \
             /// number over the domains of its fields. `None` for a value outside `{of}`.\n    \
             #[must_use]\n    pub fn index(self) -> Option<usize> {{\n        let i = match self {{\n{}\n        }};\n        \
             i.and_then(|i| usize::try_from(i).ok())\n    }}\n\n    \
             /// The value of `{of}` at position `i`, the inverse of `index`. `None` from `{of}::COUNT` on.\n    \
             #[must_use]\n    pub fn from_index(i: usize) -> Option<Self> {{\n        match i {{\n{}\n            _ => None,\n        }}\n    }}\n}}\n",
            to_index.join("\n"),
            from_index.join("\n")
        ))
    }

    /// The arms of the variant `v` of the union `of`, whose values start at position `offset`.
    /// The last field is the lowest digit.
    fn variant_index(
        &self,
        of: &str,
        v: &TypeVariant,
        offset: i64,
    ) -> Result<VariantIndex, GenError> {
        let (mut terms, mut binds, mut digits, mut checks) =
            (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let mut radix: i64 = 1;
        for field in v.fields().iter().rev() {
            let (lo, hi) = self.contiguous(v.tag(), field.name())?;
            let len = hi - lo + 1;
            let x = snake(field.name());
            let pos = match lo {
                0 => format!("i32::from({x})"),
                l if l < 0 => format!("(i32::from({x}) + {})", -l),
                l => format!("(i32::from({x}) - {l})"),
            };
            terms.push(if radix == 1 {
                pos
            } else {
                format!("{pos} * {radix}")
            });
            let r = if offset == 0 { "i" } else { "r" };
            digits.push(format!("{x}: digit({r}, {radix}, {len}, {lo})"));
            checks.push(format!("({lo}..={hi}).contains(&{x})"));
            binds.push(x);
            radix = radix.checked_mul(len).ok_or_else(|| GenError::Range {
                what: format!("the variant {} has more values than i64 counts", v.tag()),
                location: None,
            })?;
        }
        if offset != 0 {
            terms.push(offset.to_string());
        }
        terms.reverse();
        binds.reverse();
        digits.reverse();
        checks.reverse();
        let sum = if terms.is_empty() {
            "0".to_owned()
        } else {
            bare(&terms.join(" + "))
        };
        // The sum is computed only for a value inside the domains, where it fits in `i32`.
        let index = if checks.is_empty() {
            format!("Some({sum})")
        } else {
            format!(
                "if {} {{ Some({sum}) }} else {{ None }}",
                checks.join(" && ")
            )
        };
        let value = format!("Some({})", variant(of, v.tag(), &digits.join(", ")));
        let range = if radix == 1 {
            offset.to_string()
        } else {
            format!("{offset}..={}", offset + radix - 1)
        };
        let arm = if digits.is_empty() || offset == 0 {
            value
        } else {
            format!("{{ let r = i - {offset}; {value} }}")
        };
        Ok(VariantIndex {
            to_arm: format!(
                "            {} => {index},",
                variant(of, v.tag(), &binds.join(", "))
            ),
            from_arm: format!("            {range} => {arm},"),
            count: radix,
        })
    }

    /// The least and greatest value of the integer field `field` of the variant `tag`, whose
    /// values have no gap.
    fn contiguous(&self, tag: &str, field: &str) -> Result<(i64, i64), GenError> {
        let values = self.field_values(tag, field).unwrap_or_default();
        let (Some(lo), Some(hi)) = (values.iter().min(), values.iter().max()) else {
            return Err(GenError::unsupported(
                format!("an index over {tag}.{field}, which is not an integer"),
                None,
            ));
        };
        let len = i64::try_from(values.len()).unwrap_or(i64::MAX);
        if len != hi - lo + 1 {
            return Err(GenError::unsupported(
                format!("an index over {tag}.{field}, whose domain has gaps"),
                None,
            ));
        }
        Ok((*lo, *hi))
    }
}
