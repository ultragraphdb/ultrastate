// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::CheckCrate;
use crate::utils::code::{case_name, case_variant};
use crate::utils::names::{cite, snake, variant_name};
use crate::utils::wrap::inner_doc;
use crate::{IntStorage, SetElement, TypeDef, TypeField, TypeKind, TypeVariant};

/// The names a file of α of the type `name`, defined by `def`, imports from the core: the type,
/// and for a union the enum of its variants and the storage types their fields name.
fn union_imports(def: &TypeDef, name: &str) -> String {
    let TypeKind::Union(variants) = def.kind() else {
        return name.to_owned();
    };
    let mut names = vec![name.to_owned(), case_name(name)];
    for f in variants.iter().flat_map(TypeVariant::fields) {
        let ty = f.ty().storage_type().unwrap_or_default();
        let named = ty
            .split(|c: char| !c.is_alphanumeric() && c != '_')
            .filter(|w| w.starts_with(|c: char| c.is_ascii_uppercase()) && *w != "Option");
        names.extend(named.map(str::to_owned));
    }
    names.sort();
    names.dedup();
    match names.as_slice() {
        [one] => one.clone(),
        _ => format!("{{{}}}", names.join(", ")),
    }
}

/// The signature of `Alpha::alpha` in an `impl` block, `oracle` the name of its parameter.
fn signature(oracle: &str) -> String {
    format!("    fn alpha(&self, {oracle}: &Oracle) -> Result<Value, OracleError> {{\n")
}

/// The imports of a file of the module `alpha` that implements a trait for `names` of `core`.
fn imports(core: &str, names: &str, traits: &str) -> String {
    format!(
        "use {core}::{names};\nuse ultrastate_tla::{{Oracle, OracleError, Value}};\n\nuse crate::{traits};\n\n"
    )
}

impl CheckCrate<'_> {
    /// The files of the module `alpha` below `src/`: its root, with α of the integers, Booleans,
    /// sets of integers, arrays and `Option`s, a file per type of the core, and a file for the
    /// cluster's state.
    pub(super) fn alpha_files(&self) -> Vec<(String, String)> {
        let defs = self.generated.type_defs();
        let state = snake(self.cluster.name());
        let mut modules: Vec<String> = defs.iter().map(|d| snake(d.name())).collect();
        modules.push(state.clone());
        let mut files = vec![("alpha/mod.rs".to_owned(), self.alpha_root(&modules))];
        for (def, module) in defs.iter().zip(&modules) {
            files.push((format!("alpha/{module}.rs"), self.type_alpha(def)));
        }
        files.push((format!("alpha/{state}.rs"), self.state_alpha()));
        files
    }

    /// The root of the module `alpha`: its modules `modules`, and α of the integers, Booleans,
    /// sets of integers, arrays and `Option`s.
    fn alpha_root(&self, modules: &[String]) -> String {
        let doc = inner_doc(&format!(
            "α: each type of `{}` as its `tla-rs` value, one module per type, and α of the \
             integers, Booleans, sets of integers, functions and sequences the types hold.",
            self.core
        ));
        let mods: String = modules.iter().map(|m| format!("mod {m};\n")).collect();
        let int = if self.generated.int_type() == "i32" {
            "/// An integer as itself.\nimpl Alpha for Int {\n".to_owned()
                + &signature("_")
                + "        Ok(Value::Int(*self))\n    }\n}\n"
        } else if self.generated.integers() == IntStorage::Unsigned {
            WIDE_INTS.to_owned()
        } else {
            "/// An integer as stored, as itself.\nimpl Alpha for Int {\n".to_owned()
                + &signature("_")
                + "        Ok(Value::Int(i32::from(*self)))\n    }\n}\n\n\
                   /// An integer as computed, as itself.\nimpl Alpha for i32 {\n"
                + &signature("_")
                + "        Ok(Value::Int(*self))\n    }\n}\n"
        };
        format!(
            "{doc}\n{mods}\n{}{PRIMITIVES}\n{int}",
            imports(&self.core, "{Int, Set}", "Alpha")
        )
    }

    /// The file of α of the type `def`.
    fn type_alpha(&self, def: &TypeDef) -> String {
        let name = def.name();
        let oracle = "oracle".to_owned();
        let (oracle, body, fns) = match def.kind() {
            TypeKind::Struct(fields) => (oracle, struct_body(fields), String::new()),
            TypeKind::Enum(values) => (oracle, enum_body(name, values), String::new()),
            TypeKind::Union(variants) => {
                let free = oracle_name(variants);
                let (body, fns) = union_body(name, variants, &free);
                (free, body, fns)
            }
            TypeKind::Seq(..) => (oracle, SEQ_BODY.to_owned(), String::new()),
            TypeKind::BitSet(element, _) => (oracle, bitset_body(element), String::new()),
        };
        let what = match def.kind() {
            TypeKind::Struct(_) => "the record of its fields",
            TypeKind::Enum(_) => "its string",
            TypeKind::Union(_) => "the record of its tag and fields",
            TypeKind::Seq(..) => "the sequence of its items",
            TypeKind::BitSet(..) => "the set of its elements",
        };
        let doc = inner_doc(&format!(
            "α of `{name}` ({}): {what}.",
            cite(def.location())
        ));
        let names = union_imports(def, name);
        format!(
            "{doc}\n{}impl Alpha for {name} {{\n{}{body}    }}\n}}\n{fns}",
            imports(&self.core, &names, "Alpha"),
            signature(&oracle)
        )
    }

    /// The file of α of the cluster's state: α of each variable, in declaration order, and the
    /// check that α's inverse gives each variable back.
    fn state_alpha(&self) -> String {
        let name = self.cluster.name();
        let vars = self.cluster.variables();
        let tla: Vec<String> = vars.iter().map(|(_, _, t)| format!("`{t}`")).collect();
        let doc = inner_doc(&format!(
            "α of `{name}`, the state of `{}.tla`: α of {}, in the order the specification \
             declares them, and whether α's inverse gives each back.",
            self.cluster.source_module(),
            tla.join(", ")
        ));
        let values: String = vars
            .iter()
            .map(|(field, _, _)| format!("            self.{field}().alpha(oracle)?,\n"))
            .collect();
        let slots: Vec<String> = (0..vars.len()).map(|i| format!("v{i}")).collect();
        let decoded: Vec<String> = (vars.iter().zip(&slots))
            .map(|((field, _, _), slot)| format!("self.{field}().decoded_from({slot})"))
            .collect();
        let decoded = match decoded.as_slice() {
            [one] => one.clone(),
            all => format!("Ok({}?)", all.join("? && ")),
        };
        format!(
            "{doc}\nuse std::sync::Arc;\n\nuse {core}::{name};\nuse ultrastate_tla::{{Oracle, \
             OracleError, Value}};\n\nuse crate::{{Alpha, AlphaState, Decode, DecodeError}};\n\n\
             impl AlphaState for {name} {{\n    fn alpha_state(&self, oracle: &Oracle) -> \
             Result<Arc<[Value]>, OracleError> {{\n        Ok(Arc::from(vec![\n{values}        \
             ]))\n    }}\n\n    fn state_decoded_from(&self, state: &[Value]) -> Result<bool, \
             DecodeError> {{\n        let [{slots}] = state else {{\n            return \
             Ok(false);\n        }};\n        {decoded}\n    }}\n}}\n",
            core = self.states(),
            slots = slots.join(", ")
        )
    }
}

/// α of the integers of a core that computes in `i64`. `tla-rs` holds an integer as an `i32`, as the
/// model's integers are.
const WIDE_INTS: &str = "/// An integer as stored, as itself.
impl Alpha for Int {
    fn alpha(&self, _: &Oracle) -> Result<Value, OracleError> {
        narrow(i32::try_from(u64::from(*self)).ok(), self)
    }
}

/// An integer as computed, as itself.
impl Alpha for i64 {
    fn alpha(&self, _: &Oracle) -> Result<Value, OracleError> {
        narrow(i32::try_from(*self).ok(), self)
    }
}

/// The integer `n`, or the error that `tla-rs` holds no integer `of`.
fn narrow(n: Option<i32>, of: &impl core::fmt::Display) -> Result<Value, OracleError> {
    n.map(Value::Int)
        .ok_or_else(|| OracleError::Value(format!(\"{of}, past the integers of tla-rs\")))
}
";

/// α of the Booleans, sets of integers, arrays and `Option`s.
const PRIMITIVES: &str = "/// A Boolean as itself.
impl Alpha for bool {
    fn alpha(&self, _: &Oracle) -> Result<Value, OracleError> {
        Ok(Value::Bool(*self))
    }
}

/// A set of integers as the set of the positions of its bits, over every bit of `Set`.
impl Alpha for Set {
    fn alpha(&self, oracle: &Oracle) -> Result<Value, OracleError> {
        let members = (0_i32..)
            .zip(0..Set::BITS)
            .filter(|(_, bit)| (*self >> bit) & 1 == 1)
            .map(|(x, _)| Value::Int(x))
            .collect();
        oracle.set(members)
    }
}

/// A function over `0..N` as the function from each index to α of its element.
impl<T: Alpha, const N: usize> Alpha for [T; N] {
    fn alpha(&self, oracle: &Oracle) -> Result<Value, OracleError> {
        let pairs = (0_i32..)
            .zip(self)
            .map(|(k, x)| Ok((Value::Int(k), x.alpha(oracle)?)))
            .collect::<Result<Vec<_>, OracleError>>()?;
        oracle.function(pairs)
    }
}

/// A sequence of at most one element as `<<>>` or `<<x>>`.
impl<T: Alpha> Alpha for Option<T> {
    fn alpha(&self, oracle: &Oracle) -> Result<Value, OracleError> {
        let items = self
            .iter()
            .map(|x| x.alpha(oracle))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Value::tuple(items))
    }
}
";

/// The body of α of a sequence struct: the sequence of its items.
const SEQ_BODY: &str = "        let items = self
            .iter()
            .map(|x| x.alpha(oracle))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Value::tuple(items))
";

/// The body of α of a struct of `fields`: the record of each field, named as the
/// specification names it.
fn struct_body(fields: &[TypeField]) -> String {
    let entries: String = fields
        .iter()
        .map(|f| {
            format!(
                "            (\"{}\", self.{}().alpha(oracle)?),\n",
                f.name(),
                snake(f.name())
            )
        })
        .collect();
    format!("        Ok(oracle.record(vec![\n{entries}        ]))\n")
}

/// The body of α of the enum `name` of the strings `values`.
fn enum_body(name: &str, values: &[String]) -> String {
    let arms: String = values
        .iter()
        .map(|v| format!("            {name}::{} => \"{v}\",\n", variant_name(v)))
        .collect();
    format!("        Ok(oracle.string(match self {{\n{arms}        }}))\n")
}

/// The body of α of the union `name` of `variants`, which binds each variant's fields, read
/// through `case`, and passes them to the function of its tag, and those functions, each the
/// record of its tag and fields. `oracle` is the name of the oracle, which no field takes.
fn union_body(name: &str, variants: &[TypeVariant], oracle: &str) -> (String, String) {
    let mut arms = String::new();
    let mut fns = String::new();
    for v in variants {
        let fields = v.fields();
        let names: Vec<String> = fields.iter().map(|f| snake(f.name())).collect();
        let function = format!("{}_record", snake(&variant_name(v.tag())));
        let (args, params) = match names.as_slice() {
            [] => (String::new(), String::new()),
            [one] => (
                format!(", {one}"),
                format!(", {one}: {}", storage(&fields[..1])),
            ),
            many => (
                format!(", ({})", many.join(", ")),
                format!(", ({}): ({})", many.join(", "), storage(fields)),
            ),
        };
        arms.push_str(&format!(
            "            {} => {function}({oracle}{args}),\n",
            case_variant(name, v.tag(), &names.join(", "))
        ));
        let entries: String = fields
            .iter()
            .zip(&names)
            .map(|(f, n)| format!("        (\"{}\", {n}.alpha({oracle})?),\n", f.name()))
            .collect();
        fns.push_str(&format!(
            "\n/// The record of the variant `{tag}`.\nfn {function}({oracle}: &Oracle{params}) -> \
             Result<Value, OracleError> {{\n    Ok({oracle}.record(vec![\n        (\"tag\", \
             {oracle}.string(\"{tag}\")),\n{entries}    ]))\n}}\n",
            tag = v.tag()
        ));
    }
    (
        format!("        match self.case() {{\n{arms}        }}\n"),
        fns,
    )
}

/// The storage types of `fields`, separated by commas.
fn storage(fields: &[TypeField]) -> String {
    fields
        .iter()
        .map(|f| f.ty().storage_type().unwrap_or_default())
        .collect::<Vec<_>>()
        .join(", ")
}

/// A name for the oracle no field of `variants` takes: `oracle`, with `_value` appended while a
/// field takes it.
fn oracle_name(variants: &[TypeVariant]) -> String {
    let mut name = "oracle".to_owned();
    while variants
        .iter()
        .any(|v| v.fields().iter().any(|f| snake(f.name()) == name))
    {
        name.push_str("_value");
    }
    name
}

/// The body of α of a bitset struct of `element`: the set of its elements.
fn bitset_body(element: &SetElement) -> String {
    let map = match element {
        SetElement::Union(_) => "            .map(|x| x.alpha(oracle))\n".to_owned(),
        SetElement::Tuple(ranges) => {
            let items: Vec<String> = (0..ranges.len()).map(|i| format!("x{i}")).collect();
            let alphas: Vec<String> = items
                .iter()
                .map(|x| format!("{x}.alpha(oracle)?"))
                .collect();
            format!(
                "            .map(|({})| -> Result<Value, OracleError> {{\n                \
                 Ok(Value::tuple(vec![{}]))\n            }})\n",
                items.join(", "),
                alphas.join(", ")
            )
        }
    };
    format!(
        "        let elements = self\n            .iter()\n{map}            \
         .collect::<Result<Vec<_>, _>>()?;\n        oracle.set(elements)\n"
    )
}
