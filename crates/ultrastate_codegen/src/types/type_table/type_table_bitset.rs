// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeSet;

use super::type_table_items::DERIVE;
use crate::utils::names::cite;
use crate::utils::wrap::{item_doc, method_doc};
use crate::{IntRange, SetElement, TypeDef, TypeTable};

/// The crate-private operations of a bitset struct, each with its code; `{W}` stands for the
/// word type, `{B}` for its bits, `{E}` for the element type and `{ASSERT}` for [`with_assert`].
/// The doc of `with` is [`with_doc`]'s.
const OPERATIONS: [(&str, &str); 5] = [
    (
        "with",
        "    pub(crate) fn with(self, x: {E}) -> Self {\n        let i = {INDEX};{ASSERT}\n        \
         let mut words = self.words;\n        if let Some(i) = i {\n            \
         if let Some(word) = words.get_mut(i / {B}) {\n                let one: {W} = 1;\n                \
         *word |= one << (i % {B});\n            }\n        }\n        Self { words }\n    }",
    ),
    (
        "union",
        "    /// `self \\cup other`.\n    pub(crate) fn union(self, other: Self) -> Self {\n        \
         let mut words = self.words;\n        for (a, b) in words.iter_mut().zip(other.words) {\n            \
         *a |= b;\n        }\n        Self { words }\n    }",
    ),
    (
        "intersection",
        "    /// `self \\cap other`.\n    pub(crate) fn intersection(self, other: Self) -> Self {\n        \
         let mut words = self.words;\n        for (a, b) in words.iter_mut().zip(other.words) {\n            \
         *a &= b;\n        }\n        Self { words }\n    }",
    ),
    (
        "difference",
        "    /// `self \\ other`.\n    pub(crate) fn difference(self, other: Self) -> Self {\n        \
         let mut words = self.words;\n        for (a, b) in words.iter_mut().zip(other.words) {\n            \
         *a &= !b;\n        }\n        Self { words }\n    }",
    ),
    (
        "is_subset",
        "    /// `self \\subseteq other`.\n    pub(crate) fn is_subset(self, other: Self) -> bool {\n        \
         self.words.iter().zip(other.words).all(|(a, b)| a & !b == 0)\n    }",
    ),
];

/// The public constructor of a bitset struct after its documentation; `{N}` stands for the
/// number of words.
const CONSTRUCTOR: &str = "    #[must_use]
    pub fn try_from_elements(elements: impl IntoIterator<Item = {E}>) -> Option<Self> {
        let mut words = [0; {N}];
        for x in elements {
            let i = {INDEX}?;
            let word = words.get_mut(i / {B})?;
            let one: {W} = 1;
            *word |= one << (i % {B});
        }
        Some(Self { words })
    }";

impl TypeTable {
    /// The bitset struct `def` of the subsets of `element`, `count` of them: an array of words,
    /// its checked constructor `try_from_elements`, its public getters, and the crate-private
    /// operations the printed code calls. Bit `i`
    /// holds the element numbered `i`; no other bit is ever set.
    pub(super) fn bitset_code(&self, def: &TypeDef, element: &SetElement, count: usize) -> String {
        let name = def.name();
        let (word, bits) = word_type(count);
        let words = count.div_ceil(bits).max(1);
        let (ty, what, index, at, numbering) = match element {
            SetElement::Union(union) => (
                union.clone(),
                format!("`{union}`"),
                "x.index()".to_owned(),
                format!("{union}::from_index(i)"),
                Vec::new(),
            ),
            SetElement::Tuple(ranges) => (
                tuple_type(ranges.len()),
                format!(
                    "`{}`",
                    ranges
                        .iter()
                        .map(|r| format!("{}..{}", r.lo(), r.hi()))
                        .collect::<Vec<_>>()
                        .join(" \\X ")
                ),
                "Self::index_of(x)".to_owned(),
                "Self::element_at(i)".to_owned(),
                tuple_numbering(ranges, count),
            ),
        };
        let fill = |code: &str| {
            code.replace("{W}", word)
                .replace("{B}", &bits.to_string())
                .replace("{E}", &ty)
                .replace("{INDEX}", &index)
        };
        let mut items = vec![
            format!("    /// `{{}}`.\n    pub const EMPTY: Self = Self {{ words: [0; {words}] }};"),
            method_doc(&format!(
                "The set of `elements`; `None` when one lies outside {what}."
            )) + &fill(&CONSTRUCTOR.replace("{N}", &words.to_string())),
            format!(
                "    /// `x \\in self`.\n    #[must_use]\n    pub fn contains(self, x: {ty}) -> bool {{\n        \
                 {index}.is_some_and(|i| self.has(i))\n    }}"
            ),
            fill(&iter_code(&at)),
            "    /// `Cardinality(self)`.\n    #[must_use]\n    pub fn len(self) -> usize {\n        \
             self.words\n            .iter()\n            .map(|w| usize::try_from(w.count_ones()).unwrap_or(0))\n            \
             .sum()\n    }"
                .to_owned(),
            "    /// `self = {}`.\n    #[must_use]\n    pub fn is_empty(self) -> bool {\n        \
             self == Self::EMPTY\n    }"
                .to_owned(),
            fill(
                "    /// Whether bit `i` is set.\n    fn has(self, i: usize) -> bool {\n        \
                 self.words.get(i / {B}).is_some_and(|w| (*w >> (i % {B})) & 1 == 1)\n    }",
            ),
        ];
        items.extend(self.operations(name).iter().map(|code| fill(code)));
        items.extend(numbering);
        let doc = self.bitset_doc(def, &what);
        format!(
            "{doc}{DERIVE}\npub struct {name} {{\n    /// The bits, `{bits}` to a word.\n    words: [{word}; {words}],\n}}\n\n\
             impl {name} {{\n{}\n}}\n",
            items.join("\n\n")
        )
    }
}

impl TypeTable {
    /// The code of each of [`OPERATIONS`] that the printed code calls on the bitset struct `name`.
    fn operations(&self, name: &str) -> Vec<String> {
        let Some(ops) = self.set_ops.get(name) else {
            return Vec::new();
        };
        OPERATIONS
            .iter()
            .filter(|(op, _)| ops.contains(op))
            .map(|(op, code)| match *op {
                "with" => with_doc(ops) + &code.replace("{ASSERT}", with_assert(ops)),
                _ => (*code).to_owned(),
            })
            .collect()
    }

    /// The doc of the bitset struct `def` of the subsets of `what`: the conjunct of `TypeOK`
    /// that types a variable with it, or else the definition it comes from.
    fn bitset_doc(&self, def: &TypeDef, what: &str) -> String {
        let at = cite(def.location());
        item_doc(&match self.typed_by.get(def.name()) {
            Some(var) => format!(
                "The subsets of {what}, as a bitset: bit `i` holds the element numbered `i`. \
                 `TypeOK` types `{var}` with them ({at})."
            ),
            None => format!(
                "The subsets of {what} ({at}), as a bitset: bit `i` holds the element numbered `i`."
            ),
        })
    }
}

/// The doc of `with`, by the uses `ops` of it: by the step or an invariant, with an element its
/// type may place outside the set's domain (`with outside`) or not (`with inside`), or else by
/// the cluster's variables alone.
fn with_doc(ops: &BTreeSet<&'static str>) -> String {
    method_doc(if ops.contains("with outside") {
        "`self \\cup {x}`, or `self` when `x` lies outside the set's domain. The step may add such \
         an `x` only to a set it stores, sends or does not read: the generator refuses any other \
         use. The obligations prove that no set the step stores or sends holds one, and the type \
         invariant, which the model checks, that no history variable does."
    } else if ops.contains("with inside") {
        "`self \\cup {x}`. The generated code adds only elements of the set's domain: their types \
         place those the step adds in it, the obligations prove it of every message sent, and the \
         type invariant, which the model checks, of every element of a history variable. The \
         fallback, which leaves the set as it is, is never taken."
    } else {
        return "    /// `self \\cup {x}`. The generated code adds only elements of the set's domain: the\n    \
                /// obligations prove it of every message sent, and the type invariant, which the model\n    \
                /// checks, of every element of a history variable. The fallback, which leaves the set as\n    \
                /// it is, is never taken.\n"
            .to_owned();
    })
}

/// The assertion of `with` that its element lies in the set's domain, unless the step may add
/// one outside it.
fn with_assert(ops: &BTreeSet<&'static str>) -> &'static str {
    if ops.contains("with outside") {
        ""
    } else {
        "\n        debug_assert!(i.is_some(), \"an element of the set's domain\");"
    }
}

/// The getter of the elements, each the value `at` gives the number `i` of a set bit.
fn iter_code(at: &str) -> String {
    format!(
        "    /// The elements, in the order they are numbered.\n    \
         pub fn iter(self) -> impl Iterator<Item = {{E}}> {{\n        let mut words = self.words;\n        \
         let mut w = 0;\n        core::iter::from_fn(move || {{\n            \
         while let Some(word) = words.get_mut(w) {{\n                if *word != 0 {{\n                    \
         let b = usize::try_from(word.trailing_zeros()).unwrap_or(0);\n                    \
         *word &= *word - 1;\n                    return Some(w * {{B}} + b);\n                }}\n                \
         w += 1;\n            }}\n            None\n        }})\n        .filter_map(|i| {{\n            \
         let x = {at};\n            debug_assert!(x.is_some(), \"a position numbers an element\");\n            \
         x\n        }})\n    }}"
    )
}

/// The smallest unsigned word that holds `count` bits, or `u64` past 64, and its bits.
fn word_type(count: usize) -> (&'static str, usize) {
    match count {
        0..=8 => ("u8", 8),
        9..=16 => ("u16", 16),
        17..=32 => ("u32", 32),
        _ => ("u64", 64),
    }
}

/// The Rust tuple of `len` integers, `(i32, i32)`: a product has two factors or more.
fn tuple_type(len: usize) -> String {
    format!("({})", vec!["i32"; len].join(", "))
}

/// `index_of` and `element_at`: a tuple of `ranges` and its number in mixed radix, the last
/// item the lowest digit, among the `count` tuples.
fn tuple_numbering(ranges: &[IntRange], count: usize) -> Vec<String> {
    let names: Vec<String> = (0..ranges.len()).map(|k| format!("x{k}")).collect();
    let (mut terms, mut checks, mut items) = (Vec::new(), Vec::new(), Vec::new());
    let mut radix: i64 = 1;
    for (range, x) in ranges.iter().zip(&names).rev() {
        let (lo, hi) = (range.lo(), range.hi());
        let position = match lo {
            0 => x.clone(),
            l if l < 0 => format!("({x} + {})", -l),
            l => format!("({x} - {l})"),
        };
        let len = hi - lo + 1;
        checks.push(if len == 1 {
            format!("{x} == {lo}")
        } else {
            format!("({lo}..={hi}).contains(&{x})")
        });
        if len == 1 {
            // The factor's one value: its position is 0.
            items.push(lo.to_string());
            continue;
        }
        terms.push(if radix == 1 {
            position
        } else {
            format!("{position} * {radix}")
        });
        let digit = if radix == 1 {
            format!("i % {len}")
        } else {
            format!("i / {radix} % {len}")
        };
        let digit = format!("i32::try_from({digit}).unwrap_or(0)");
        items.push(match lo {
            0 => digit,
            l if l < 0 => format!("{digit} - {}", -l),
            l => format!("{digit} + {l}"),
        });
        radix = radix.saturating_mul(len);
    }
    terms.reverse();
    if terms.is_empty() {
        terms.push("0".to_owned());
    }
    checks.reverse();
    items.reverse();
    let pattern = tuple_value(&names);
    let ty = tuple_type(ranges.len());
    vec![
        format!(
            "    /// The number of `x` among the tuples; `None` outside them.\n    \
             fn index_of(x: {ty}) -> Option<usize> {{\n        let {pattern} = x;\n        \
             if {} {{\n            usize::try_from({}).ok()\n        }} else {{\n            None\n        }}\n    }}",
            checks.join(" && "),
            terms.join(" + ")
        ),
        format!(
            "    /// The tuple numbered `i`, the inverse of `index_of`; `None` from {count} on.\n    \
             fn element_at(i: usize) -> Option<{ty}> {{\n        if i >= {count} {{\n            \
             return None;\n        }}\n        Some({})\n    }}",
            tuple_value(&items)
        ),
    ]
}

/// `(a, b)` of `parts`.
fn tuple_value(parts: &[String]) -> String {
    format!("({})", parts.join(", "))
}
