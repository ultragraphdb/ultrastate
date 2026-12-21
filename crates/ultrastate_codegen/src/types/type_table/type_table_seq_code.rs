// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::SeqType;

use super::type_table_items::DERIVE;
use crate::utils::wrap::method_doc;
use crate::{GenError, RustType, TypeDef, TypeTable};

impl TypeTable {
    /// The struct `def` of sequences of `element`, which holds those of `held`: the length and an
    /// array of as many items as their capacity, its checked constructor `try_from_items`, its
    /// public getters, and the crate-private operations the printed code calls. Every slot from
    /// the length on holds `FILL`, so the derived equality, order and hash see the items alone.
    ///
    /// # Errors
    /// [`GenError::Internal`] for an element type no expression fixed or the table lacks.
    pub(super) fn seq_code(
        &self,
        def: &TypeDef,
        doc: &str,
        element: &RustType,
        held: &SeqType,
    ) -> Result<String, GenError> {
        let (name, capacity) = (def.name(), held.capacity());
        let storage = element.storage_type()?;
        let compute = element.compute_type()?;
        let len_type = if capacity <= usize::from(u8::MAX) {
            "u8"
        } else {
            "u16"
        };
        let used = self.seq_uses(name);
        let mut ops: Vec<String> = vec![format!(
            "    /// The value of every slot from `len` on, which no getter returns.\n    \
             const FILL: {storage} = {};",
            self.filler(element)?
        )];
        if used.contains("EMPTY") {
            ops.push(format!(
                "    /// `<<>>`.\n    pub(crate) const EMPTY: Self = Self {{ len: 0, items: [Self::FILL; {capacity}] }};"
            ));
        }
        ops.push(self.seq_constructor(name, (element, &compute), held));
        ops.extend(getters(element, &compute, self.storage.compute()));
        // `item` takes the sequence by value up to 256 bytes, the most
        // `clippy::large_types_passed_by_value` admits, and by reference past it, where
        // `clippy::trivially_copy_pass_by_ref` does not object.
        let whole = RustType::Seq(name.to_owned(), capacity, Box::new(element.clone()));
        let receiver = if self.byte_bounds(&whole).1 <= 256 {
            "self"
        } else {
            "&self"
        };
        for (op, code) in operations(element, (&storage, &compute), (capacity, receiver)) {
            if used.contains(op) {
                ops.push(code);
            }
        }
        Ok(format!(
            "{doc}\n/// At most {capacity} values of `{compute}`. Every slot from `len` on holds `FILL`, so the\n\
             /// derived equality, order and hash see the items alone.\n{DERIVE}\npub struct {name} {{\n    \
             /// `Len(q)`.\n    len: {len_type},\n    /// The items, then `FILL`.\n    items: [{storage}; {capacity}],\n}}\n\n\
             impl {name} {{\n{}\n}}\n",
            ops.join("\n\n")
        ))
    }

    /// `try_from_items` of the sequence struct `name` of `element`, computed as `compute`, which
    /// holds the sequences of `held`: `None` for more items than their capacity or an item
    /// outside their elements.
    fn seq_constructor(
        &self,
        name: &str,
        (element, compute): (&RustType, &str),
        held: &SeqType,
    ) -> String {
        let capacity = held.capacity();
        let set = if self.shared_seqs.contains(name) {
            "the join of the item sets of the sequences that share this type, each of which its \
             holder checks"
        } else {
            "its set"
        };
        let (check, doc) = match self.condition(element, Some(held.element()), "x", 0) {
            Some(valid) => (
                format!(
                    "            let valid = {valid};\n            if !valid {{\n                \
                     return None;\n            }}\n"
                ),
                format!("more than {capacity} or one lies outside {set}"),
            ),
            None => (String::new(), format!("more than {capacity}")),
        };
        format!(
            "{}    #[must_use]\n    pub fn try_from_items(items: impl IntoIterator<Item = {compute}>) -> \
             Option<Self> {{\n        let mut q = Self {{ len: 0, items: [Self::FILL; {capacity}] }};\n        \
             for x in items {{\n{check}            let slot = q.items.get_mut(usize::from(q.len))?;\n            \
             *slot = {};\n            q.len += 1;\n        }}\n        Some(q)\n    }}",
            method_doc(&format!(
                "The sequence of `items`; `None` when they number {doc}."
            )),
            element.store("x")
        )
    }
}

/// The public getters of a sequence of `element`, computed as `compute`; its length is an `int`.
fn getters(element: &RustType, compute: &str, int: &str) -> [String; 4] {
    let load = if element.is_int() {
        format!(".map(|x| {})", element.load("*x"))
    } else {
        ".copied()".to_owned()
    };
    [
        format!(
            "    /// `Len(q)`.\n    #[must_use]\n    pub fn len(&self) -> {int} {{\n        \
             {int}::from(self.len)\n    }}"
        ),
        "    /// `q = <<>>`.\n    #[must_use]\n    pub fn is_empty(&self) -> bool {\n        self.len == 0\n    }"
            .to_owned(),
        format!(
            "    /// `q[i + 1]`: the item at position `i` from 0; `None` from `Len(q)` on.\n    #[must_use]\n    \
             pub fn get(&self, i: usize) -> Option<{compute}> {{\n        self.iter().nth(i)\n    }}"
        ),
        format!(
            "    /// The items, first to last.\n    pub fn iter(&self) -> impl Iterator<Item = {compute}> + '_ {{\n        \
             self.items.iter().take(usize::from(self.len)){load}\n    }}"
        ),
    ]
}

/// The crate-private operations of a sequence of `element`, stored as `storage` and computed as
/// `compute`, at most `capacity` of them, by name; `item` takes the sequence as `receiver`. The
/// obligations prove every fallback unreachable; each carries a `debug_assert!`.
fn operations(
    element: &RustType,
    (storage, compute): (&str, &str),
    (capacity, receiver): (usize, &str),
) -> [(&'static str, String); 6] {
    let fill = element.load("Self::FILL");
    let store = element.store("x");
    [
        (
            "item_mut",
            format!(
                "    /// `q[i]` to update, for `[q EXCEPT ![i] = x]`. The obligations prove `i` in `1..=Len(q)`, so\n    \
                 /// the fallback, `None`, which leaves `q` unchanged as TLA+ does, is never taken.\n    \
                 pub(crate) fn item_mut(&mut self, i: i32) -> Option<&mut {storage}> {{\n        \
                 let len = usize::from(self.len);\n        \
                 let found = usize::try_from(i).ok().and_then(|i| i.checked_sub(1)).filter(|&i| i < len);\n        \
                 debug_assert!(found.is_some(), \"an index in 1..=Len(q) (T3)\");\n        \
                 found.and_then(|i| self.items.get_mut(i))\n    }}"
            ),
        ),
        (
            "item",
            format!(
                "    /// `q[i]`. The obligations prove `i` in `1..=Len(q)`, so the fallback is never taken.\n    \
                 pub(crate) fn item({receiver}, i: i32) -> {compute} {{\n        \
                 let found = usize::try_from(i).ok().and_then(|i| i.checked_sub(1)).and_then(|i| self.get(i));\n        \
                 debug_assert!(found.is_some(), \"an index in 1..=Len(q) (T3)\");\n        found.unwrap_or({fill})\n    }}"
            ),
        ),
        (
            "push",
            format!(
                "    /// `Append(q, x)`. The obligations prove `Len(q) < {capacity}`, so the fallback, `q`\n    \
                 /// unchanged, is never taken.\n    pub(crate) fn push(self, x: {compute}) -> Self {{\n        \
                 let mut q = self;\n        let slot = q.items.get_mut(usize::from(q.len));\n        \
                 debug_assert!(slot.is_some(), \"a sequence within its capacity (T3)\");\n        \
                 if let Some(slot) = slot {{\n            *slot = {store};\n            q.len += 1;\n        }}\n        q\n    }}"
            ),
        ),
        (
            "concat",
            "    /// `q \\o r`: each item of `r` appended through `push`.\n    \
             pub(crate) fn concat(self, r: Self) -> Self {\n        r.iter().fold(self, Self::push)\n    }"
                .to_owned(),
        ),
        (
            "tail",
            "    /// `Tail(q)`. The obligations prove `q # <<>>`, so the fallback, `<<>>`, is never taken.\n    \
             pub(crate) fn tail(self) -> Self {\n        \
             debug_assert!(self.len > 0, \"Tail of a nonempty sequence (T3)\");\n        \
             self.iter().skip(1).fold(Self::EMPTY, Self::push)\n    }"
                .to_owned(),
        ),
        (
            "from_fn",
            format!(
                "    /// `[i \\in 1..len |-> f(i)]`: each item appended through `push`.\n    \
                 pub(crate) fn from_fn(len: i32, f: impl Fn(i32) -> {compute}) -> Self {{\n        \
                 (1..=len).fold(Self::EMPTY, |q, i| q.push(f(i)))\n    }}"
            ),
        ),
    ]
}
