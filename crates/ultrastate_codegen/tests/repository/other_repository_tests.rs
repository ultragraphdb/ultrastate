// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Another repository that generates and checks a component with UltraState's tools: the table, its
//! specification below `verify/table/`, the core at the sizes of a program in `crates/`, and the
//! core at the model's sizes with its check crate in `verify/table/out/`. The repository lies
//! outside UltraState's tree, and its workspace declares nothing the crates could inherit. A process
//! of its own: it builds that workspace, once.
#![cfg(test)]

#[expect(
    dead_code,
    unused_imports,
    reason = "this target builds a repository of its own"
)]
#[path = "../utils_tests/check_workspace.rs"]
mod check_workspace;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use check_workspace::{build, check, line, number, repo, succeeded};

/// The workspace's manifest: its members, and UltraState's crates taken from this checkout, so that
/// nothing is fetched.
const MANIFEST: &str = "[workspace]\nresolver = \"3\"\nmembers = [\"crates/*\", \"verify/table/out/*\"]\n\n\
                        [patch.\"https://github.com/ultragraphdb/ultrastate\"]\n";

/// The folders of the specification, from `verify/table/`.
const PATHS: &str = "spec = spec\nconfig = spec\nlib = spec\npaper = paper\nout = out\n";

/// What the manifests state of the crates.
const SETTINGS: &str = "edition = \"2024\"\nrust-version = \"1.90\"\nversion = \"0.3.0\"\n\
                        license = \"Apache-2.0\"\npublish = true\n";

/// The receipts that the repository lists, each with the targets of its makefile.
const RECEIPTS: &str = "file\twrite\tverify\tpush\n\
                        verify/table/out/table_model.receipt.md\treceipt\tverify-receipt\tfails\n";

/// Runs `program` with `args` in `dir`, which must succeed, and returns what it prints.
fn run(dir: &Path, program: &str, args: &[&str]) -> String {
    let output = Command::new(program)
        .args(args)
        .current_dir(dir)
        .env("ULTRASTATE_GENERATOR", env!("CARGO_BIN_EXE_gen"))
        .output()
        .unwrap();
    succeeded(&output, &format!("{program} {args:?}"));
    String::from_utf8(output.stdout).unwrap()
}

/// The path of UltraState's file `name`.
fn own(name: &str) -> String {
    let path = repo().canonicalize().unwrap().join(name);
    path.to_str().unwrap().to_owned()
}

/// Writes the files of the repository `root` but the generated crates.
fn write_repository(root: &Path) {
    let write = |name: &str, text: &str| {
        let file = root.join(name);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    };
    let copy = |from: &str, to: &str| {
        write(to, &std::fs::read_to_string(own(from)).unwrap());
    };
    let patches: String = ["ultrastate_tla", "ultrastate_sweep", "ultrastate_reads"]
        .iter()
        .map(|name| {
            format!(
                "{name} = {{ path = \"{}\" }}\n",
                own(&format!("crates/{name}"))
            )
        })
        .collect();
    write("Cargo.toml", &format!("{MANIFEST}{patches}"));
    copy("Cargo.lock", "Cargo.lock");
    write("verify/table/config.path", PATHS);
    write("verify/table/crate.toml", SETTINGS);
    let machines = "crates/ultrastate_codegen/tests/fixtures/machines";
    for file in ["Table.tla", "Table.cfg", "TableProduction.cfg"] {
        copy(
            &format!("{machines}/{file}"),
            &format!("verify/table/spec/{file}"),
        );
    }
    for list in ["checks.txt", "proofs.txt"] {
        let list = format!("conformance/refused/{list}");
        copy(&list, &list);
    }
    write("conformance/receipts.tsv", RECEIPTS);
    write("makefile", "receipt:\nverify-receipt:\n");
    let pins = format!(
        "import sys; sys.path.insert(0, {:?}); import receipt_binary; \
         print(receipt_binary.output(['pins'], {:?}), end='')",
        own("scripts"),
        own(""),
    );
    write(
        "conformance/pins",
        &run(root, "python3", &["-B", "-c", &pins]),
    );
    for folder in ["crates", "verify/table/out"] {
        std::fs::create_dir_all(root.join(folder)).unwrap();
    }
}

/// Adds the generated crates to the lock file of the repository `root`, with UltraState's crates
/// from this checkout. Without these entries cargo asks the git repository that a manifest names
/// although the workspace patches it, and an offline build fails where cargo holds no clone of it.
/// Every manifest is afterwards as the generator wrote it.
fn lock(root: &Path) {
    let file = root.join("verify/table/out/table_model_check/Cargo.toml");
    let generated = std::fs::read_to_string(&file).unwrap();
    let source = "git = \"https://github.com/ultragraphdb/ultrastate\", branch = \"main\"";
    let mut local = String::new();
    for line in generated.lines() {
        let name = line.split(' ').next().unwrap_or_default();
        let path = format!("path = \"{}\"", own(&format!("crates/{name}")));
        local.push_str(&line.replace(source, &path));
        local.push('\n');
    }
    assert_ne!(local, generated, "the check crate names UltraState by git");
    std::fs::write(&file, local).unwrap();
    let _metadata = run(
        root,
        env!("CARGO"),
        &["metadata", "--offline", "--format-version", "1"],
    );
    std::fs::write(&file, generated).unwrap();
}

/// The repository, with the two cores and the check crate generated and built.
fn repository() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let root = std::env::temp_dir().canonicalize().unwrap();
        let root = root.join("ultrastate_other_repository");
        assert!(!root.starts_with(repo().canonicalize().unwrap()));
        if root.exists() {
            std::fs::remove_dir_all(&root).unwrap();
        }
        write_repository(&root);
        let _new = run(&root, "git", &["init", "--quiet"]);
        let (spec, model) = ("verify/table/spec", "verify/table/spec/Table.cfg");
        let generate = |sizes: &str, flags: &[&str], out: &str| {
            let sizes = format!("--sizes={spec}/{sizes}");
            let mut args = vec!["--unsigned", "--in_place", "--manifest=standalone", &sizes];
            args.extend(flags);
            args.extend([spec, model, out]);
            let _printed = run(&root, env!("CARGO_BIN_EXE_gen"), &args);
        };
        let checked = ["--check_crate", "--folder_out_name=table_model"];
        generate("Table.cfg", &checked, "verify/table/out");
        let shipped = ["--folder_out_name=table"];
        generate("TableProduction.cfg", &shipped, "crates");
        lock(&root);
        build(&root);
        root
    })
}

/// The manifest of the crate in the folder `name`, below its header.
fn manifest(name: &str) -> String {
    let text = std::fs::read_to_string(repository().join(name).join("Cargo.toml")).unwrap();
    let lines = text.lines().filter(|line| !line.starts_with('#'));
    lines.map(|line| format!("{line}\n")).collect()
}

#[test]
fn the_manifests_stand_alone() {
    let core = manifest("crates/table");
    let stated = "edition = \"2024\"\nrust-version = \"1.90\"\nversion = \"0.3.0\"\n\
                  license = \"Apache-2.0\"\n";
    assert!(
        core.ends_with(&format!("{stated}publish = true\n")),
        "{core}"
    );
    // The copy the checks link is not published, nor is the check crate.
    let copy = manifest("verify/table/out/table_model");
    assert!(
        copy.ends_with(&format!("{stated}publish = false\n")),
        "{copy}"
    );
    let checks = manifest("verify/table/out/table_model_check");
    assert!(
        checks.contains(&format!("{stated}publish = false\n")),
        "{checks}"
    );
    for name in ["reads", "sweep", "tla"] {
        let dependency = format!(
            "ultrastate_{name} = {{ git = \"https://github.com/ultragraphdb/ultrastate\", \
             branch = \"main\" }}\n"
        );
        assert!(checks.contains(&dependency), "{checks}");
    }
    for text in [core, copy, checks] {
        assert!(!text.contains("workspace"), "{text}");
    }
}

#[test]
fn the_check_crates_modes_pass() {
    let _root = repository();
    for mode in ["plain", "alpha", "steps", "edges", "obligation_steps"] {
        let output = check("table_model", &[mode, "--threads=2"]);
        let printed = String::from_utf8(output.stdout).unwrap();
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(output.status.success(), "{mode}: {printed}{error}");
        if mode == "steps" {
            assert_eq!(line(&printed, "verdict"), "pass", "{printed}");
            assert_eq!(number(&printed, "states"), 422, "{printed}");
        }
    }
}

/// The scripts that check a repository find both cores current, and the same but for their sizes.
#[test]
fn the_scripts_of_this_checkout_accept_the_repository() {
    let root = repository();
    let at = root.to_str().unwrap();
    let regenerated = run(
        root,
        "python3",
        &[&own("scripts/check-generated.py"), "--root", at],
    );
    for name in ["crates/table", "verify/table/out/table_model"] {
        let found = regenerated
            .lines()
            .find(|l| l.starts_with(&format!("{name}: ")));
        let found = found.unwrap_or_else(|| panic!("{name}: {regenerated}"));
        assert!(
            found.ends_with("hashes and regeneration match"),
            "{regenerated}"
        );
    }
    let folders = ["verify/table/out/table_model", "crates/table"];
    let script = own("scripts/same-but-constants.py");
    let same = run(
        root,
        "python3",
        &[&script, "--root", at, folders[0], folders[1]],
    );
    assert!(same.contains("the same but for"), "{same}");
    let _none = run(root, env!("CARGO"), &["fmt", "--all", "--check"]);
}

/// The receipt of the component is current for the program that compares receipts.
#[test]
fn the_receipt_is_current() {
    let root = repository();
    let output = check(
        "table_model",
        &[
            "receipt",
            "--threads=2",
            &format!(
                "--receipt={}/verify/table/out/table_model.receipt.md",
                root.display()
            ),
            &format!(
                "--refused={}/conformance/refused/checks.txt",
                root.display()
            ),
        ],
    );
    succeeded(&output, "receipt");
    let compared = run(
        root,
        &own("scripts/check-receipts.sh"),
        &["--root", root.to_str().unwrap()],
    );
    assert!(
        compared.contains("1 of 1 receipts are current"),
        "{compared}"
    );
}
