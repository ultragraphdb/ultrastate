// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::IntSet;

use super::CheckCrate;
use super::check_crate_sizes::{MOST, size_reason};
use super::check_crate_values::{Enumerable, ints, used_helpers};
use crate::utils::names::snake;
use crate::utils::wrap::inner_doc;
use crate::{IntStorage, RustType, TypeKind};

/// The checks of α in `alpha_check`, one statement each, and the types it skips, each with the
/// reason.
type Rows = (Vec<String>, Vec<(String, &'static str)>);

impl CheckCrate<'_> {
    /// The files of the module `values` below `src/`: its root, with `alpha_check`, a file per
    /// enumerable type, and the helpers the files call.
    pub(super) fn values_files(&self) -> Vec<(String, String)> {
        let enumerable = self.enumerable();
        let mut files = Vec::new();
        let mut modules = Vec::new();
        for def in self.generated.type_defs() {
            if enumerable.contains_key(def.name()) {
                let module = snake(def.name());
                files.push((
                    format!("values/{module}.rs"),
                    self.type_values(def, &enumerable),
                ));
                modules.push(module);
            }
        }
        let (rows, skipped) = self.rows(&enumerable);
        let text: String = files.iter().map(|(_, t)| t.as_str()).collect();
        let all = used_helpers(&format!("{text}{}", rows.join("\n")));
        if !all.is_empty() {
            files.push(("values/combine.rs".to_owned(), self.combine_file(&all)));
            modules.push("combine".to_owned());
        }
        modules.sort();
        let root = self.values_root(&modules, (&rows, &skipped), &used_helpers(&rows.join("\n")));
        files.insert(0, ("values/mod.rs".to_owned(), root));
        files
    }

    /// The checks of `alpha_check` and the types skipped: `InitNode` for each node id, then
    /// the Booleans, `Int`, `Set`, each type of `enumerable`, and each array and
    /// `Option` the types hold, unless too many or not buildable.
    fn rows(&self, enumerable: &Enumerable) -> Rows {
        let mut rows = Vec::new();
        let mut skipped = Vec::new();
        let nodes = self.cluster.variables().iter().find_map(|(field, ty, _)| {
            match (field == self.cluster.nodes(), ty) {
                (true, RustType::Array(len, _)) => Some(*len),
                _ => None,
            }
        });
        if let Some(len) = nodes {
            let init = if self.generated.integers() == IntStorage::Unsigned {
                "|p| init_node(i64::from(p))"
            } else {
                "init_node"
            };
            rows.push(format!("alpha.init_nodes(oracle, 0..{len}, {init});"));
        }
        if self.is_machine() {
            rows.push("alpha.init_nodes(oracle, 0..1, |_| init_node());".to_owned());
        }
        rows.push("alpha.values(oracle, (\"bool\", None), 2, &[false, true]);".to_owned());
        let range = self.generated.int_range();
        let ints_size = u128::try_from(range.hi() - range.lo() + 1).unwrap_or(u128::MAX);
        if ints_size <= MOST {
            rows.push(format!(
                "alpha.values(oracle, (\"Int\", None), {ints_size}, &({}..={}).collect::<Vec<Int>>());",
                range.lo(),
                range.hi()
            ));
        } else {
            skipped.push(("Int".to_owned(), size_reason(None)));
        }
        if let Some(set) = self.generated.set_values() {
            let values = IntSet::interval(set.lo(), set.hi());
            match subsets_size(values.count()) {
                Some(size) => rows.push(format!(
                    "alpha.values(oracle, (\"Set\", None), {size}, &subsets({}));",
                    ints(&values)
                )),
                None => skipped.push(("Set".to_owned(), size_reason(None))),
            }
        }
        for def in self.generated.type_defs() {
            if enumerable.contains_key(def.name()) {
                rows.push(format!("{}::check(&mut alpha, oracle);", snake(def.name())));
            } else {
                skipped.push((
                    def.name().to_owned(),
                    self.skip_reason(def.name(), enumerable),
                ));
            }
        }
        if !self.is_machine() {
            skipped.push((
                self.cluster.name().to_owned(),
                size_reason(self.state_size()),
            ));
        }
        for ty in self.composites() {
            let name = ty.storage_type().unwrap_or_default();
            match self.rust_values(&ty, enumerable, "") {
                Some((values, size)) if size <= MOST => rows.push(format!(
                    "alpha.values(oracle, (\"{name}\", None), {size}, &{values});"
                )),
                _ => skipped.push((name, size_reason(self.rust_size(&ty)))),
            }
        }
        (rows, skipped)
    }

    /// The arrays and `Option`s the fields of the types and the cluster's variables hold, each
    /// once, outer before inner.
    fn composites(&self) -> Vec<RustType> {
        let mut found = Vec::new();
        for def in self.generated.type_defs() {
            match def.kind() {
                TypeKind::Struct(fields) => {
                    for f in fields {
                        collect(f.ty(), &mut found);
                    }
                }
                TypeKind::Union(variants) => {
                    for f in variants.iter().flat_map(|v| v.fields()) {
                        collect(f.ty(), &mut found);
                    }
                }
                TypeKind::Seq(element, _) => collect(element, &mut found),
                TypeKind::Enum(_) | TypeKind::BitSet(..) => {}
            }
        }
        for (_, ty, _) in self.cluster.variables() {
            collect(ty, &mut found);
        }
        found
    }

    /// An expression for every value of `ty`, and their number, called in the module of the
    /// path `prefix` (`""` for the root of `values`, `"super::"` in a file below it); `None`
    /// for a value the check crate cannot build.
    pub(super) fn rust_values(
        &self,
        ty: &RustType,
        enumerable: &Enumerable,
        prefix: &str,
    ) -> Option<(String, u128)> {
        match ty {
            RustType::Bool => Some(("[false, true]".to_owned(), 2)),
            RustType::Int(range) => {
                let size = u128::try_from(range.hi() - range.lo() + 1).ok()?;
                let values = if size == 1 {
                    format!("[{}]", range.lo())
                } else {
                    format!("{}..={}", range.lo(), range.hi())
                };
                Some((values, size))
            }
            RustType::Enum(name)
            | RustType::Union(name, _)
            | RustType::Struct(name, _)
            | RustType::Subset(name, _)
            | RustType::Seq(name, ..) => {
                let size = u128::try_from(*enumerable.get(name)?).ok()?;
                Some((format!("{prefix}{}::values()", snake(name)), size))
            }
            RustType::Bits(domain) => {
                let values = domain.values().into();
                Some((
                    format!("subsets({})", ints(&values)),
                    subsets_size(values.count())?,
                ))
            }
            RustType::Opt(element) => {
                let (values, size) = self.rust_values(element, enumerable, prefix)?;
                let of = if self.states_int(element) {
                    "::<Int>"
                } else {
                    ""
                };
                Some((format!("options{of}({values})"), size.checked_add(1)?))
            }
            RustType::Array(len, element) => {
                let (values, size) = self.rust_values(element, enumerable, prefix)?;
                let all = size.checked_pow(u32::try_from(*len).ok()?)?;
                let of = if self.states_int(element) { "Int" } else { "_" };
                Some((format!("arrays::<{of}, {len}>({values})"), all))
            }
            RustType::Unknown => None,
        }
    }

    /// Whether the values of an array or `Option` of `element` state the type of their integers:
    /// Rust takes an integer of no stated type for an `i32`, which an unsigned core has none of.
    fn states_int(&self, element: &RustType) -> bool {
        self.generated.integers() == IntStorage::Unsigned && matches!(element, RustType::Int(_))
    }

    /// The root of the module `values`: its `modules`, and `alpha_check` of `rows`, which calls
    /// the helpers `helpers`.
    fn values_root(
        &self,
        modules: &[String],
        (rows, skipped): (&[String], &[(String, &'static str)]),
        helpers: &[&str],
    ) -> String {
        let doc = inner_doc(&format!(
            "Every value of each type of `{}` with at most 2^16 values that this crate can build, \
             and α checked over them and against `InitNode`.",
            self.core
        ));
        let mods: String = modules.iter().map(|m| format!("mod {m};\n")).collect();
        let mut names: Vec<&str> = Vec::new();
        if rows.iter().any(|r| r.contains("init_node")) {
            names.push("init_node");
        }
        if rows.iter().any(|r| r.contains("Vec<Int>")) {
            names.push("Int");
        }
        let core = match names.as_slice() {
            [] => String::new(),
            [one] => format!("use {}::{one};\n", self.core),
            many => format!("use {}::{{{}}};\n", self.core, many.join(", ")),
        };
        let helpers = match helpers {
            [] => String::new(),
            [one] => format!("use self::combine::{one};\n"),
            many => format!("use self::combine::{{{}}};\n", many.join(", ")),
        };
        let (event, events) = if self.is_machine() {
            (
                format!("use {}::Event;\n", self.core),
                "\n/// Every value of `Event`, which the machine's model applies in every state.\n\
                 pub(crate) fn events() -> Vec<Event> {\n    event::values()\n}\n",
            )
        } else {
            (String::new(), "")
        };
        let body: String = rows.iter().map(|r| format!("    {r}\n")).collect();
        let (call, skips) = if skipped.is_empty() {
            (String::new(), String::new())
        } else {
            let lines: String = skipped
                .iter()
                .map(|(name, reason)| format!("    alpha.skip(\"{name}\", \"{reason}\");\n"))
                .collect();
            (
                "    skipped(&mut alpha);\n".to_owned(),
                format!(
                    "\n/// The types not enumerated, each with the reason.\nfn skipped(alpha: &mut \
                     AlphaCheck) {{\n{lines}}}\n"
                ),
            )
        };
        format!(
            "{doc}\n{mods}\n{core}{event}use ultrastate_tla::Oracle;\n\n{helpers}use crate::AlphaCheck;\n\n\
             /// α checked against `InitNode` for each node id and over every value of each type \
             with at most\n/// 2^16 values this crate can build, with the types it does not \
             enumerate and why.\npub(crate) fn alpha_check(oracle: &Oracle) -> AlphaCheck {{\n    \
             let mut alpha = AlphaCheck::default();\n{body}{call}    alpha\n}}\n{events}{skips}"
        )
    }
}

/// `ty` and the arrays and `Option`s inside it, each added to `found` once.
fn collect(ty: &RustType, found: &mut Vec<RustType>) {
    if let RustType::Opt(element) | RustType::Array(_, element) = ty {
        if !found.contains(ty) {
            found.push(ty.clone());
        }
        collect(element, found);
    }
}

/// The number of subsets of `n` values; `None` beyond 2^16.
fn subsets_size(n: u128) -> Option<u128> {
    2_u128
        .checked_pow(u32::try_from(n).ok()?)
        .filter(|size| *size <= MOST)
}
