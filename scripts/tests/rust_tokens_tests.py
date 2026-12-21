# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#
# Licensed under the Apache License, Version 2.0 (the "License").
# SPDX-License-Identifier: Apache-2.0
"""Tests of scripts/rust_tokens.py:

    python3 -m unittest discover -s scripts/tests -p '*_tests.py'
"""
import pathlib
import sys
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent))
import rust_tokens  # noqa: E402


def words(text):
    return [token for token, _ in rust_tokens.tokens(text)]


class RustTokensTests(unittest.TestCase):
    def test_a_token_has_its_line_and_a_comment_is_none(self):
        text = "/// A `{`.\nlet a: &'x str = \"b\\\" // c\"; // d\n\n'e' 0..=65_536i64 >= 'x'\n"
        self.assertEqual(rust_tokens.tokens(text), [
            ("let", 2), ("a", 2), (":", 2), ("&", 2), ("'x", 2), ("str", 2), ("=", 2),
            ('"b\\" // c"', 2), (";", 2), ("'e'", 4), ("0", 4), (".", 4), (".", 4), ("=", 4),
            ("65_536i64", 4), (">", 4), ("=", 4), ("'x'", 4)])

    def test_the_layout_of_a_long_line_is_that_of_a_short_one(self):
        for short, long in (
                ("f(a, b)", "f(\n    a,\n    b,\n)"),
                ("match a { 1 => f(x), _ => g }",
                 "match a {\n 1 => {\n f(x)\n }\n _ => g,\n}"),
                ("a.map(|x| f(x))", "a.map(|x| {\n    f(x)\n})")):
            self.assertEqual(words(short), words(long))

    def test_braces_around_statements_stay(self):
        for text in ("match a { _ => { b = 1; } }", "a.map(|x| { let y = x; y })",
                     "match a { _ => {} }", "if a { b } else { c }"):
            self.assertEqual("".join(words(text)), "".join(text.split()))

    def test_what_generated_code_does_not_hold_is_refused(self):
        for text, said in (("\n/* a */", "line 2: `/*`"), ('r#"a"#', 'line 1: `r#"`'),
                           ("match a { _ => {", "line 1: a bracket that nothing closes")):
            with self.assertRaisesRegex(ValueError, said.replace("*", r"\*")):
                rust_tokens.tokens(text)


if __name__ == "__main__":
    unittest.main()
