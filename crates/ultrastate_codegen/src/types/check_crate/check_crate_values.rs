// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeMap;

use ultrastate_tla::{TlaType, UnionType};

use super::CheckCrate;
use super::check_crate_sizes::MOST;
use super::check_crate_structs::{CANDIDATES, bitset_values, seq_values, struct_values};
use crate::utils::code::constructor_name;
use crate::utils::names::{cite, snake, variant_name};
use crate::utils::wrap::inner_doc;
use crate::{RustType, SetElement, TypeDef, TypeKind, TypeVariant};

/// The types the check crate enumerates, by name, each with its number of values.
pub(super) type Enumerable = BTreeMap<String, usize>;

/// The helpers of `values/combine.rs`, by name, that combine values into values of a set, an
/// array or an `Option`.
pub(super) const HELPERS: [&str; 5] = ["subsets", "sets", "sequences", "arrays", "options"];

impl CheckCrate<'_> {
    /// The types whose every value the check crate builds, with at most 2^16 values: the enums
    /// and unions a definition names whose fields hold values it builds, the structs whose
    /// fields do and the sequence structs whose items do, each with at most [`CANDIDATES`]
    /// candidate values, and the bitset structs of a product of ranges or of a union it builds.
    pub(super) fn enumerable(&self) -> Enumerable {
        let mut enumerable = Enumerable::new();
        // A type may use one defined after it, as a struct does a sequence struct: repeat until
        // no type joins.
        loop {
            let before = enumerable.len();
            for def in self.generated.type_defs() {
                let Some(count) = self
                    .def_size(def.name())
                    .filter(|n| *n <= MOST)
                    .and_then(|n| usize::try_from(n).ok())
                else {
                    continue;
                };
                if !enumerable.contains_key(def.name()) && self.builds(def, &enumerable) {
                    let _new = enumerable.insert(def.name().to_owned(), count);
                }
            }
            if enumerable.len() == before {
                return enumerable;
            }
        }
    }

    /// Whether the check crate builds every value of `def` from the types of `enumerable`.
    fn builds(&self, def: &TypeDef, enumerable: &Enumerable) -> bool {
        match (def.kind(), self.tla_types.get(def.name())) {
            (TypeKind::Enum(_), Some(TlaType::Enum(_))) => true,
            (TypeKind::Union(variants), Some(TlaType::Union(union))) => variants
                .iter()
                .all(|v| variant_fields(v, union, enumerable).is_some()),
            (TypeKind::Struct(fields), Some(TlaType::Record(record))) => self
                .combinations(fields, Some(record), enumerable)
                .is_some_and(|n| n <= CANDIDATES),
            (TypeKind::Struct(fields), None) => self
                .combinations(fields, None, enumerable)
                .is_some_and(|n| n <= CANDIDATES),
            (TypeKind::Seq(element, held), _) => self
                .seq_candidates(element, held, enumerable)
                .is_some_and(|(_, n)| n <= CANDIDATES),
            (TypeKind::BitSet(element, _), _) => match element {
                SetElement::Union(union) => enumerable.contains_key(union),
                SetElement::Tuple(_) => true,
            },
            _ => false,
        }
    }

    /// The file `values/<type>.rs` of the enumerable type `def`: every value of the type, and
    /// the check of α over them.
    pub(super) fn type_values(&self, def: &TypeDef, enumerable: &Enumerable) -> String {
        let name = def.name();
        let count = enumerable.get(name).copied().unwrap_or_default();
        let (body, set) = match (def.kind(), self.tla_types.get(name)) {
            (TypeKind::Union(variants), Some(TlaType::Union(union))) => {
                let candidates: Vec<Vec<String>> = variants
                    .iter()
                    .map(|v| self.variant_candidates(v, union, enumerable))
                    .collect::<Option<_>>()
                    .unwrap_or_default();
                (union_values(name, variants, &candidates), Some(name))
            }
            (TypeKind::Enum(values), _) => (enum_values(name, values), Some(name)),
            (TypeKind::Struct(fields), Some(TlaType::Record(record))) => (
                self.struct_candidates(fields, Some(record), enumerable)
                    .map(|c| struct_values(name, &c))
                    .unwrap_or_default(),
                record.name(),
            ),
            (TypeKind::Struct(fields), None) => (
                self.struct_candidates(fields, None, enumerable)
                    .map(|c| struct_values(name, &c))
                    .unwrap_or_default(),
                None,
            ),
            (TypeKind::Seq(element, held), _) => (
                self.seq_candidates(element, held, enumerable)
                    .map(|(items, _)| seq_values(name, &items, held.capacity()))
                    .unwrap_or_default(),
                None,
            ),
            (TypeKind::BitSet(element, _), _) => (
                bitset_values(name, element, enumerable).unwrap_or_default(),
                None,
            ),
            _ => (String::new(), None),
        };
        let doc = inner_doc(&format!(
            "Every value of `{name}` ({}), and α checked over them.",
            cite(def.location())
        ));
        // The oracle does not apply a definition the configuration replaces. One the core does
        // not read is another module's, whatever its name.
        let mut replaced = self.replacements.iter().filter(|r| r.in_core());
        let set = set.filter(|set| !replaced.any(|r| r.name() == *set));
        let (what, set) = match set {
            Some(set) => ("TLA+ set", format!("Some(\"{set}\")")),
            None => ("type", "None".to_owned()),
        };
        format!(
            "{doc}\nuse {core}::{name};\nuse ultrastate_tla::Oracle;\n\n{uses}use crate::AlphaCheck;\n\n\
             /// Checks α over every value of `{name}`, whose {what} has {count} values.\n\
             pub(super) fn check(alpha: &mut AlphaCheck, oracle: &Oracle) {{\n    \
             alpha.values(oracle, (\"{name}\", {set}), {count}, &values());\n}}\n\n{body}",
            core = self.core,
            uses = helper_uses(&body)
        )
    }
}

/// The body of the file of the enum `name` of the strings `values`: `values()`, each variant.
fn enum_values(name: &str, values: &[String]) -> String {
    let items: Vec<String> = values
        .iter()
        .map(|v| format!("{name}::{}", variant_name(v)))
        .collect();
    format!(
        "/// Every value of `{name}`, in declaration order.\npub(super) fn values() -> Vec<{name}> \
         {{\n    vec![{}]\n}}\n",
        items.join(", ")
    )
}

/// The body of the file of the union `name` of `variants`: `values()`, and a function per
/// variant that adds each value its checked constructor accepts of the combinations of the
/// variant's `candidates`, one expression per field.
fn union_values(name: &str, variants: &[TypeVariant], candidates: &[Vec<String>]) -> String {
    let mut calls = String::new();
    let mut fns = String::new();
    for (v, fields) in variants.iter().zip(candidates) {
        let function = format!("{}_values", snake(&variant_name(v.tag())));
        calls.push_str(&format!("    {function}(&mut all);\n"));
        let args: Vec<String> = (0..fields.len()).map(|i| format!("x{i}")).collect();
        let depth = fields.len();
        let constructor = format!("{name}::{}", constructor_name(v.tag()));
        let add = if fields.is_empty() {
            format!("all.push({constructor}());")
        } else {
            format!("all.extend({constructor}({}));", args.join(", "))
        };
        let mut body = format!("{}{add}\n", "    ".repeat(depth + 1));
        for (i, values) in fields.iter().enumerate().rev() {
            let pad = "    ".repeat(i + 1);
            body = match single(values) {
                Some(value) => format!("{pad}let x{i} = {value};\n{body}"),
                None => format!("{pad}for x{i} in {values} {{\n{body}{pad}}}\n"),
            };
        }
        fns.push_str(&format!(
            "\n/// The values of `{name}` tagged `{tag}`.\nfn {function}(all: &mut Vec<{name}>) \
             {{\n{body}}}\n",
            tag = v.tag()
        ));
    }
    let values = format!(
        "/// Every value of `{name}`, variant by variant in declaration order.\npub(super) fn \
         values() -> Vec<{name}> {{\n    let mut all = Vec::new();\n{calls}    all\n}}\n"
    );
    values + &fns
}

/// For each field of the variant `v` of `union`, an expression that yields each of its values,
/// and their number; `None` when a field holds a value the check crate cannot build.
pub(super) fn variant_fields(
    v: &TypeVariant,
    union: &UnionType,
    enumerable: &Enumerable,
) -> Option<Vec<(String, u128)>> {
    let typed = union.variant(v.tag())?;
    v.fields()
        .iter()
        .map(|f| {
            let tla = typed.fields().iter().find(|t| t.name() == f.name())?;
            field_values(tla.ty(), f.ty(), enumerable)
        })
        .collect()
}

/// An expression that yields each value of the TLA+ type `tla`, stored as `rust`, and the number
/// it yields; `None` for a value the check crate cannot build. A sequence struct yields every
/// sequence it holds, those of the other types that share it included, which the checked
/// constructor of the value that holds it refuses. A sequence of at most one value is an
/// `Option`.
pub(super) fn field_values(
    tla: &TlaType,
    rust: &RustType,
    enumerable: &Enumerable,
) -> Option<(String, u128)> {
    match (tla, rust) {
        (TlaType::Int(domain), RustType::Int(_)) => {
            Some((ints(domain.values()), tla.cardinality()?))
        }
        (TlaType::Bool(values), RustType::Bool) => {
            let values: Vec<String> = values.iter().map(ToString::to_string).collect();
            Some((format!("[{}]", values.join(", ")), tla.cardinality()?))
        }
        (TlaType::Enum(_), RustType::Enum(name))
        | (TlaType::Union(_), RustType::Union(name, _))
        | (TlaType::Record(_), RustType::Struct(name, _))
        | (TlaType::Subset(_), RustType::Subset(name, _))
        | (TlaType::Seq(_), RustType::Seq(name, ..)) => {
            let count = u128::try_from(*enumerable.get(name)?).ok()?;
            Some((format!("super::{}::values()", snake(name)), count))
        }
        (TlaType::Subset(element), RustType::Bits(_)) => {
            if let TlaType::Int(domain) = &**element {
                let subsets = format!("subsets({})", ints(domain.values()));
                Some((subsets, tla.cardinality()?))
            } else {
                None
            }
        }
        (TlaType::Seq(seq), RustType::Opt(element)) if seq.capacity() == 1 => {
            let (values, count) = field_values(seq.element(), element, enumerable)?;
            Some((format!("options({values})"), count.checked_add(1)?))
        }
        (TlaType::Function(function), RustType::Array(len, element)) => {
            let (values, count) = field_values(function.range(), element, enumerable)?;
            let count = count.checked_pow(u32::try_from(*len).ok()?)?;
            Some((format!("arrays::<_, {len}>({values})"), count))
        }
        _ => None,
    }
}

/// The helpers of `values/combine.rs` that `code` calls.
pub(super) fn used_helpers(code: &str) -> Vec<&'static str> {
    HELPERS
        .into_iter()
        .filter(|h| {
            [format!("{h}("), format!("{h}::<")].iter().any(|call| {
                code.match_indices(call.as_str()).any(|(at, _)| {
                    !code[..at].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_')
                })
            })
        })
        .collect()
}

/// The `use` of the helpers of `values/combine.rs` that `code` calls.
fn helper_uses(code: &str) -> String {
    match used_helpers(code).as_slice() {
        [] => String::new(),
        [one] => format!("use super::combine::{one};\n"),
        many => format!("use super::combine::{{{}}};\n", many.join(", ")),
    }
}

/// The one value of `values` when it is an array literal of one element: a loop over it is a
/// binding.
fn single(values: &str) -> Option<&str> {
    let inner = values.strip_prefix('[')?.strip_suffix(']')?;
    (!inner.contains(',')).then_some(inner)
}

/// The integers `values`, ascending, as a range when they are consecutive and more than one,
/// else as an array.
pub(super) fn ints(values: &[i64]) -> String {
    match (values.first(), values.last()) {
        (Some(lo), Some(hi))
            if values.len() > 1 && usize::try_from(hi - lo).ok() == Some(values.len() - 1) =>
        {
            format!("{lo}..={hi}")
        }
        _ => format!(
            "[{}]",
            values
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}
