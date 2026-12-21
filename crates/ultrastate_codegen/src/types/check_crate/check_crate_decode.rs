// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::CheckCrate;
use super::check_crate_decode_root::decode_root;
use crate::utils::code::constructor_name;
use crate::utils::names::{cite, snake, variant_name};
use crate::utils::wrap::inner_doc;
use crate::{IntStorage, RustType, SetElement, TypeDef, TypeField, TypeKind, TypeVariant};

/// What the texts of `decode` say of a core that computes in `i64` in place of what they say of
/// one that computes in `i32`. `tla-rs` holds an integer as an `i32` whatever the core does.
const WIDE: [(&str, &str); 5] = [
    ("i32::decode(", "i64::decode("),
    ("<i32 as Decode>", "<i64 as Decode>"),
    ("impl Decode for i32", "impl Decode for i64"),
    ("DecodeError::new(\"i32\"", "DecodeError::new(\"i64\""),
    ("Ok(*n)", "Ok(i64::from(*n))"),
];

impl CheckCrate<'_> {
    /// The files of the module `decode` below `src/`: its root, with the inverse of α of the
    /// integers, Booleans, sets of integers, arrays and `Option`s and the helpers the files
    /// call, and a file per type of the core.
    pub(super) fn decode_files(&self) -> Vec<(String, String)> {
        let defs = self.generated.type_defs();
        let mut files: Vec<(String, String)> = defs
            .iter()
            .map(|def| {
                (
                    format!("decode/{}.rs", snake(def.name())),
                    self.type_decode(def),
                )
            })
            .collect();
        let modules: Vec<String> = defs.iter().map(|def| snake(def.name())).collect();
        let text: String = files.iter().map(|(_, body)| body.as_str()).collect();
        let compute = self.generated.compute_type();
        let ints = (self.generated.int_type() != compute).then(|| self.generated.int_range());
        let root = decode_root(
            &self.core,
            &modules,
            (ints, self.generated.set_values()),
            &text,
        );
        files.insert(0, ("decode/mod.rs".to_owned(), root));
        if self.generated.integers() == IntStorage::Unsigned {
            for (_, body) in &mut files {
                for (of_i32, of_i64) in WIDE {
                    *body = body.replace(of_i32, of_i64);
                }
            }
        }
        files
    }

    /// The file of the inverse of α of the type `def`.
    fn type_decode(&self, def: &TypeDef) -> String {
        let name = def.name();
        let mut fns = String::new();
        let (body, helpers, what) = match def.kind() {
            TypeKind::Struct(fields) => (
                struct_body(name, fields),
                vec!["record"],
                format!("its record, through `{name}::try_new`"),
            ),
            TypeKind::Enum(values) => (
                enum_body(name, values),
                vec!["string"],
                "its string".to_owned(),
            ),
            TypeKind::Union(variants) => {
                let (body, variant_fns) = union_body(name, variants);
                fns = variant_fns;
                let what = "the record of its tag and fields, through the checked constructor of \
                            its tag"
                    .to_owned();
                (body, vec!["record", "tag"], what)
            }
            TypeKind::Seq(element, _) => (
                seq_body(name, element),
                vec!["items"],
                format!("the sequence of its items, through `{name}::try_from_items`"),
            ),
            TypeKind::BitSet(element, _) => {
                let (body, helpers) = bitset_body(name, element);
                let what = format!("the set of its elements, through `{name}::try_from_elements`");
                (body, helpers, what)
            }
        };
        let doc = inner_doc(&format!(
            "The inverse of α of `{name}` ({}): {what}.",
            cite(def.location())
        ));
        let uses = match helpers.as_slice() {
            [one] => format!("use super::{one};\n"),
            many => format!("use super::{{{}}};\n", many.join(", ")),
        };
        let imported = imports(def);
        format!(
            "{doc}\nuse {core}::{imported};\nuse ultrastate_tla::Value;\n\n{uses}use crate::{{Decode, \
             DecodeError}};\n\nimpl Decode for {name} {{\n    fn decode(value: &Value) -> \
             Result<Self, DecodeError> {{\n{body}    }}\n}}\n{fns}",
            core = self.core
        )
    }
}

/// The names a file of the inverse of α of `def` imports from the core: the type, and the
/// types its items or elements are decoded as.
fn imports(def: &TypeDef) -> String {
    let element = match def.kind() {
        TypeKind::Seq(element, _) => element.compute_type().unwrap_or_default(),
        TypeKind::BitSet(SetElement::Union(union), _) => union.clone(),
        TypeKind::Struct(_) | TypeKind::Enum(_) | TypeKind::Union(_) | TypeKind::BitSet(..) => {
            String::new()
        }
    };
    let mut names = vec![def.name().to_owned()];
    let named = element
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|w| w.starts_with(|c: char| c.is_ascii_uppercase()) && *w != "Option");
    names.extend(named.map(str::to_owned));
    names.sort();
    names.dedup();
    match names.as_slice() {
        [one] => one.clone(),
        _ => format!("{{{}}}", names.join(", ")),
    }
}

/// The bindings `x0, x1, ...` of `n` values.
fn bindings(n: usize) -> Vec<String> {
    (0..n).map(|i| format!("x{i}")).collect()
}

/// The names of `fields` as the specification writes them, quoted.
fn quoted(fields: &[TypeField]) -> Vec<String> {
    fields.iter().map(|f| format!("\"{}\"", f.name())).collect()
}

/// The decoding of the value bound to `x`, of the Rust type `ty` as a constructor takes it: an
/// integer as `i32`.
fn decoded(ty: &RustType, x: &str) -> String {
    if ty.is_int() {
        format!("i32::decode(&{x})?")
    } else {
        format!("Decode::decode(&{x})?")
    }
}

/// The body of the inverse of α of the struct `name` of `fields`: its record's fields, decoded
/// and passed to `try_new`.
fn struct_body(name: &str, fields: &[TypeField]) -> String {
    let xs = bindings(fields.len());
    let args: String = fields
        .iter()
        .zip(&xs)
        .map(|(f, x)| format!("            {},\n", decoded(f.ty(), x)))
        .collect();
    format!(
        "        let [{}] = record(value, \"{name}\", [{}])?;\n        {name}::try_new(\n{args}        \
         )\n        .ok_or_else(|| DecodeError::new(\"{name}\", value, \"a field outside its \
         set\"))\n",
        xs.join(", "),
        quoted(fields).join(", ")
    )
}

/// The body of the inverse of α of the enum `name` of the strings `values`.
fn enum_body(name: &str, values: &[String]) -> String {
    let arms: String = values
        .iter()
        .map(|v| format!("            \"{v}\" => Ok({name}::{}),\n", variant_name(v)))
        .collect();
    format!(
        "        match string(value, \"{name}\")? {{\n{arms}            _ => \
         Err(DecodeError::new(\"{name}\", value, \"a string the type lacks\")),\n        }}\n"
    )
}

/// The body of the inverse of α of the union `name` of `variants`, which passes the record to
/// the function of its tag, and those functions, each the record's other fields decoded and
/// passed to the variant's checked constructor.
fn union_body(name: &str, variants: &[TypeVariant]) -> (String, String) {
    let mut arms = String::new();
    let mut fns = String::new();
    for v in variants {
        let function = format!("{}_variant", snake(&variant_name(v.tag())));
        arms.push_str(&format!(
            "            \"{}\" => {function}(value),\n",
            v.tag()
        ));
        let fields = v.fields();
        let xs = bindings(fields.len());
        let mut names = vec!["\"tag\"".to_owned()];
        names.extend(quoted(fields));
        let mut pattern = vec!["_".to_owned()];
        pattern.extend(xs.iter().cloned());
        let args: Vec<String> = fields
            .iter()
            .zip(&xs)
            .map(|(f, x)| decoded(f.ty(), x))
            .collect();
        let constructor = format!("{name}::{}", constructor_name(v.tag()));
        let built = if fields.is_empty() {
            format!("Ok({constructor}())")
        } else {
            format!(
                "{constructor}({})\n        .ok_or_else(|| DecodeError::new(\"{name}\", value, \"a field outside \
                 its set\"))",
                args.join(", ")
            )
        };
        fns.push_str(&format!(
            "\n/// The variant `{tag}` of its record `value`, through `{constructor}`.\nfn {function}(value: \
             &Value) -> Result<{name}, DecodeError> {{\n    let [{}] = record(value, \"{name}\", [{}])?;\n    \
             {built}\n}}\n",
            pattern.join(", "),
            names.join(", "),
            tag = v.tag()
        ));
    }
    let body = format!(
        "        match tag(value, \"{name}\")? {{\n{arms}            _ => \
         Err(DecodeError::new(\"{name}\", value, \"a tag the type lacks\")),\n        }}\n"
    );
    (body, fns)
}

/// The body of the inverse of α of the sequence struct `name` of `element`: its items, decoded
/// as `try_from_items` takes them.
fn seq_body(name: &str, element: &RustType) -> String {
    let ty = element.compute_type().unwrap_or_default();
    format!(
        "        let items = items(value, \"{name}\")?\n            .iter()\n            \
         .map(<{ty} as Decode>::decode)\n            .collect::<Result<Vec<_>, _>>()?;\n        \
         {name}::try_from_items(items).ok_or_else(|| {{\n            DecodeError::new(\"{name}\", \
         value, \"more items than it holds or one outside its set\")\n        }})\n"
    )
}

/// The body of the inverse of α of the bitset struct `name` of `element`, and the helpers it
/// calls: its elements, decoded as `try_from_elements` takes them.
fn bitset_body(name: &str, element: &SetElement) -> (String, Vec<&'static str>) {
    let (map, helpers) = match element {
        SetElement::Union(union) => (format!("<{union} as Decode>::decode"), vec!["elements"]),
        SetElement::Tuple(ranges) => {
            let xs = bindings(ranges.len());
            let items: Vec<String> = xs.iter().map(|x| format!("i32::decode(&{x})?")).collect();
            (
                format!(
                    "|x| -> Result<_, DecodeError> {{\n                let [{}] = tuple(x, \
                     \"{name}\")?;\n                Ok(({}))\n            }}",
                    xs.join(", "),
                    items.join(", ")
                ),
                vec!["elements", "tuple"],
            )
        }
    };
    let body = format!(
        "        let elements = elements(value, \"{name}\")?\n            .iter()\n            \
         .map({map})\n            .collect::<Result<Vec<_>, _>>()?;\n        \
         {name}::try_from_elements(elements).ok_or_else(|| {{\n            \
         DecodeError::new(\"{name}\", value, \"an element outside its set\")\n        }})\n"
    );
    (body, helpers)
}
