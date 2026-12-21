// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::json_string;

#[test]
fn text_as_python_writes_a_json_string() {
    assert_eq!(json_string("plain.receipt"), "\"plain.receipt\"");
    assert_eq!(json_string("a\"b\\c"), "\"a\\\"b\\\\c\"");
    assert_eq!(json_string("\n\r\t\u{8}\u{c}"), "\"\\n\\r\\t\\b\\f\"");
    assert_eq!(json_string("\u{1}\u{7f}"), "\"\\u0001\\u007f\"");
    assert_eq!(json_string("é😀"), "\"\\u00e9\\ud83d\\ude00\"");
    assert_eq!(json_string(" ~"), "\" ~\"");
}
