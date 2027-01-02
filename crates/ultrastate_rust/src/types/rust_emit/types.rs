// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Emits `src/types.rs` with `Int`, `Set`, bounded sequence structs, enums, and records.

use super::types_inductive::{domain_check_expr, emit_inductives, emit_node_out};
use super::{fill_expr_for, rust_type_for};
use crate::{CoreDomains, CoreShape, FieldDomain, PrintedSpec, RustGenError};

const HEADER: &str = "\
// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the \"License\").
// SPDX-License-Identifier: Apache-2.0

//! Types for the generated core.

";

const SET_IMPL_TMPL: &str = "\
/// Raw bitmask storage for bounded finite sets.
pub type SetBits = {BITS};

/// Bounded finite subset of an integer range stored as a bitmask.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Set(SetBits);

impl Set {
    /// Empty set.
    pub const EMPTY: Self = Self(0);

    /// Constructs a set from raw bits within `width` members.
    #[must_use]
    pub const fn try_new(bits: SetBits, width: usize) -> Option<Self> {
        let mask = if width >= SetBits::BITS as usize {
            SetBits::MAX
        } else {
            (1 as SetBits) << width
        };
        let valid_mask = if width >= SetBits::BITS as usize { mask } else { mask - 1 };
        if bits & !valid_mask == 0 { Some(Self(bits)) } else { None }
    }

    /// Raw bit representation.
    #[must_use]
    pub const fn bits(self) -> SetBits { self.0 }

    /// Tests whether `x` is a member of this set over `lo..lo+width`.
    #[must_use]
    pub fn contains(self, lo: i64, width: usize, x: i64) -> bool {
        match x.checked_sub(lo).and_then(|d| usize::try_from(d).ok()) {
            Some(idx) if idx < width => (self.0 & ((1 as SetBits) << idx)) != 0,
            Some(_) | None => false,
        }
    }

    /// Returns a copy with `x` added if `x` lies in `lo..lo+width`.
    #[must_use]
    pub fn with(self, lo: i64, width: usize, x: i64) -> Self {
        match x.checked_sub(lo).and_then(|d| usize::try_from(d).ok()) {
            Some(idx) if idx < width => Self(self.0 | ((1 as SetBits) << idx)),
            Some(_) | None => self,
        }
    }

    /// Returns a copy with `x` removed if `x` lies in `lo..lo+width`.
    #[must_use]
    pub fn without(self, lo: i64, width: usize, x: i64) -> Self {
        match x.checked_sub(lo).and_then(|d| usize::try_from(d).ok()) {
            Some(idx) if idx < width => Self(self.0 & !((1 as SetBits) << idx)),
            Some(_) | None => self,
        }
    }

    /// Returns a copy with `x`'s membership set to `present` if `x` lies in `lo..lo+width`.
    #[must_use]
    pub fn set_to(self, lo: i64, width: usize, x: i64, present: bool) -> Self {
        if present {
            self.with(lo, width, x)
        } else {
            self.without(lo, width, x)
        }
    }

    /// Builds a set from a predicate over `lo..=hi`.
    #[must_use]
    pub fn from_pred<F: FnMut(i64) -> bool>(lo: i64, hi: i64, mut pred: F) -> Self {
        let mut bits: SetBits = 0;
        let mut idx = 0usize;
        let mut x = lo;
        while x <= hi && idx < SetBits::BITS as usize {
            if pred(x) {
                bits |= (1 as SetBits) << idx;
            }
            if x == hi {
                break;
            }
            idx += 1;
            x += 1;
        }
        Self(bits)
    }

    /// Cardinality of this set.
    #[must_use]
    pub fn count(self) -> i64 {
        i64::from(self.0.count_ones())
    }

    /// Whether this set contains strictly more than half of `n` members.
    #[must_use]
    pub fn is_majority(self, n: i64) -> bool {
        n < 2 * self.count()
    }

    /// Whether every bit in `self` is also set in `other`.
    #[must_use]
    pub const fn is_subset_of(self, other: Self) -> bool {
        (self.0 & !other.0) == 0
    }
}

";

pub(super) fn derive_attr(derive_ord: bool) -> &'static str {
    if derive_ord {
        "#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]"
    } else {
        "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]"
    }
}

pub(super) fn emit_types(
    spec: &PrintedSpec,
    shape: &CoreShape,
    domains: &CoreDomains,
    derive_ord: bool,
) -> Result<String, RustGenError> {
    let mut out = String::from(HEADER);
    emit_int_and_set(&mut out, domains, derive_ord);
    emit_seq_types(&mut out, domains, derive_ord);
    emit_enums(&mut out, domains, derive_ord);
    emit_records(&mut out, spec, domains, derive_ord)?;
    emit_inductives(&mut out, shape, domains, derive_ord)?;
    emit_node_out(&mut out, shape, domains, derive_ord);
    Ok(out)
}

fn emit_int_and_set(out: &mut String, domains: &CoreDomains, derive_ord: bool) {
    let int_ty = domains.int_width().as_rust();
    out.push_str(&format!(
        "/// Narrowest signed integer covering all domain values.\n\
         pub type Int = {int_ty};\n\n\
         /// Narrows an intermediate `i64` value into [`Int`].\n\
         #[inline]\n\
         pub(crate) fn narrow(x: i64) -> Int {{\n\
             let converted = Int::try_from(x);\n\
             debug_assert!(converted.is_ok(), \"value outside Int domain\");\n\
             converted.unwrap_or(0)\n\
         }}\n\n"
    ));
    if let Some(sw) = domains.set_width() {
        let tmpl = SET_IMPL_TMPL.replace("{BITS}", sw.as_rust()).replace(
            "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]",
            derive_attr(derive_ord),
        );
        out.push_str(&tmpl);
    }
}

fn emit_seq_types(out: &mut String, domains: &CoreDomains, derive_ord: bool) {
    for (name, max_len, (elem_ty, fill)) in super::collect_seq_structs(domains) {
        emit_seq_struct(out, &name, &elem_ty, max_len, &fill, derive_ord);
    }
}

pub(super) fn emit_seq_struct(
    out: &mut String,
    name: &str,
    elem_ty: &str,
    max_len: usize,
    fill: &str,
    derive_ord: bool,
) {
    let derive = derive_attr(derive_ord);
    out.push_str(&format!(
        "/// Bounded sequence storing canonical filler slots beyond `len`.\n\
         {derive}\n\
         pub struct {name} {{\n\
             pub(crate) items: [{elem_ty}; {max_len}],\n\
             pub(crate) len: usize,\n\
         }}\n\n\
         impl {name} {{\n\
             /// Empty sequence.\n\
             pub const EMPTY: Self = Self {{ items: [{fill}; {max_len}], len: 0 }};\n\n\
             /// Builds a sequence from a slice, keeping unused trailing slots canonical.\n\
             #[must_use]\n\
             pub fn try_from_slice(slice: &[{elem_ty}]) -> Option<Self> {{\n\
                 if slice.len() > {max_len} {{\n\
                     return None;\n\
                 }}\n\
                 let mut seq = Self::EMPTY;\n\
                 seq.items[..slice.len()].copy_from_slice(slice);\n\
                 seq.len = slice.len();\n\
                 Some(seq)\n\
             }}\n\n\
             /// Appends one element when space remains.\n\
             #[must_use]\n\
             pub fn push(mut self, value: {elem_ty}) -> Self {{\n\
                 debug_assert!(self.len < {max_len}, \"sequence capacity exceeded\");\n\
                 if self.len < {max_len} {{\n\
                     self.items[self.len] = value;\n\
                     self.len += 1;\n\
                 }}\n\
                 self\n\
             }}\n\n\
             /// Prepends one element (matching Rocq `cons`) when space remains.\n\
             #[must_use]\n\
             pub fn push_front(mut self, value: {elem_ty}) -> Self {{\n\
                 debug_assert!(self.len < {max_len}, \"sequence capacity exceeded\");\n\
                 if self.len < {max_len} {{\n\
                     let mut idx = self.len;\n\
                     while idx > 0 {{\n\
                         self.items[idx] = self.items[idx - 1];\n\
                         idx -= 1;\n\
                     }}\n\
                     self.items[0] = value;\n\
                     self.len += 1;\n\
                 }}\n\
                 self\n\
             }}\n\n\
             /// Active elements of this sequence.\n\
             #[must_use]\n\
             pub fn as_slice(&self) -> &[{elem_ty}] {{\n\
                 &self.items[..self.len]\n\
             }}\n\n\
             /// Number of active elements.\n\
             #[must_use]\n\
             pub const fn len(&self) -> usize {{ self.len }}\n\n\
             /// Whether this sequence holds no elements.\n\
             #[must_use]\n\
             pub const fn is_empty(&self) -> bool {{ self.len == 0 }}\n\
         }}\n\n"
    ));
}

fn emit_enums(out: &mut String, domains: &CoreDomains, derive_ord: bool) {
    let derive = derive_attr(derive_ord);
    for (name, variants) in domains.all_enums() {
        out.push_str(&format!(
            "/// Fieldless enum `{name}`.\n\
             {derive}\n\
             pub enum {name} {{\n"
        ));
        for v in variants {
            let rv = domains.names().rust_variant(name, v);
            out.push_str(&format!("    /// Variant `{v}`.\n    {rv},\n"));
        }
        out.push_str("}\n\n");
        if let Some(first) = variants.first() {
            let rv = domains.names().rust_variant(name, first);
            out.push_str(&format!(
                "impl {name} {{\n    /// Canonical filler variant.\n    pub const FILL: Self = Self::{rv};\n}}\n\n"
            ));
        }
    }
}

fn emit_records(
    out: &mut String,
    spec: &PrintedSpec,
    domains: &CoreDomains,
    derive_ord: bool,
) -> Result<(), RustGenError> {
    let derive = derive_attr(derive_ord);
    for (name, fields) in domains.all_records() {
        let opt_info = opt_record_info(spec, domains, name)?;
        out.push_str(&format!(
            "/// Record `{name}`.\n\
             {derive}\n\
             pub struct {name} {{\n"
        ));
        for (fname, dom) in fields {
            let rf = domains.names().rust_field(name, fname);
            let ty = rust_type_for(dom, domains);
            out.push_str(&format!("    pub(crate) {rf}: {ty},\n"));
        }
        out.push_str(&format!(
            "}}\n\nimpl {name} {{\n    /// Canonical filler value.\n    pub const FILL: Self = Self {{\n"
        ));
        for (fname, dom) in fields {
            let rf = domains.names().rust_field(name, fname);
            let fill = match opt_info.as_ref().and_then(|(_, vals)| vals.get(fname)) {
                Some(v) => v.to_rust_expr(domains, "")?,
                None => fill_expr_for(dom, domains),
            };
            out.push_str(&format!("        {rf}: {fill},\n"));
        }
        out.push_str("    };\n\n");
        emit_record_try_new(out, domains, name, fields, opt_info.as_ref())?;
        for (fname, dom) in fields {
            let rf = domains.names().rust_field(name, fname);
            let ty = rust_type_for(dom, domains);
            out.push_str(&format!(
                "    /// Field `{fname}`.\n\
                 #[must_use]\n\
                 pub const fn {rf}(&self) -> {ty} {{ self.{rf} }}\n\n"
            ));
        }
        out.push_str("}\n\n");
    }
    Ok(())
}

type OptRecordInfo = (
    String,
    std::collections::BTreeMap<String, super::absent::ConstVal>,
);

fn opt_record_info(
    spec: &PrintedSpec,
    domains: &CoreDomains,
    name: &str,
) -> Result<Option<OptRecordInfo>, RustGenError> {
    let Some(opt) = domains.opt_record(name) else {
        return Ok(None);
    };
    match opt {
        FieldDomain::OptRecord {
            flag, absent_const, ..
        } => Ok(Some((
            flag.clone(),
            super::absent::eval_record_const_fields(spec, domains, name, absent_const)?,
        ))),
        FieldDomain::IntRange { .. }
        | FieldDomain::Bool
        | FieldDomain::Enum(_)
        | FieldDomain::Record(_)
        | FieldDomain::Inductive(_)
        | FieldDomain::Fun { .. }
        | FieldDomain::Set { .. }
        | FieldDomain::Set2D { .. }
        | FieldDomain::Seq { .. }
        | FieldDomain::Table { .. } => Ok(None),
    }
}

fn emit_record_try_new(
    out: &mut String,
    domains: &CoreDomains,
    name: &str,
    fields: &[(String, FieldDomain)],
    opt_info: Option<&OptRecordInfo>,
) -> Result<(), RustGenError> {
    let params: Vec<String> = fields
        .iter()
        .map(|(f, d)| {
            format!(
                "{}: {}",
                domains.names().rust_field(name, f),
                rust_type_for(d, domains)
            )
        })
        .collect();
    out.push_str(&format!(
        "    /// Checked constructor enforcing all field domains.\n\
         #[must_use]\n\
         pub fn try_new({}) -> Option<Self> {{\n",
        params.join(", ")
    ));
    if let Some((flag, vals)) = opt_info {
        let flag_rf = domains.names().rust_field(name, flag);
        if vals.get(flag) != Some(&super::absent::ConstVal::Bool(false)) {
            return Err(RustGenError::at(
                name,
                format!("absent constant flag `{flag}` must evaluate to `false`"),
            ));
        }
        out.push_str(&format!("        if !{flag_rf} {{\n"));
        for (fname, _) in fields {
            if fname != flag {
                let rf = domains.names().rust_field(name, fname);
                let expected = vals
                    .get(fname)
                    .ok_or_else(|| {
                        RustGenError::at(name, format!("absent constant missing field `{fname}`"))
                    })?
                    .to_rust_expr(domains, "")?;
                out.push_str(&format!(
                    "            if {rf} != {expected} {{ return None; }}\n"
                ));
            }
        }
        out.push_str("        } else {\n");
        for (fname, dom) in fields {
            if fname != flag {
                let rf = domains.names().rust_field(name, fname);
                if let Some(cond) = domain_check_expr(&rf, dom) {
                    out.push_str(&format!("            if !({cond}) {{ return None; }}\n"));
                }
            }
        }
        out.push_str("        }\n");
    } else {
        for (fname, dom) in fields {
            let rf = domains.names().rust_field(name, fname);
            if let Some(cond) = domain_check_expr(&rf, dom) {
                out.push_str(&format!("        if !({cond}) {{ return None; }}\n"));
            }
        }
    }
    let field_names: Vec<String> = fields
        .iter()
        .map(|(f, _)| domains.names().rust_field(name, f))
        .collect();
    out.push_str(&format!(
        "        Some(Self {{ {} }})\n    }}\n\n",
        field_names.join(", ")
    ));
    Ok(())
}
