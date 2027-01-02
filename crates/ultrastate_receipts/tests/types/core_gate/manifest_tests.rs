// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Pure-Rust unit tests for `CoreGate`'s `Cargo.toml` and crate-root manifest audit.

use crate::utils_tests::toy_core_gate::ToyCoreGate;

#[test]
fn accepts_clean_standalone_workspace_and_optional_sweep() {
    {
        let toy = ToyCoreGate::new();
        let (proved, log) = toy.verify();
        assert!(proved.is_proved(), "{log}");
    }
    {
        let toy = ToyCoreGate::new();
        toy.put("Cargo.toml", "[workspace.package]\nedition = \"2021\"\n");
        toy.put(
            "examples/demo/out/lease_core/Cargo.toml",
            "[package]\nname = \"lease_core\"\nedition.workspace = true\nversion = \"0.1.0\"\n",
        );
        let (proved, log) = toy.verify();
        assert!(proved.is_proved(), "{log}");
    }
    {
        let toy = ToyCoreGate::new();
        toy.put(
            "examples/demo/out/lease_core/Cargo.toml",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n\n\
             [features]\nexplore = [\"dep:ultrastate_sweep\"]\n\n\
             [dependencies]\nultrastate_sweep = { path = \"../sweep\", optional = true }\n",
        );
        let (proved, log) = toy.verify();
        assert!(proved.is_proved(), "{log}");
    }
    {
        let toy = ToyCoreGate::new();
        toy.put(
            "examples/demo/out/lease_core/Cargo.toml",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n\n\
             [features]\nexplore = [\"ultrastate_sweep\"]\n\n\
             [dependencies.ultrastate_sweep]\npath = \"../sweep\"\noptional = true\n",
        );
        let (proved, log) = toy.verify();
        assert!(proved.is_proved(), "{log}");
    }
}

#[test]
fn refuses_forbidden_dependencies_and_feature_gates() {
    let cases = [
        (
            "non-optional dep",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n[dependencies]\nserde = \"1\"\n",
            "forbidden dependency `serde`",
        ),
        (
            "other optional dep",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n[dependencies]\nserde = { version = \"1\", optional = true }\n",
            "forbidden dependency `serde`",
        ),
        (
            "sweep subtable without optional",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n[features]\nexplore = [\"dep:ultrastate_sweep\"]\n[dependencies.ultrastate_sweep]\npath = \"../sweep\"\n",
            "must be `optional = true`",
        ),
        (
            "optional sweep without explore feature",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n[dependencies]\nultrastate_sweep = { path = \"../sweep\", optional = true }\n",
            "without `[features] explore`",
        ),
        (
            "default enables explore",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n[features]\ndefault = [\"explore\"]\nexplore = [\"dep:ultrastate_sweep\"]\n[dependencies]\nultrastate_sweep = { path = \"../sweep\", optional = true }\n",
            "`default` feature must not enable",
        ),
        (
            "other feature enables sweep",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n[features]\nother = [\"ultrastate_sweep\"]\n[dependencies]\nultrastate_sweep = { path = \"../sweep\", optional = true }\n",
            "only feature `explore` may enable",
        ),
        (
            "dev-dependencies",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n[dev-dependencies]\nfoo = \"1\"\n",
            "forbidden dependency table `[dev-dependencies]`",
        ),
        (
            "build-dependencies",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n[build-dependencies]\ncc = \"1\"\n",
            "forbidden dependency table `[build-dependencies]`",
        ),
        (
            "target dependencies",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n[target.'cfg(unix)'.dependencies]\nlibc = \"0.2\"\n",
            "forbidden dependency table",
        ),
        (
            "target dev-dependencies",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n[target.'cfg(unix)'.dev-dependencies]\nlibc = \"0.2\"\n",
            "forbidden dependency table",
        ),
        (
            "target build-dependencies",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n[target.'cfg(unix)'.build-dependencies]\ncc = \"1\"\n",
            "forbidden dependency table",
        ),
    ];
    for (label, manifest, needle) in cases {
        let toy = ToyCoreGate::new();
        toy.put("examples/demo/out/lease_core/Cargo.toml", manifest);
        let (proved, log) = toy.verify();
        assert!(!proved.is_proved(), "{label}: expected failure");
        assert!(log.contains(needle), "{label}: `{needle}` not in `{log}`");
    }
}

#[test]
fn refuses_target_tables_indirect_features_multiline_and_sweep_rename() {
    let cases = [
        (
            "target table root",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n[target]\n'cfg(all())'.dependencies = { evil = \"1\" }\n",
            "forbidden dependency table",
        ),
        (
            "target cfg table inline deps",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n[target.'cfg(unix)']\ndependencies = { libc = \"0.2\" }\n",
            "forbidden dependency table",
        ),
        (
            "indirect explore via other feature",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n[features]\ndefault = [\"other\"]\nother = [\"explore\"]\nexplore = [\"dep:ultrastate_sweep\"]\n[dependencies]\nultrastate_sweep = { path = \"../sweep\", optional = true }\n",
            "only feature `explore`",
        ),
        (
            "multiline string in features",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n[features]\ndefault = [\"\"\"explore\"\"\"]\nexplore = [\"dep:ultrastate_sweep\"]\n[dependencies]\nultrastate_sweep = { path = \"../sweep\", optional = true }\n",
            "multiline strings are forbidden",
        ),
        (
            "sweep package rename",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n[features]\nexplore = [\"dep:ultrastate_sweep\"]\n[dependencies.ultrastate_sweep]\npackage = \"evil\"\noptional = true\n",
            "forbidden attribute `package`",
        ),
        (
            "lib crate-type proc-macro",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n[lib]\ncrate-type = [\"proc-macro\"]\n",
            "crate-type = [\"proc-macro\"]",
        ),
        (
            "edition workspace false",
            "[package]\nname = \"lease_core\"\nedition.workspace = false\n",
            "invalid `[package].edition.workspace`",
        ),
    ];
    for (label, manifest, needle) in cases {
        let toy = ToyCoreGate::new();
        toy.put("examples/demo/out/lease_core/Cargo.toml", manifest);
        let (proved, log) = toy.verify();
        assert!(!proved.is_proved(), "{label}: expected failure");
        assert!(log.contains(needle), "{label}: `{needle}` not in `{log}`");
    }
}

#[test]
fn refuses_build_scripts_proc_macro_and_nonstandard_targets() {
    {
        let toy = ToyCoreGate::new();
        toy.put("examples/demo/out/lease_core/build.rs", "fn main() {}\n");
        let (proved, log) = toy.verify();
        assert!(!proved.is_proved());
        assert!(log.contains("build.rs"), "{log}");
    }
    let cases = [
        (
            "build key",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\nbuild = \"custom.rs\"\n",
            "build = ...",
        ),
        (
            "dotted package.build",
            "package.name = \"lease_core\"\npackage.edition = \"2021\"\npackage.build = \"custom.rs\"\n",
            "build = ...",
        ),
        (
            "proc-macro",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n[lib]\nproc-macro = true\n",
            "proc-macro = true",
        ),
        (
            "lib path",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n[lib]\npath = \"src/evil.rs\"\n",
            "non-standard `[lib].path`",
        ),
        (
            "bin path",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n[[bin]]\nname = \"check\"\npath = \"src/bin/evil.rs\"\n",
            "non-standard `[[bin]].path`",
        ),
        (
            "bin name",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n[[bin]]\nname = \"other\"\n",
            "unexpected `[[bin]].name`",
        ),
        (
            "bin missing name",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n[[bin]]\npath = \"src/bin/check.rs\"\n",
            "missing `name`",
        ),
        (
            "wrong package name",
            "[package]\nname = \"other_core\"\nedition = \"2021\"\n",
            "does not match `lease_core`",
        ),
    ];
    for (label, manifest, needle) in cases {
        let toy = ToyCoreGate::new();
        toy.put("examples/demo/out/lease_core/Cargo.toml", manifest);
        let (proved, log) = toy.verify();
        assert!(!proved.is_proved(), "{label}: expected failure");
        assert!(log.contains(needle), "{label}: `{needle}` not in `{log}`");
    }
}
