// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Pure-Rust unit tests for `CoreGate`'s `Cargo.toml` and crate-root manifest audit.

use crate::utils_tests::toy_core_gate::ToyCoreGate;

#[test]
fn accepts_clean_standalone_workspace_and_check_main() {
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
        std::fs::remove_file(
            toy.root()
                .join("examples/demo/out/lease_core/src/bin/check.rs"),
        )
        .unwrap();
        toy.put(
            "examples/demo/out/lease_core/src/bin/check/main.rs",
            "fn main() {}\n",
        );
        let (proved, log) = toy.verify();
        assert!(proved.is_proved(), "{log}");
    }
}

#[test]
fn accepts_optional_sweep_path_git_and_workspace() {
    for (with_local, manifest) in [
        (
            true,
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n\n\
             [features]\nexplore = [\"dep:ultrastate_sweep\"]\n\n\
             [dependencies]\nultrastate_sweep = { path = \"../../../../crates/ultrastate_sweep\", optional = true }\n",
        ),
        (
            true,
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n\n\
             [features]\nexplore = [\"ultrastate_sweep\"]\n\n\
             [dependencies.ultrastate_sweep]\npath = \"../../../../crates/ultrastate_sweep\"\noptional = true\n",
        ),
        (
            false,
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n\n\
             [features]\nexplore = [\"dep:ultrastate_sweep\"]\n\n\
             [dependencies]\nultrastate_sweep = { git = \"https://github.com/ultragraphdb/ultrastate.git\", rev = \"0123456789abcdef0123456789abcdef01234567\", optional = true }\n",
        ),
        (
            false,
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n\n\
             [features]\nexplore = [\"dep:ultrastate_sweep\"]\n\n\
             [dependencies]\nultrastate_sweep = { workspace = true, optional = true }\n",
        ),
    ] {
        let toy = ToyCoreGate::new();
        if with_local {
            toy.put(
                "crates/ultrastate_sweep/Cargo.toml",
                "[package]\nname = \"ultrastate_sweep\"\n",
            );
        }
        toy.put("examples/demo/out/lease_core/Cargo.toml", manifest);
        let (proved, log) = toy.verify();
        assert!(proved.is_proved(), "{log}");
    }
}

#[test]
fn refuses_ambiguous_or_missing_check_entry() {
    {
        let toy = ToyCoreGate::new();
        toy.put(
            "examples/demo/out/lease_core/src/bin/check/main.rs",
            "fn main() {}\n",
        );
        let (proved, log) = toy.verify();
        assert!(!proved.is_proved());
        assert!(log.contains("not both"), "{log}");
    }
    {
        let toy = ToyCoreGate::new();
        std::fs::remove_file(
            toy.root()
                .join("examples/demo/out/lease_core/src/bin/check.rs"),
        )
        .unwrap();
        let (proved, log) = toy.verify();
        assert!(!proved.is_proved());
        assert!(
            log.contains("missing `src/bin/check.rs` or `src/bin/check/main.rs`"),
            "{log}"
        );
    }
}

#[test]
fn refuses_bad_sweep_sources() {
    let cases = [
        (
            "arbitrary path outside ultrastate",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n[features]\nexplore = [\"dep:ultrastate_sweep\"]\n[dependencies]\nultrastate_sweep = { path = \"../sweep\", optional = true }\n",
            "forbidden `ultrastate_sweep` `path`",
            true,
        ),
        (
            "third-party git url",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n[features]\nexplore = [\"dep:ultrastate_sweep\"]\n[dependencies]\nultrastate_sweep = { git = \"https://github.com/evil/repo.git\", rev = \"0123456789abcdef0123456789abcdef01234567\", optional = true }\n",
            "forbidden `git` URL",
            false,
        ),
        (
            "git without rev",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n[features]\nexplore = [\"dep:ultrastate_sweep\"]\n[dependencies]\nultrastate_sweep = { git = \"https://github.com/ultragraphdb/ultrastate.git\", optional = true }\n",
            "requires a 40-character lowercase hex `rev`",
            false,
        ),
        (
            "git short rev",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n[features]\nexplore = [\"dep:ultrastate_sweep\"]\n[dependencies]\nultrastate_sweep = { git = \"https://github.com/ultragraphdb/ultrastate.git\", rev = \"012345\", optional = true }\n",
            "40-character lowercase hex commit SHA",
            false,
        ),
        (
            "git uppercase rev",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n[features]\nexplore = [\"dep:ultrastate_sweep\"]\n[dependencies]\nultrastate_sweep = { git = \"https://github.com/ultragraphdb/ultrastate.git\", rev = \"0123456789ABCDEF0123456789abcdef01234567\", optional = true }\n",
            "40-character lowercase hex commit SHA",
            false,
        ),
        (
            "git branch forbidden",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n[features]\nexplore = [\"dep:ultrastate_sweep\"]\n[dependencies]\nultrastate_sweep = { git = \"https://github.com/ultragraphdb/ultrastate.git\", branch = \"main\", rev = \"0123456789abcdef0123456789abcdef01234567\", optional = true }\n",
            "forbidden attribute `branch`",
            false,
        ),
        (
            "git tag forbidden",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n[features]\nexplore = [\"dep:ultrastate_sweep\"]\n[dependencies]\nultrastate_sweep = { git = \"https://github.com/ultragraphdb/ultrastate.git\", tag = \"v1\", rev = \"0123456789abcdef0123456789abcdef01234567\", optional = true }\n",
            "forbidden attribute `tag`",
            false,
        ),
    ];
    for (label, manifest, needle, seed_evil) in cases {
        let toy = ToyCoreGate::new();
        toy.put(
            "crates/ultrastate_sweep/Cargo.toml",
            "[package]\nname = \"ultrastate_sweep\"\n",
        );
        if seed_evil {
            toy.put(
                "examples/demo/out/sweep/Cargo.toml",
                "[package]\nname = \"evil\"\n",
            );
        }
        toy.put("examples/demo/out/lease_core/Cargo.toml", manifest);
        let (proved, log) = toy.verify();
        assert!(!proved.is_proved(), "{label}: expected failure");
        assert!(log.contains(needle), "{label}: `{needle}` not in `{log}`");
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

#[test]
fn refuses_extra_sweep_selectors_attributes_and_check_main_bin_path() {
    let cases = [
        (
            "registry attr",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n[features]\nexplore = [\"dep:ultrastate_sweep\"]\n[dependencies]\nultrastate_sweep = { workspace = true, optional = true, registry = \"evil\" }\n",
            "forbidden attribute `registry`",
        ),
        (
            "unknown attr features",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n[features]\nexplore = [\"dep:ultrastate_sweep\"]\n[dependencies]\nultrastate_sweep = { workspace = true, optional = true, features = [\"x\"] }\n",
            "forbidden attribute `features`",
        ),
        (
            "multiple selectors",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n[features]\nexplore = [\"dep:ultrastate_sweep\"]\n[dependencies]\nultrastate_sweep = { workspace = true, path = \"../../../../crates/ultrastate_sweep\", optional = true }\n",
            "only one of `workspace`, `path`, or `git`",
        ),
        (
            "rev without git",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n[features]\nexplore = [\"dep:ultrastate_sweep\"]\n[dependencies]\nultrastate_sweep = { workspace = true, rev = \"0123456789abcdef0123456789abcdef01234567\", optional = true }\n",
            "sets `rev` without `git`",
        ),
        (
            "workspace false",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n[features]\nexplore = [\"dep:ultrastate_sweep\"]\n[dependencies]\nultrastate_sweep = { workspace = false, optional = true }\n",
            "invalid `workspace` attribute",
        ),
        (
            "nested dep table",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n[features]\nexplore = [\"dep:ultrastate_sweep\"]\n[dependencies.ultrastate_sweep.sub]\nx = 1\n",
            "forbidden nested dependency table",
        ),
        (
            "missing local path",
            "[package]\nname = \"lease_core\"\nedition = \"2021\"\n[features]\nexplore = [\"dep:ultrastate_sweep\"]\n[dependencies]\nultrastate_sweep = { path = \"../../../../crates/no_such_dir\", optional = true }\n",
            "does not exist",
        ),
    ];
    for (label, manifest, needle) in cases {
        let toy = ToyCoreGate::new();
        toy.put(
            "crates/ultrastate_sweep/Cargo.toml",
            "[package]\nname = \"ultrastate_sweep\"\n",
        );
        toy.put("examples/demo/out/lease_core/Cargo.toml", manifest);
        let (proved, log) = toy.verify();
        assert!(!proved.is_proved(), "{label}: expected failure");
        assert!(log.contains(needle), "{label}: `{needle}` not in `{log}`");
    }
    let toy = ToyCoreGate::new();
    std::fs::remove_file(
        toy.root()
            .join("examples/demo/out/lease_core/src/bin/check.rs"),
    )
    .unwrap();
    toy.put(
        "examples/demo/out/lease_core/src/bin/check/main.rs",
        "fn main() {}\n",
    );
    toy.put(
        "examples/demo/out/lease_core/Cargo.toml",
        "[package]\nname = \"lease_core\"\nedition = \"2021\"\n[[bin]]\nname = \"check\"\npath = \"src/bin/check.rs\"\n",
    );
    let (proved, log) = toy.verify();
    assert!(!proved.is_proved());
    assert!(log.contains("non-standard `[[bin]].path`"), "{log}");
}
