// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::PathBuf;

use ultrastate_codegen::{CrateManifest, CrateSettings};

use crate::utils_tests::scratch;

const TEXT: &str = "# The crate.\nedition = \"2024\"\n\nversion = \"0.3.0\"\n\
                    rust-version = \"1.90\"\nlicense = \"MIT OR Apache-2.0\"\npublish = true\n";

/// The file `crate.toml` with `text` in a folder of its own named `name`.
fn file(name: &str, text: &str) -> PathBuf {
    let path = scratch(&format!("crate_settings_{name}")).join(CrateSettings::FILE);
    std::fs::write(&path, text).unwrap();
    path
}

#[test]
fn the_lines_are_those_of_a_manifest() {
    let settings = CrateSettings::read(&file("read", TEXT)).unwrap();
    let shared = "edition = \"2024\"\nrust-version = \"1.90\"\nversion = \"0.3.0\"\n\
                  license = \"MIT OR Apache-2.0\"\n";
    assert_eq!(settings.lines(), format!("{shared}publish = true\n"));
    let unpublished = settings.clone().unpublished();
    assert_eq!(unpublished.lines(), format!("{shared}publish = false\n"));
    assert_eq!(settings.edition(), "2024");
    assert_eq!(CrateManifest::Standalone(settings).edition(), "2024");
    assert_eq!(CrateManifest::default().edition(), "2021");
}

#[test]
fn a_file_that_does_not_state_each_key_once_is_refused() {
    for (name, from, to, said) in [
        (
            "line",
            "publish = true",
            "publish",
            "`publish` is not `<key> = <value>`",
        ),
        (
            "key",
            "publish = true",
            "readme = \"a\"",
            "`readme` is none of edition, rust-version, version, license, publish",
        ),
        (
            "twice",
            "publish = true",
            "publish = true\npublish = true",
            "`publish` is given twice",
        ),
        ("missing", "publish = true", "", "`publish` is missing"),
        (
            "no_text",
            "license = \"MIT OR Apache-2.0\"",
            "license = MIT",
            "`license = MIT`: not a text in quotes",
        ),
        (
            "quote",
            "\"0.3.0\"",
            "\"0\" # \"",
            "`version = \"0\" # \"`: not a text in quotes",
        ),
        (
            "edition",
            "\"2024\"",
            "\"2018\"",
            "the edition 2018, not 2021 or 2024",
        ),
        (
            "publish",
            "publish = true",
            "publish = \"true\"",
            "`publish = \"true\"`: not true or false",
        ),
    ] {
        assert!(TEXT.contains(from), "{from}");
        let path = file(name, &TEXT.replace(from, to));
        let error = CrateSettings::read(&path).unwrap_err().to_string();
        assert_eq!(error, format!("{}: {said}", path.display()));
    }
}

#[test]
fn the_file_lies_beside_the_paths_of_the_specification() {
    let folder = scratch("crate_settings_place");
    let spec = folder.join("verify/table/spec");
    std::fs::create_dir_all(&spec).unwrap();
    std::fs::write(folder.join("verify/table/config.path"), "").unwrap();
    let found = CrateSettings::file_of(&spec).unwrap();
    assert_eq!(found, folder.join("verify/table/crate.toml"));
    let error = CrateSettings::read(&found).unwrap_err().to_string();
    assert!(error.contains("crate.toml"), "{error}");
    let none = std::env::temp_dir();
    let error_without = CrateSettings::file_of(&none).unwrap_err().to_string();
    let said = "--manifest=standalone reads crate.toml beside config.path, and no such file lies";
    assert!(error_without.starts_with(said), "{error_without}");
}
