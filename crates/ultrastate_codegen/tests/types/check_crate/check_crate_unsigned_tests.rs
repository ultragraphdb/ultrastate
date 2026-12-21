// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Crates generated with `--unsigned`: machines and clusters built with cargo and held to
//! `tla-rs` by their check crates, and the models the option refuses. A process of its own: it
//! builds the workspace outside the repository's, once.
#![cfg(test)]

#[expect(dead_code, reason = "this target builds the unsigned crates alone")]
#[path = "../../utils_tests/check_workspace.rs"]
mod check_workspace;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::OnceLock;

use check_workspace::{
    build, check, cluster_fixtures, generate, line, number, repo, scratch, spec_scratch,
    write_workspace,
};

/// The folder of the machine fixtures.
fn machines() -> PathBuf {
    repo().join("crates/ultrastate_codegen/tests/fixtures/machines")
}

/// The crates by name, each with the storage type of its `Int`.
const CRATES: [(&str, &str); 4] = [
    ("utable", "u8"),
    ("uqueue", "u8"),
    ("utiny", "u8"),
    ("umixed", "u8"),
];

/// The workspace of the crates and their check crates.
fn workspace() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let flags = &["--unsigned", "--multiple_out_files"];
        let (spec, dir) = spec_scratch("check_unsigned", &machines());
        generate(&spec, &dir, "Table.cfg", "utable", flags);
        generate(&spec, &dir, "Queue.cfg", "uqueue", flags);
        let (clusters, _) = spec_scratch("check_unsigned_clusters", &cluster_fixtures());
        generate(&clusters, &dir, "TinyCluster.cfg", "utiny", flags);
        generate(
            &clusters,
            &dir,
            "MixedCluster.cfg",
            "umixed",
            &["--unsigned"],
        );
        let names = CRATES.map(|(name, _)| name);
        write_workspace(&dir, &names);
        build(&dir);
        dir
    })
}

/// The report the check binary of `name` printed for `mode`. `Mixed` and `Tiny` are clusters, whose
/// specification lies outside the workspace.
fn report(name: &str, mode: &str) -> String {
    let _dir = workspace();
    let cluster = match name {
        "utiny" => Some("TinyCluster.cfg"),
        "umixed" => Some("MixedCluster.cfg"),
        _ => None,
    };
    let config = cluster.map(|file| {
        let path = cluster_fixtures().join(file);
        format!("--config={}", path.display())
    });
    let mut args = vec![mode, "--threads=2"];
    args.extend(config.as_deref());
    let output = check(name, &args);
    let (printed, error) = (output.stdout, String::from_utf8(output.stderr).unwrap());
    assert!(!printed.is_empty(), "{name} {mode}: {error}");
    String::from_utf8(printed).unwrap()
}

#[test]
fn a_field_is_stored_in_the_narrowest_unsigned_type() {
    for (name, int) in CRATES {
        let dir = workspace().join(name).join("src");
        let aliases = std::fs::read_to_string(dir.join("types/int.rs"))
            .or_else(|_| std::fs::read_to_string(dir.join("lib.rs")))
            .unwrap();
        let alias = format!("pub type Int = {int};");
        assert!(aliases.contains(&alias), "{alias} in {name}:\n{aliases}");
        assert!(!aliases.contains("i32"), "{name}:\n{aliases}");
    }
}

#[test]
fn each_unsigned_crate_agrees_with_tla_rs() {
    for name in ["utable", "uqueue", "umixed"] {
        for mode in ["alpha", "steps", "edges", "obligation_steps"] {
            let printed = report(name, mode);
            assert_eq!(line(&printed, "verdict"), "pass", "{name}: {printed}");
        }
    }
}

/// `Agreed` is false in some states of the cluster, which fails the run and no check.
#[test]
fn an_unsigned_cluster_explores_as_many_states_as_a_signed_one() {
    let printed = report("utiny", "edges");
    assert_eq!(number(&printed, "states"), 612);
    assert!(!printed.contains("failure:"), "{printed}");
}

/// The run of `gen --unsigned` that writes the crate `out` of the machine fixture `name` in the
/// folder `spec` into `dir`.
fn unsigned(spec: &Path, dir: &Path, name: &str, out: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_gen"))
        .args(["--unsigned", "--skip_obligations"])
        .arg(format!("--folder_out_name={out}"))
        .arg(spec)
        .arg(spec.join(format!("{name}.cfg")))
        .arg(dir)
        .output()
        .unwrap()
}

#[test]
fn a_value_past_i32_is_stored_and_computed() {
    let (spec, out) = (machines(), scratch("unsigned_far"));
    assert!(unsigned(&spec, &out, "Far", "ufar").status.success());
    let code = std::fs::read_to_string(out.join("ufar/src/lib.rs")).unwrap();
    assert!(code.contains("pub type Int = u32;"), "{code}");
    assert!(code.contains("fn square(x: i64) -> i64 {"), "{code}");
}

/// What `gen --unsigned` says of the machine fixture `name` in the folder `spec`, which it must
/// refuse.
fn refusal(spec: &Path, dir: &Path, name: &str) -> String {
    let output = unsigned(spec, dir, name, "refused");
    assert!(!output.status.success(), "{name}");
    assert!(!dir.join("refused").exists());
    String::from_utf8(output.stderr).unwrap()
}

#[test]
fn a_negative_or_too_large_value_is_refused() {
    let (spec, out) = spec_scratch("unsigned_refused", &machines());
    let far = spec.join("Far.cfg");
    let text = std::fs::read_to_string(&far).unwrap();
    std::fs::write(&far, text.replace("Times = 1", "Times = 5")).unwrap();
    let table = std::fs::read_to_string(spec.join("Table.tla")).unwrap();
    std::fs::write(spec.join("Table.tla"), table.replace("Quiet", "Widen")).unwrap();
    for (name, message) in [
        (
            "Sentinel",
            "Sentinel.tla:7:17: the domain OptSlot, which holds -1: --unsigned stores no negative \
             value",
        ),
        (
            "Built",
            "Built.tla:10:28: the field change of BeforeChange, which may hold a negative value: \
             --unsigned stores none",
        ),
        ("Far", "`(x * x) * TIMES` may take values outside i64"),
        (
            "Table",
            "the name widen, which --unsigned gives a helper of the crate",
        ),
    ] {
        let error = refusal(&spec, &out, name);
        assert!(error.contains(message), "{name}: {error}");
    }
}
