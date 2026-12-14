// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The unit tests of `src/utils/wrap.rs`, compiled into the library: the helpers are internal.

use crate::utils::wrap::{inner_doc, item_doc, method_doc};

/// A text of twelve words of nine letters and a space each.
fn text() -> String {
    ["abcdefghi"; 12].join(" ")
}

#[test]
fn wraps_each_kind_of_documentation_at_100_columns() {
    for (doc, prefix) in [
        (inner_doc(&text()), "//! "),
        (item_doc(&text()), "/// "),
        (method_doc(&text()), "    /// "),
    ] {
        let lines: Vec<&str> = doc.lines().collect();
        assert_eq!(lines.len(), 2, "{doc}");
        assert!(
            lines
                .iter()
                .all(|l| l.starts_with(prefix) && l.len() <= 100),
            "{doc}"
        );
        assert!(doc.ends_with("abcdefghi\n"), "{doc}");
    }
    assert_eq!(item_doc("one"), "/// one\n");
}
