// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::IntRange;
use crate::utils::wrap::inner_doc;

/// The root of the module `decode` of a check crate of `core`: its modules `modules`, the
/// inverse of α of the integers, Booleans, sets of integers, arrays and `Option`s, and the
/// helpers among [`HELPERS`] that `text`, the files of the types, or the root calls. `ints` is
/// the range of `Int`, the model's integers, when `Int` is not the type the core computes in, which gets its own inverse;
/// `sets`, the values a `Set` holds, `None` when no set was met. Each refuses a value outside
/// them.
pub(super) fn decode_root(
    core: &str,
    modules: &[String],
    (ints, sets): (Option<IntRange>, Option<IntRange>),
    text: &str,
) -> String {
    let doc = inner_doc(&format!(
        "The inverse of α: each type of `{core}` from its `tla-rs` value, one module per type, \
         and the integers, Booleans, sets of integers, functions and sequences the types hold. \
         A value that is α of no value of its type is an error."
    ));
    let mods: String = modules.iter().map(|m| format!("mod {m};\n")).collect();
    let int = ints.map(int_code).unwrap_or_default();
    let set = set_code(sets);
    let called = format!("{text}{PRIMITIVES}{set}");
    let helpers: Vec<&str> = HELPERS
        .iter()
        .filter(|(name, _)| calls(&called, name))
        .map(|(_, code)| *code)
        .collect();
    format!(
        "{doc}\n{mods}\nuse {core}::{{Int, Set}};\nuse ultrastate_tla::Value;\n\nuse \
         crate::{{Decode, DecodeError}};\n\n{PRIMITIVES}\n{set}{int}\n{}",
        helpers.join("\n")
    )
}

/// Whether `code` calls the function `name`, not a method or a path's function of that name.
fn calls(code: &str, name: &str) -> bool {
    code.match_indices(&format!("{name}(")).any(|(at, _)| {
        !code[..at]
            .ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_' || c == ':' || c == '.')
    })
}

/// The inverse of α of the Booleans, the computed integers, sets of integers, arrays and
/// `Option`s.
const PRIMITIVES: &str = "/// A Boolean from itself.
impl Decode for bool {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        if let Value::Bool(b) = value {
            Ok(*b)
        } else {
            Err(DecodeError::new(\"bool\", value, \"not a Boolean\"))
        }
    }
}

/// An integer as computed from itself.
impl Decode for i32 {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        if let Value::Int(n) = value {
            Ok(*n)
        } else {
            Err(DecodeError::new(\"i32\", value, \"not an integer\"))
        }
    }
}

/// An array of `N` elements from the function from each index in `0..N` to its element.
impl<T: Decode, const N: usize> Decode for [T; N] {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        let wrong = |why: &str| DecodeError::new(\"an array\", value, why);
        let over_indexes = |keys: &[Value]| {
            keys.len() == N
                && (0_i32..)
                    .zip(keys)
                    .all(|(i, key)| matches!(key, Value::Int(k) if *k == i))
        };
        let images: &[Value] = if let Value::Func(function) = value {
            if !over_indexes(&function.keys) {
                return Err(wrong(\"not a function over 0..N\"));
            }
            &function.values
        } else if matches!(value, Value::Tuple(items) if N == 0 && items.is_empty()) {
            &[]
        } else {
            return Err(wrong(\"not a function over 0..N\"));
        };
        let elements = images
            .iter()
            .map(T::decode)
            .collect::<Result<Vec<_>, _>>()?;
        <[T; N]>::try_from(elements).map_err(|_| wrong(\"not N elements\"))
    }
}

/// An `Option` from a sequence of at most one item.
impl<T: Decode> Decode for Option<T> {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        match items(value, \"an Option\")?.as_slice() {
            [] => Ok(None),
            [x] => Ok(Some(T::decode(x)?)),
            _ => Err(DecodeError::new(\"an Option\", value, \"more than one item\")),
        }
    }
}
";

/// The inverse of α of `Int`, whose values are the model's integers `ints`.
fn int_code(ints: IntRange) -> String {
    let (lo, hi) = (ints.lo(), ints.hi());
    format!(
        "
/// An integer as stored from itself; refused outside {lo}..={hi}, the model's integers.
impl Decode for Int {{
    fn decode(value: &Value) -> Result<Self, DecodeError> {{
        let n = i32::decode(value)?;
        if !({lo}..={hi}).contains(&n) {{
            return Err(DecodeError::new(\"Int\", value, \"outside the model's integers\"));
        }}
        Int::try_from(n).map_err(|_| DecodeError::new(\"Int\", value, \"outside the stored integers\"))
    }}
}}
"
    )
}

/// The inverse of α of `Set`, whose bits hold the values `sets`, none when `None`.
fn set_code(sets: Option<IntRange>) -> String {
    let (within, what) = sets.map_or_else(
        || ("|_| false".to_owned(), "none, as no set was met".to_owned()),
        |r| {
            (
                format!("|bit| ({}..={}).contains(bit)", r.lo(), r.hi()),
                format!("{}..={}", r.lo(), r.hi()),
            )
        },
    );
    format!(
        "/// A set of integers from the set of the positions of its bits; an element is refused outside
/// the values a set holds, {what}.
impl Decode for Set {{
    fn decode(value: &Value) -> Result<Self, DecodeError> {{
        let mut set: Set = 0;
        for x in elements(value, \"Set\")? {{
            let bit = i32::decode(&x)
                .ok()
                .and_then(|n| u32::try_from(n).ok())
                .filter({within})
                .ok_or_else(|| DecodeError::new(\"Set\", value, \"an element outside its values\"))?;
            let one: Set = 1;
            set |= one << bit;
        }}
        Ok(set)
    }}
}}
"
    )
}

/// The helpers of the files of `decode`, by name.
const HELPERS: [(&str, &str); 6] = [
    (
        "record",
        "/// The values of the fields `names` of `value`, a record of `ty` of exactly those fields.
fn record<const K: usize>(
    value: &Value,
    ty: &str,
    names: [&str; K],
) -> Result<[Value; K], DecodeError> {
    let Value::Func(record) = value else {
        return Err(DecodeError::new(ty, value, \"not a record\"));
    };
    if record.keys.len() != K {
        return Err(DecodeError::new(ty, value, \"a record of other fields\"));
    }
    let fields = names
        .iter()
        .map(|name| {
            record
                .keys
                .iter()
                .position(|key| matches!(key, Value::Str(key) if key.as_str() == *name))
                .and_then(|at| record.values.get(at).cloned())
                .ok_or_else(|| DecodeError::new(ty, value, &format!(\"no field {name}\")))
        })
        .collect::<Result<Vec<_>, _>>()?;
    <[Value; K]>::try_from(fields).map_err(|_| DecodeError::new(ty, value, \"a record of other fields\"))
}
",
    ),
    (
        "tag",
        "/// The tag of `value`, a record of the union `ty`.
fn tag(value: &Value, ty: &str) -> Result<&'static str, DecodeError> {
    let Value::Func(record) = value else {
        return Err(DecodeError::new(ty, value, \"not a record\"));
    };
    record
        .keys
        .iter()
        .position(|key| matches!(key, Value::Str(key) if key.as_str() == \"tag\"))
        .and_then(|at| record.values.get(at))
        .and_then(|tag| {
            if let Value::Str(tag) = tag {
                Some(tag.as_str())
            } else {
                None
            }
        })
        .ok_or_else(|| DecodeError::new(ty, value, \"no tag\"))
}
",
    ),
    (
        "string",
        "/// The string `value`, of the enum `ty`.
fn string(value: &Value, ty: &str) -> Result<&'static str, DecodeError> {
    if let Value::Str(text) = value {
        Ok(text.as_str())
    } else {
        Err(DecodeError::new(ty, value, \"not a string\"))
    }
}
",
    ),
    (
        "items",
        "/// The items of `value`, a sequence of `ty`.
fn items(value: &Value, ty: &str) -> Result<Vec<Value>, DecodeError> {
    if let Value::Tuple(items) = value {
        Ok(items.to_vec())
    } else {
        Err(DecodeError::new(ty, value, \"not a sequence\"))
    }
}
",
    ),
    (
        "tuple",
        "/// The `K` items of `value`, a tuple of an element of `ty`.
fn tuple<const K: usize>(value: &Value, ty: &str) -> Result<[Value; K], DecodeError> {
    let items = items(value, ty)?;
    <[Value; K]>::try_from(items).map_err(|_| DecodeError::new(ty, value, \"a tuple of another length\"))
}
",
    ),
    (
        "elements",
        "/// The elements of `value`, a set of `ty`.
fn elements(value: &Value, ty: &str) -> Result<Vec<Value>, DecodeError> {
    if !value.is_set() {
        return Err(DecodeError::new(ty, value, \"not a set\"));
    }
    value
        .elements()
        .map(|elements| elements.to_vec())
        .map_err(|error| DecodeError::new(ty, value, &error.0))
}
",
    ),
];
