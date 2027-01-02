// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::{Path, PathBuf};

use ultrastate_receipts::{Command, CoreReceipt, Record, Status, Targets, PROVE_ROCQ, RUST};

use super::core_receipt_tests::{
    counter_receipt, setup_counter_core, CORE_CARGO, COUNTER_CORE, TOY_CARGO, TOY_CORE,
};

#[test]
fn edited_core_and_build_rs_are_refused() {
    {
        let toy = setup_counter_core();
        toy.checkout.append(
            "examples/counter/out/counter_core/src/lib.rs",
            "pub fn extra() {}\n",
        );
        let cmp = counter_receipt(&toy).compare().unwrap();
        assert_eq!(cmp.status(), Status::Stale);
        assert!(cmp
            .problems()
            .iter()
            .any(|p| p.contains("Core `counter_core` differs")));
    }
    {
        let toy = setup_counter_core();
        let _build = toy.checkout.put(
            "examples/counter/out/counter_core/build.rs",
            "fn main() {}\n",
        );
        let cmp = counter_receipt(&toy).compare().unwrap();
        assert_eq!(cmp.status(), Status::Stale);
        assert!(cmp.problems().iter().any(|p| p.contains("build.rs")));
        assert!(counter_receipt(&toy)
            .seal(1, 1)
            .unwrap_err()
            .to_string()
            .contains("build.rs"));
    }
    #[cfg(unix)]
    {
        let toy = setup_counter_core();
        let link = toy
            .checkout
            .root()
            .join("examples/counter/out/counter_core/build.rs");
        std::os::unix::fs::symlink("/nonexistent/build.rs", link).unwrap();
        assert_eq!(
            counter_receipt(&toy).compare().unwrap().status(),
            Status::Stale
        );
    }
}

#[test]
fn toml_build_key_variants_are_refused_and_other_tables_allowed() {
    let bad_manifests = [
        "[package]\nname = \"counter_core\"\nbuild = \"custom.rs\" # comment\n",
        "[package]\nname = \"counter_core\"\nbuild = false\n",
        "package.build = \"custom.rs\"\n[package]\nname = \"counter_core\"\n",
        "[\"package\"]\n\"build\" = \"custom.rs\"\n",
        "['package']\n'build' = 'custom.rs'\n",
        "package = { name = \"counter_core\", build = \"custom.rs\" }\n",
        "[package]\nname = \"counter_core\"\ndescription = \"\"\"\n[lib]\n\"\"\"\nbuild = \"custom.rs\"\n",
    ];
    for manifest in bad_manifests {
        let toy = setup_counter_core();
        let _file = toy
            .checkout
            .put("examples/counter/out/counter_core/Cargo.toml", manifest);
        let cmp = counter_receipt(&toy).compare().unwrap();
        assert_eq!(cmp.status(), Status::Stale, "{manifest}");
        assert!(cmp.problems().iter().any(|p| p.contains("build = ...")));
        assert!(counter_receipt(&toy)
            .seal(1, 1)
            .unwrap_err()
            .to_string()
            .contains("build = ..."));
    }
    // Non-[package] table key named `build` is not a crate build script.
    let toy = setup_counter_core();
    let _ok = toy.checkout.put(
        "examples/counter/out/counter_core/Cargo.toml",
        "[package]\nname = \"counter_core\"\nedition = \"2021\"\n\n[[bin]]\nname = \"check\"\n\n[profile.release]\nbuild = \"ignored\"\n",
    );
    counter_receipt(&toy).write(1, 1).unwrap();
    assert_eq!(
        counter_receipt(&toy).compare().unwrap().status(),
        Status::Current
    );
}

#[test]
fn malformed_receipt_metadata_and_missing_inputs_are_stale() {
    let bad_bodies = [
        (
            "# Rocq core receipt\n\n## Result\n\n- Crate: `counter_core`\n\n## Sources\n\n",
            "missing `Instance`",
        ),
        (
            "# Rocq core receipt\n\n## Result\n\n- Crate: `a`\n- Crate: `b`\n\n## Sources\n\n",
            "names `Crate` twice",
        ),
        (
            "# Rocq core receipt\n\n## Result\n\n- Cases: `abc`\n\n## Sources\n\n",
            "invalid Cases count",
        ),
        (
            "# Rocq core receipt\n\n## Result\n\n- Lemmas: `abc`\n\n## Sources\n\n",
            "invalid Lemmas count",
        ),
        (
            "# Rocq core receipt\n\n## Result\n\n- Extra: `1`\n\n## Sources\n\n",
            "unknown Result line",
        ),
        (
            "# Rocq core receipt\n\n## Result\n\nbad line\n\n## Sources\n\n",
            "invalid Result line",
        ),
    ];
    for (body, wanted) in bad_bodies {
        let toy = setup_counter_core();
        let _file = toy.checkout.put(COUNTER_CORE, &Record::seal(body).unwrap());
        let cmp = counter_receipt(&toy).compare().unwrap();
        assert_eq!(cmp.status(), Status::Stale);
        assert!(cmp.problems()[0].contains(wanted), "{:?}", cmp.problems());
    }
    {
        let toy = setup_counter_core();
        let line = toy
            .checkout
            .read(COUNTER_CORE)
            .lines()
            .find(|l| l.starts_with("- Version `rocq`"))
            .unwrap()
            .to_owned();
        let body = format!(
            "# R\n\n## Result\n\n- Crate: `counter_core`\n- Instance: `mkConstants 2 4`\n\
             - Cases: `1`\n- Lemmas: `1`\n\n## Sources\n\n{line}\n{line}\n\n"
        );
        let _file = toy
            .checkout
            .put(COUNTER_CORE, &Record::seal(&body).unwrap());
        assert!(counter_receipt(&toy).compare().unwrap().problems()[0].contains("twice"));
    }
    {
        let toy = setup_counter_core();
        let text = toy.checkout.read(COUNTER_CORE);
        let dropped: String = text
            .lines()
            .filter(|l| !l.starts_with("- Version `rocq`") && !l.starts_with("Content: "))
            .map(|l| format!("{l}\n"))
            .collect();
        let _file = toy
            .checkout
            .put(COUNTER_CORE, &Record::seal(&dropped).unwrap());
        assert!(counter_receipt(&toy)
            .compare()
            .unwrap()
            .problems()
            .iter()
            .any(|p| p.contains("not named in the record")));
    }
}

#[test]
fn missing_inputs_make_core_receipt_stale() {
    for removed in [
        "examples/counter/out/counter_core/Cargo.toml",
        "examples/counter/rocq/core.txt",
        "rocq-axioms.txt",
        RUST,
    ] {
        let toy = setup_counter_core();
        toy.checkout.remove(removed);
        assert_eq!(
            counter_receipt(&toy).compare().unwrap().status(),
            Status::Stale,
            "{removed}"
        );
    }
    for folder in ["rocq/lib", "rocq/step"] {
        let toy = setup_counter_core();
        std::fs::remove_dir_all(toy.checkout.root().join(folder)).unwrap();
        assert_eq!(
            counter_receipt(&toy).compare().unwrap().status(),
            Status::Stale,
            "{folder}"
        );
    }
}

#[test]
fn metadata_drift_and_root_level_title_work() {
    {
        let toy = setup_counter_core();
        toy.checkout.append(
            "examples/counter/rocq/core.txt",
            "instance mkConstants 3 4\n",
        );
        assert!(counter_receipt(&toy).compare().unwrap().problems()[0]
            .contains("second `instance` line"));
    }
    {
        let toy = setup_counter_core();
        let _cfg = toy.checkout.put(
            "examples/counter/rocq/core.txt",
            "crate counter_core\ninstance mkConstants 3 4\n",
        );
        assert!(counter_receipt(&toy)
            .compare()
            .unwrap()
            .problems()
            .iter()
            .any(|p| p.contains("Instance differs")));
    }
    {
        let toy = setup_counter_core();
        let _manifest = toy
            .checkout
            .put("examples/counter/out/other_core/Cargo.toml", CORE_CARGO);
        let _cfg = toy.checkout.put(
            "examples/counter/rocq/core.txt",
            "crate other_core\ninstance mkConstants 2 4\n",
        );
        assert!(counter_receipt(&toy)
            .compare()
            .unwrap()
            .problems()
            .iter()
            .any(|p| p.contains("Crate differs")));
    }
    let toy = setup_counter_core();
    let root = toy.checkout.root();
    let _p = toy.checkout.put("rocq/proof.txt", "source rocq\n");
    let _s = toy.checkout.put("rocq/Spec.v", "(* root *)\n");
    let _c = toy
        .checkout
        .put("rocq/core.txt", "crate root_core\ninstance mk 1\n");
    let _m = toy.checkout.put("out/root_core/Cargo.toml", CORE_CARGO);
    let root_receipt = CoreReceipt::new(root, root, None);
    let sealed = root_receipt.seal(3, 2).unwrap();
    assert!(
        sealed.starts_with("# Rocq core receipt of `.`\n"),
        "{sealed}"
    );
}

#[test]
fn tla_source_and_checkout_list_rules_hold() {
    let toy = setup_counter_core();
    let _cfg = toy.checkout.put(
        "examples/toy/rocq/core.txt",
        "crate toy_core\ninstance mkConstants 2 4\n",
    );
    let _manifest = toy
        .checkout
        .put("examples/toy/out/toy_core/Cargo.toml", TOY_CARGO);
    let _lib = toy.checkout.put(
        "examples/toy/out/toy_core/src/lib.rs",
        "#![no_std]\n#![forbid(unsafe_code)]\n",
    );
    let toy_core = CoreReceipt::new(
        toy.checkout.root().join("examples/toy"),
        toy.checkout.root(),
        None,
    );
    toy_core.write(42, 7).unwrap();
    assert!(toy.checkout.read(TOY_CORE).contains("Proof `out/Spec.v`"));
    assert_eq!(toy_core.compare().unwrap().status(), Status::Current);
    assert!(toy.checkout.open().list_problems().unwrap().is_empty());

    let _stray = toy
        .checkout
        .put("examples/toy/out/stray_core/Cargo.toml", TOY_CARGO);
    let _stray_cfg = toy.checkout.put(
        "examples/toy/proof/core.txt",
        "crate stray_core\ninstance mk 1\n",
    );
    let listed = toy.checkout.open().list_problems().unwrap();
    assert!(listed
        .iter()
        .any(|p| p.contains("examples/toy/out/stray_core has no receipt")));

    // Malformed core.txt beside core.receipt.md does not exempt the crate.
    let _bad = toy.checkout.put("examples/toy/rocq/core.txt", "invalid\n");
    let listed_bad = toy.checkout.open().list_problems().unwrap();
    assert!(listed_bad
        .iter()
        .any(|p| p.contains("examples/toy/out/toy_core has no receipt")));
}

#[test]
fn external_library_stale_targets_and_cli_check_work() {
    let toy = setup_counter_core();
    let ext_lib = toy.checkout.root().join("ext/rocq/lib");
    let _ext_ranges = toy.checkout.put("ext/rocq/lib/Ranges.v", "(* ranges *)\n");
    let _ext_maj = toy
        .checkout
        .put("ext/rocq/lib/more/Majority.v", "(* majorities *)\n");
    let _ext_step = toy.checkout.put("ext/rocq/step/Step.v", "(* step *)\n");
    let _ext_cover = toy.checkout.put("ext/rocq/step/Cover.v", "(* cover *)\n");
    let ext = CoreReceipt::new(
        toy.checkout.root().join("examples/counter"),
        toy.checkout.root(),
        Some(&ext_lib),
    );
    assert_eq!(
        ext.step_library(),
        toy.checkout.root().join("ext/rocq/step")
    );
    assert_eq!(ext.compare().unwrap().status(), Status::Current);

    let (ext_status, ext_code) = toy.run(&format!(
        "status {COUNTER_CORE} --library {}",
        ext_lib.display()
    ));
    assert_eq!((ext_code, ext_status.as_str()), (0, "current\n"));

    let missing_step = toy.checkout.root().join("empty_ext/lib");
    let _only_lib = toy.checkout.put("empty_ext/lib/A.v", "(* a *)\n");
    let bad = CoreReceipt::new(
        toy.checkout.root().join("examples/counter"),
        toy.checkout.root(),
        Some(&missing_step),
    );
    assert!(bad
        .snapshot()
        .unwrap_err()
        .to_string()
        .contains("no shared Rocq step library"));
    assert_eq!(bad.compare().unwrap().status(), Status::Stale);

    // Stale core appears only in Targets::Cores and makes `check` exit 1.
    toy.checkout.append("rocq/step/Step.v", "(* change *)\n");
    let opened = toy.checkout.open();
    assert_eq!(opened.targets(Targets::Stale).unwrap(), "[]");
    assert_eq!(opened.targets(Targets::Rocq).unwrap(), "[]");
    assert_eq!(opened.targets(Targets::Proofs).unwrap(), "[]");
    assert!(!opened
        .targets(Targets::All)
        .unwrap()
        .contains("core.receipt.md"));
    assert_eq!(
        opened.targets(Targets::Cores).unwrap(),
        format!(
            "[{{\"name\": \"counter\", \"target\": \"{PROVE_ROCQ}\", \"file\": \"{COUNTER_CORE}\"}}]"
        )
    );
    let (check_out, check_code) = toy.run("check");
    assert_eq!(check_code, 1);
    assert!(check_out.contains(&format!("check the core again: make {PROVE_ROCQ}")));

    let args = [
        "--root".to_owned(),
        toy.checkout.root().display().to_string(),
        "stale".to_owned(),
        "--targets".to_owned(),
        "cores".to_owned(),
    ];
    let cmd = Command::parse(&args, Path::new("/")).unwrap();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = cmd.run(&mut std::io::empty(), &mut out, &mut err).unwrap();
    assert_eq!(code, 0);
    assert!(String::from_utf8(out).unwrap().contains(COUNTER_CORE));

    let fallback = CoreReceipt::new("/r/e", Path::new("/r"), Some(Path::new("/custom")));
    assert_eq!(fallback.step_library(), PathBuf::from("/r/rocq/step"));
}
