// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::{refused, rocq_pin, tla_rs_pin, tlapm_pin, ROCQ_VERSION};

use crate::utils_tests::Scratch;

const PIN: &str = "tla-tools-{} = { git = \"u\", rev = \"{}\" }\n";

fn pin(name: &str, rev: &str) -> String {
    PIN.replacen("{}", name, 1).replacen("{}", rev, 1)
}

#[test]
fn the_workspace_pins_one_tla_rs_and_the_gate_one_tlapm() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for found in [tla_rs_pin(&root).unwrap(), tlapm_pin(&root).unwrap()] {
        assert_eq!(found.len(), 40);
        assert!(found.chars().all(|c| c.is_ascii_hexdigit()));
    }
}

#[test]
fn no_pin_and_two_pins_are_refused() {
    let scratch = Scratch::new();
    assert_eq!(
        tla_rs_pin(scratch.root()).unwrap_err().to_string(),
        "Cargo.toml pins 0 commits of tla-rs, not one"
    );
    for text in [String::new(), format!("{}{}", pin("a", "1"), pin("b", "2"))] {
        let _file = scratch.put("Cargo.toml", &text);
        assert!(tla_rs_pin(scratch.root()).is_err());
    }
    let _same = scratch.put("Cargo.toml", &format!("{}{}", pin("a", "1"), pin("b", "1")));
    assert_eq!(tla_rs_pin(scratch.root()).unwrap(), "1");
    assert_eq!(
        tlapm_pin(scratch.root()).unwrap_err().to_string(),
        "scripts/proof-gate.py pins no tlapm"
    );
    let _gate = scratch.put(
        "scripts/proof-gate.py",
        "TLAPM = 1\nTLAPM_REV = \"\"\nTLAPM_REV = \"XY\"\n",
    );
    assert!(tlapm_pin(scratch.root()).is_err());
    let _good = scratch.put("scripts/proof-gate.py", "# x\nTLAPM_REV = \"0af\"\n");
    assert_eq!(tlapm_pin(scratch.root()).unwrap(), "0af");
}

#[test]
fn a_root_that_states_its_pins_is_read_there_alone() {
    let scratch = Scratch::new();
    let _cargo = scratch.put("Cargo.toml", &pin("a", "1"));
    let _gate = scratch.put("scripts/proof-gate.py", "TLAPM_REV = \"2\"\n");
    let _pins = scratch.put(
        "conformance/pins",
        "# the tools\n\ntla-rs = 0af\n  tlapm=0be \n",
    );
    assert_eq!(tla_rs_pin(scratch.root()).unwrap(), "0af");
    assert_eq!(tlapm_pin(scratch.root()).unwrap(), "0be");
    let cases = [
        (
            "tlapm = 1\n",
            "conformance/pins pins 0 commits of tla-rs, not one",
        ),
        (
            "tla-rs = 1\ntla-rs = 1\n",
            "conformance/pins pins 2 commits of tla-rs, not one",
        ),
        ("tla-rs = \n", "conformance/pins: `` is no commit of tla-rs"),
        (
            "tla-rs = main\n",
            "conformance/pins: `main` is no commit of tla-rs",
        ),
        (
            "#tla-rs = 1\n",
            "conformance/pins pins 0 commits of tla-rs, not one",
        ),
    ];
    for (text, wanted) in cases {
        let _file = scratch.put("conformance/pins", text);
        let error = tla_rs_pin(scratch.root()).unwrap_err().to_string();
        assert_eq!(error, wanted, "{text}");
    }
}

#[test]
fn a_pin_line_as_the_pattern_reads_it() {
    let scratch = Scratch::new();
    let cases = [
        ("tla-tools-x = { rev = \"ab\", other = 1 }\n", Some("ab")),
        ("tla-tools-x = { rev = \"ab\" rev = \"cd\" }\n", Some("cd")),
        ("tla-tools-x = { rev = \"ab\" } rev = \"cd\"\n", Some("ab")),
        ("tla-tools-x = { rev = \"ab\"\n", Some("ab")),
        ("tla-tools-x = { xrev = \"ab\" }\n", None),
        ("tla-tools-x = { rev = \"AB\" }\n", None),
        ("tla-tools-x = { rev = \"ab }\n", None),
        ("tla-tools- = { rev = \"ab\" }\n", None),
        ("tla-tools-x={ rev = \"ab\" }\n", None),
        (" tla-tools-x = { rev = \"ab\" }\n", None),
        (
            "tla-tools-x-y_z = { git = \"u\", rev = \"ab\" }\n",
            Some("ab"),
        ),
        ("tla-tools-x = { rev = \"ab\", rev = \"zz\" }\n", Some("ab")),
        ("tla-tools-x = { rev = \"\" }\n", None),
        ("tla-tools-x = { rev = \"ab\", rev = \"\" }\n", Some("ab")),
    ];
    for (text, wanted) in cases {
        let _file = scratch.put("Cargo.toml", text);
        assert_eq!(tla_rs_pin(scratch.root()).ok().as_deref(), wanted, "{text}");
    }
}

#[test]
fn a_list_gives_the_fields_of_each_error() {
    let scratch = Scratch::new();
    let file = scratch.put(
        "checks.txt",
        "# a\tcomment\n\nc\tk\tan error\n  \nc\tk\tanother\n",
    );
    let fields = refused(&file).unwrap();
    assert_eq!(
        fields,
        [vec!["c", "k", "an error"], vec!["c", "k", "another"]]
    );
    assert!(refused(&scratch.root().join("none")).is_err());
}

#[test]
fn the_version_of_rocq_is_the_one_line_of_its_file() {
    let scratch = Scratch::new();
    assert!(rocq_pin(scratch.root()).is_err());
    let _file = scratch.put(ROCQ_VERSION, "9.3.1\n");
    assert_eq!(rocq_pin(scratch.root()).unwrap(), "9.3.1");
    for text in ["", "\n", "9.3.1\n9.3.2\n", "rocq 9.3.1\n", "`9`"] {
        let _changed = scratch.put(ROCQ_VERSION, text);
        assert_eq!(
            rocq_pin(scratch.root()).unwrap_err().to_string(),
            "rocq-version holds no version of Rocq on one line"
        );
    }
}
