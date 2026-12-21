// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeMap;
use std::path::PathBuf;

use ultrastate_tla::{LoadError, ModelSizes};

/// The sizes a file of the text `text` gives, or why it is refused. The file is named `name`.
fn read(name: &str, text: &str) -> Result<ModelSizes, String> {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("ultrastate_tla_sizes");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join(name);
    std::fs::write(&file, text).unwrap();
    ModelSizes::read(&file).map_err(|error| error.to_string())
}

#[test]
fn the_sizes_are_integers_up_to_i64_with_comments_between() {
    let text = "\\* The program's sizes = many\nCONSTANT N = 65536 (* slots (* or *) more *)\n\
                CONSTANTS\n  Max=9223372036854775807\\* 2^63 - 1\n  Low = -3 \u{2265} ";
    let sizes = read("Good.cfg", &text.replace(" \u{2265} ", "")).unwrap();
    assert_eq!(sizes.name(), "Good.cfg");
    let expected = [("Low", -3), ("Max", i64::MAX), ("N", 65536)];
    let expected: BTreeMap<String, i64> = (expected.into_iter())
        .map(|(n, v)| (n.to_owned(), v))
        .collect();
    assert_eq!(sizes.values(), &expected);
    assert_eq!(sizes, ModelSizes::new("Good.cfg", expected));
}

#[test]
fn anything_else_is_refused_by_name() {
    for (text, why) in [
        ("", "the keyword CONSTANTS expected first"),
        ("N = 3", "the keyword CONSTANTS expected first"),
        (
            "CONSTANTS Buggy = FALSE",
            "Buggy = FALSE: only integers, up to 2^63 - 1",
        ),
        (
            "CONSTANTS N = 9223372036854775808",
            "N = 9223372036854775808: only integers",
        ),
        ("CONSTANTS N =", "N = : only integers"),
        ("CONSTANTS N <- Three", "N: only constants, as `N = 3`"),
        (
            "CONSTANTS N = 3 INVARIANT TypeOK",
            "INVARIANT: only constants",
        ),
        ("CONSTANTS N = {1, 2}", "N = {1,: only integers"),
        ("CONSTANTS N = 3 N = 4", "the constant N given twice"),
        ("CONSTANTS [M]N = 3", "[M]N: only constants"),
    ] {
        let error = read("Bad.cfg", text).unwrap_err();
        assert!(error.starts_with("the sizes of Bad.cfg: "), "{error}");
        assert!(error.contains(why), "{text}: {error}");
    }
    let absent = ModelSizes::read(&PathBuf::from("no such folder/Absent.cfg"));
    assert!(matches!(absent, Err(LoadError::Sizes { file, .. }) if file == "Absent.cfg"));
}
