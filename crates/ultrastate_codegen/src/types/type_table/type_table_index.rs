// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::TlaType;

use super::type_table_dense_code::{count_of, is_contiguous};
use super::type_table_names::{index_names, locals};
use crate::types::variant_digits::VariantDigits;
use crate::types::variant_index::VariantIndex;
use crate::utils::code::{bare, paren, uses, variant};
use crate::utils::names::snake;
use crate::{GenError, RustType, TypeField, TypeTable, TypeVariant};

impl TypeTable {
    /// The inherent `impl` of the union `of`: `COUNT`, `index` and its inverse `from_index`, by
    /// mixed-radix arithmetic over the dense indexes of the fields, so no table of values is
    /// needed. Its variants follow each other in declaration order. `index` numbers a variant
    /// whose fields are integers of domains without gaps in its arm, and any other through a
    /// method of its own, which keeps `index` short; `from_index` likewise.
    ///
    /// # Errors
    /// [`GenError::Unsupported`] when the union has more than 2^20 values, naming their number,
    /// or a field holds a tagged union or a set of other than integers, naming the field.
    pub fn index_impl(&self, of: &str) -> Result<String, GenError> {
        let count = self.indexed_count(of)?;
        let mut offset: i64 = 0;
        let (mut to_index, mut from_index, mut methods) = (Vec::new(), Vec::new(), Vec::new());
        let mut partial = false;
        let variants = self.union_variants(of)?;
        let names = index_names(variants);
        let at_index = &names.decode;
        for (v, own) in variants.iter().zip(&names.per_variant) {
            let arms = self.variant_index(of, (v, variants), own, offset)?;
            to_index.push(arms.to_arm);
            from_index.push(arms.from_arm);
            methods.extend(arms.methods);
            partial |= arms.partial;
            offset = offset.saturating_add(arms.count);
        }
        let arms = from_index.join("\n");
        // A sequence's `try_from_items` gives `None` at no position below `COUNT`: checked once.
        let decode = if partial {
            format!(
                "let found = Self::{at_index}(i);\n        debug_assert!(found.is_some() || i >= \
                 Self::COUNT, \"a value at every position below COUNT\");\n        found\n    }}\n\n    \
                 /// The value of `{of}` at position `i`; `None` from `{of}::COUNT` on.\n    \
                 fn {at_index}(i: usize) -> Option<Self> {{\n        match i {{\n{arms}\n            _ => None,\n        }}"
            )
        } else {
            format!("match i {{\n{arms}\n            _ => None,\n        }}")
        };
        Ok(format!(
            "impl {of} {{\n    /// The number of values of `{of}`.\n    pub const COUNT: usize = {count};\n\n    \
             /// The position of `self` among all values of `{of}`, in `0..{of}::COUNT`: a mixed-radix\n    \
             /// number over the domains of its fields. `None` for a value outside `{of}`.\n    \
             #[must_use]\n    pub fn index(self) -> Option<usize> {{\n        let i = match self {{\n{}\n        }};\n        \
             i.and_then(|i| usize::try_from(i).ok())\n    }}\n\n    \
             /// The value of `{of}` at position `i`, the inverse of `index`. `None` from `{of}::COUNT` on.\n    \
             #[must_use]\n    pub fn from_index(i: usize) -> Option<Self> {{\n        {decode}\n    }}\n{}}}\n",
            to_index.join("\n"),
            methods.concat(),
        ))
    }

    /// The arms of the variant `v` of the union `of`, of the variants `all`, whose values start
    /// at position `offset`. An integer field of a domain without gaps is checked up front and
    /// numbered by its offset; a variant with any other field is numbered and decoded by two
    /// methods of its own, named `names`, which keep `index` and `from_index` short.
    fn variant_index(
        &self,
        of: &str,
        (v, all): (&TypeVariant, &[TypeVariant]),
        names: &(String, String),
        offset: i64,
    ) -> Result<VariantIndex, GenError> {
        let dense = self.is_dense(of, v)?;
        let at = if offset == 0 && !dense { "i" } else { "r" };
        let VariantDigits {
            mut terms,
            binds,
            digits,
            checks,
            radix,
        } = self.variant_digits(of, v, at)?;
        if offset != 0 {
            terms.insert(0, offset.to_string());
        }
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
        let partial = value.contains('?');
        let bound = variant(of, v.tag(), &binds.join(", "));
        let (to_arm, from_arm, methods) = if dense {
            dense_arms(
                of,
                (v, all),
                names,
                (&bound, &index, &value),
                (offset, &range),
            )
        } else {
            let arm = if digits.is_empty() || offset == 0 {
                value
            } else {
                format!("{{ let r = i - {offset}; {value} }}")
            };
            (
                format!("            {bound} => {index},"),
                format!("            {range} => {arm},"),
                Vec::new(),
            )
        };
        Ok(VariantIndex {
            to_arm,
            from_arm,
            count: radix,
            methods,
            partial,
        })
    }

    /// Whether the variant `v` of the union `of` has a field other than an integer of a domain
    /// without gaps.
    fn is_dense(&self, of: &str, v: &TypeVariant) -> Result<bool, GenError> {
        for field in v.fields() {
            let contiguous = matches!(
                (field.ty(), self.field_type(of, v.tag(), field)?),
                (RustType::Int(_), TlaType::Int(domain)) if is_contiguous(domain)
            );
            if !contiguous {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The fields of the variant `v` of the union `of` in its index, decoded from the position
    /// named `r`. The last field is the lowest digit.
    fn variant_digits(
        &self,
        of: &str,
        v: &TypeVariant,
        r: &str,
    ) -> Result<VariantDigits, GenError> {
        let mut out = VariantDigits {
            radix: 1,
            ..VariantDigits::default()
        };
        for (field, x) in v.fields().iter().zip(locals(v.fields())).rev() {
            let tla = self.field_type(of, v.tag(), field)?;
            let (len, radix) = (count_of(tla)?, out.radix);
            let f = snake(field.name());
            let (term, digit) = match (field.ty(), tla) {
                (RustType::Int(_), TlaType::Int(domain)) if is_contiguous(domain) => {
                    let (lo, hi) = (domain.lower().unwrap_or(0), domain.upper().unwrap_or(0));
                    out.checks.push(format!("({lo}..={hi}).contains(&{x})"));
                    let pos = match lo {
                        0 => format!("i32::from({x})"),
                        l if l < 0 => format!("(i32::from({x}) + {})", -l),
                        l => format!("(i32::from({x}) - {l})"),
                    };
                    (pos, format!("digit({r}, {radix}, {len}, {lo})"))
                }
                _ => {
                    let code = self.dense_index((field.ty(), tla), &field.ty().load(&x), 0)?;
                    let value = self.dense_value((field.ty(), tla), (r, radix, len), 0)?;
                    (paren(&code), value)
                }
            };
            out.terms.push(if radix == 1 {
                term
            } else {
                format!("{term} * {radix}")
            });
            out.digits.push(format!("{f}: {digit}"));
            out.binds.push(if f == x { f } else { format!("{f}: {x}") });
            out.radix = radix.checked_mul(len).ok_or_else(|| GenError::Range {
                what: format!("the variant {} has more values than i64 counts", v.tag()),
                location: None,
            })?;
        }
        out.terms.reverse();
        out.binds.reverse();
        out.digits.reverse();
        out.checks.reverse();
        Ok(out)
    }

    /// The TLA+ type of the field `field` of the variant `tag` of the union `of`.
    pub(super) fn field_type(
        &self,
        of: &str,
        tag: &str,
        field: &TypeField,
    ) -> Result<&TlaType, GenError> {
        self.unions
            .get(of)
            .and_then(|union| union.variant(tag))
            .and_then(|variant| variant.fields().iter().find(|f| f.name() == field.name()))
            .map(ultrastate_tla::Field::ty)
            .ok_or_else(|| {
                GenError::Internal(format!("no TLA+ type of {of}.{tag}.{}", field.name()))
            })
    }
}

/// The arms and methods of the variant `v` of the union `of`, of the variants `all`, numbered by
/// `index` and decoded by `value` in methods of its own, named `name` and `at`; its values start
/// at `offset` and fill `range`. `bound` binds its fields. A variant of one value that `value`
/// reads no position for is decoded without one.
fn dense_arms(
    of: &str,
    (v, all): (&TypeVariant, &[TypeVariant]),
    (name, at): &(String, String),
    (bound, index, value): (&str, &str, &str),
    (offset, range): (i64, &str),
) -> (String, String, Vec<String>) {
    let others: Vec<String> = (all.iter())
        .filter(|w| w.tag() != v.tag())
        .map(|w| variant(of, w.tag(), if w.fields().is_empty() { "" } else { ".." }))
        .collect();
    let other_arm = if others.is_empty() {
        String::new()
    } else {
        format!("            {} => None,\n", others.join(" | "))
    };
    let tag = v.tag();
    let method = format!(
        "\n    /// The position of `self` among all values of `{of}` when its tag is `{tag}`; `None` \
         for a\n    /// value outside `{of}` or of another tag.\n    fn {name}(self) -> \
         Option<i32> {{\n        match self {{\n            {bound} => {index},\n{other_arm}        \
         }}\n    }}\n"
    );
    let (doc, param, r) = if !uses(value, "r") {
        ("The one value", "", String::new())
    } else if offset == 0 {
        ("The value", "r: usize", "i".to_owned())
    } else {
        ("The value", "r: usize", format!("i - {offset}"))
    };
    let place = if param.is_empty() {
        ""
    } else {
        " at position `r` among those values"
    };
    let at_method = format!(
        "\n    /// {doc} of `{of}` tagged `{tag}`{place}.\n    fn {at}({param}) -> Option<Self> \
         {{\n        {value}\n    }}\n"
    );
    let pattern = variant(of, tag, "..");
    (
        format!("            {pattern} => self.{name}(),"),
        format!("            {range} => Self::{at}({r}),"),
        vec![method, at_method],
    )
}
