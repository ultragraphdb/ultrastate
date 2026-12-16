// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::{Path, PathBuf};
use std::process::Command;

use ultrastate_codegen::Provenance;

use crate::utils_tests::{scratch, synod_spec};

fn provenance(committed: bool) -> Provenance {
    Provenance::new(
        "2026-12-13 09:00:00 UTC",
        "examples/Spec.tla",
        "0123456789ab",
        committed,
        "N = 3, Buggy = FALSE",
        "gen spec spec/MC.cfg out",
    )
}

const HEADER: &str =
    "// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-13 09:00:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/Spec.tla (ultrastate 0123456789ab, committed)
// Model:      N = 3, Buggy = FALSE
// Obligations: not checked, budget 200000000
// Command:    gen spec spec/MC.cfg out

";

#[test]
fn header_names_generator_parser_source_model_and_command() {
    assert_eq!(provenance(true).header(), HEADER);
}

#[test]
fn header_tells_obligations_checked() {
    let header = provenance(true).with_obligations(true).header();
    assert_eq!(
        header,
        HEADER.replace("Obligations: not checked", "Obligations: checked")
    );
}

#[test]
fn header_tells_the_obligations_budget() {
    let header = provenance(true).with_budget(688_747_536).header();
    assert_eq!(
        header,
        HEADER.replace("budget 200000000", "budget 688747536")
    );
}

#[test]
fn header_tells_an_uncommitted_source() {
    let header = provenance(false).header();
    assert!(
        header.contains("(ultrastate 0123456789ab, uncommitted changes)\n"),
        "{header}"
    );
}

#[test]
fn rust_header_starts_with_the_license() {
    let header = provenance(true).rust_header();
    assert!(header.starts_with("// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.\n"));
    assert!(header.contains("// SPDX-License-Identifier: Apache-2.0\n//\n// GENERATED CODE."));
    assert!(header.ends_with(HEADER));
}

#[test]
fn toml_header_comments_with_hashes() {
    let header = provenance(true).toml_header();
    assert!(header.starts_with("# GENERATED CODE. DO NOT EDIT"));
    assert!(header.contains("\n#\n# Generated:  2026-12-13 09:00:00 UTC\n"));
    assert!(!header.contains("//"));
}

#[test]
fn collect_names_the_source_from_the_repository_root() {
    let spec = std::fs::canonicalize(synod_spec()).unwrap();
    let source = spec.join("SynodPriest.tla");
    let header = Provenance::collect(
        &spec,
        &source,
        std::slice::from_ref(&source),
        "N = 3",
        "gen",
    )
    .header();
    assert!(
        header.contains(
            "// Source:     examples/paxos/paxos_single/spec/SynodPriest.tla (ultrastate "
        ),
        "{header}"
    );
    assert!(header.contains(" UTC\n"));
}

/// Runs `git` in `dir` with `args`, which must succeed.
fn git(dir: &Path, args: &[&str]) {
    let output = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn collect_marks_a_change_in_any_input_uncommitted() {
    let repo = std::fs::canonicalize(scratch("provenance_repo")).unwrap();
    git(&repo, &["init", "-q"]);
    for file in ["Node.tla", "MC.tla", "MC.cfg"] {
        std::fs::write(repo.join(file), "x\n").unwrap();
    }
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-q", "-m", "inputs"]);
    let inputs: Vec<PathBuf> = ["MC.cfg", "MC.tla", "Node.tla"]
        .iter()
        .map(|f| repo.join(f))
        .collect();
    let source = repo.join("Node.tla");
    let collect = || Provenance::collect(&repo, &source, &inputs, "", "gen").header();
    assert!(
        collect().contains("// Source:     Node.tla (ultrastate "),
        "{}",
        collect()
    );
    assert!(collect().contains(", committed)\n"), "{}", collect());
    for file in ["MC.cfg", "MC.tla"] {
        std::fs::write(repo.join(file), "changed\n").unwrap();
        assert!(
            collect().contains(", uncommitted changes)\n"),
            "{file}: {}",
            collect()
        );
        git(&repo, &["checkout", "-q", "--", file]);
        assert!(
            collect().contains(", committed)\n"),
            "{file}: {}",
            collect()
        );
    }
}

/// The short commit `HEAD` of the repository `dir`.
fn head(dir: &Path) -> String {
    let output = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["rev-parse", "--short=12", "HEAD"])
        .output()
        .unwrap();
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

#[test]
fn collect_records_the_last_commit_that_changed_an_input() {
    let repo = std::fs::canonicalize(scratch("provenance_inputs_repo")).unwrap();
    git(&repo, &["init", "-q"]);
    let inputs: Vec<PathBuf> = ["MC.cfg", "Node.tla"]
        .iter()
        .map(|f| repo.join(f))
        .collect();
    let source = repo.join("Node.tla");
    let collect = || Provenance::collect(&repo, &source, &inputs, "", "gen").header();
    std::fs::write(repo.join("Other.md"), "x\n").unwrap();
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-q", "-m", "no input"]);
    for file in ["MC.cfg", "Node.tla"] {
        std::fs::write(repo.join(file), "x\n").unwrap();
    }
    assert!(
        collect().contains("(ultrastate none, uncommitted changes)\n"),
        "{}",
        collect()
    );
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-q", "-m", "inputs"]);
    let inputs_commit = head(&repo);
    std::fs::write(repo.join("Other.md"), "y\n").unwrap();
    git(&repo, &["commit", "-q", "-am", "unrelated"]);
    assert_ne!(head(&repo), inputs_commit);
    let unrelated = format!("(ultrastate {inputs_commit}, committed)\n");
    assert!(collect().contains(&unrelated), "{}", collect());
    std::fs::write(repo.join("MC.cfg"), "y\n").unwrap();
    git(&repo, &["commit", "-q", "-am", "an input"]);
    let changed = format!("(ultrastate {}, committed)\n", head(&repo));
    assert!(collect().contains(&changed), "{}", collect());
}
