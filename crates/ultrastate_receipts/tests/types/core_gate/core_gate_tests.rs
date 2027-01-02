// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Pure-Rust unit tests for `CoreGate` preconditions, skipping, probe failure handling, and
//! optional pinned-`rocq` end-to-end verification of `lease`.

use std::fs;
use std::path::Path;
use std::process::Command as ProcessCommand;

use ultrastate_receipts::{
    rocq_pin, Caps, CoreGate, CoreReceipt, Outcome, RocqGate, RocqProof, Status, ROCQ, RUST,
};

use crate::utils_tests::toy_core_gate::ToyCoreGate;
use crate::utils_tests::ToyCheckout;

fn repo_root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap()
        .to_path_buf()
}

fn write_file(path: &Path, text: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, text).unwrap();
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let src = entry.path();
        let dst = to.join(entry.file_name());
        if src.is_dir() {
            copy_dir(&src, &dst);
        } else {
            let _bytes = fs::copy(&src, &dst).unwrap();
        }
    }
}

fn stage_lease_core(checkout: &ToyCheckout) -> std::path::PathBuf {
    let root = checkout.root();
    let repo = repo_root();
    write_file(&root.join("rocq-version"), "9.3.1\n");
    write_file(&root.join(RocqProof::AXIOMS), "");
    write_file(&root.join(RUST), "# stub refused list\n");
    write_file(
        &root.join(ROCQ),
        &fs::read_to_string(repo.join(ROCQ)).unwrap(),
    );
    copy_dir(&repo.join("rocq/lib"), &root.join("rocq/lib"));
    copy_dir(&repo.join("rocq/step"), &root.join("rocq/step"));
    let ex = root.join("examples/demo");
    copy_dir(&repo.join("conformance/fixtures/rocq/lease"), &ex);
    let _rm1 = fs::remove_file(ex.join("rocq/rocq.receipt.md"));
    let _rm2 = fs::remove_file(ex.join("rocq/core.receipt.md"));
    ex
}

#[test]
fn current_core_receipt_skips_execution_and_stale_sibling_blocks() {
    let toy = ToyCoreGate::new();
    let (proved, log) = toy.verify();
    assert!(proved.is_proved(), "{log}");
    assert!(proved.lemmas() > 0, "{log}");
    assert_eq!(proved.lemmas(), 16, "{log}");
    assert!(
        log.contains("examples/demo: Assumptions: proved\n"),
        "{log}"
    );
    assert!(
        log.contains("examples/demo: Step_closed: proved\n"),
        "{log}"
    );
    assert!(log.contains("examples/demo: sealed ("), "{log}");
    assert!(log.contains("16 lemmas)\n"), "{log}");
    assert_eq!(
        CoreReceipt::new(toy.example(), toy.root(), None)
            .compare()
            .unwrap()
            .status(),
        Status::Current
    );

    // Re-running with nonexistent rocq/rustc skips all execution.
    let mut skip_log = Vec::new();
    let skipped = CoreGate::new(toy.root())
        .with_rocq("/nonexistent-rocq")
        .with_rustc("/nonexistent-rustc")
        .with_files(toy.root().join("files"))
        .with_expected_refused("# stub refused list\n")
        .verify(toy.example(), &mut skip_log)
        .unwrap();
    assert!(skipped.is_skipped());
    assert!(skipped.is_proved());

    // Removing sibling rocq.receipt.md blocks execution before rustc/rocq.
    let toy2 = ToyCoreGate::new();
    fs::remove_file(toy2.example().join("rocq/rocq.receipt.md")).unwrap();
    let err = CoreGate::new(toy2.root())
        .with_rocq("/nonexistent-rocq")
        .with_rustc("/nonexistent-rustc")
        .with_files(toy2.root().join("files"))
        .with_expected_refused("# stub refused list\n")
        .verify(toy2.example(), &mut Vec::new())
        .unwrap_err()
        .to_string();
    assert!(
        err.contains("sibling `rocq.receipt.md` is unchecked"),
        "{err}"
    );
}

#[test]
fn second_instance_and_refused_list_mismatch_are_rejected() {
    let toy = ToyCoreGate::new();
    let list_err = CoreGate::new(toy.root())
        .with_expected_refused("# wrong list\n")
        .with_files(toy.root().join("files"))
        .verify(toy.example(), &mut Vec::new())
        .unwrap_err()
        .to_string();
    assert!(
        list_err.contains("differs from the list this gate was built with"),
        "{list_err}"
    );

    let toy2 = ToyCoreGate::new();
    toy2.put(
        "examples/demo/rocq/core.txt",
        "crate lease_core\ninstance mkConstants 2 10 3 100\ninstance mkConstants 3 10 3 100\n",
    );
    let inst_err = CoreGate::new(toy2.root())
        .with_files(toy2.root().join("files"))
        .with_expected_refused("# stub refused list\n")
        .verify(toy2.example(), &mut Vec::new())
        .unwrap_err()
        .to_string();
    assert!(inst_err.contains("second `instance` line"), "{inst_err}");
}

#[test]
fn open_and_refused_probes_write_no_receipt() {
    {
        let toy = ToyCoreGate::new();
        toy.set_probe_override("Step_closed", 0, "Axioms:\nProof.Step_closed.bad : False\n");
        let (proved, log) = toy.verify();
        assert!(!proved.is_proved(), "{log}");
        assert!(matches!(
            proved.outcomes().get("Step_closed"),
            Some(Outcome::Open(_))
        ));
        assert_eq!(
            CoreReceipt::new(toy.example(), toy.root(), None)
                .compare()
                .unwrap()
                .status(),
            Status::Missing
        );
    }
    {
        let toy = ToyCoreGate::new();
        toy.set_probe_override("Lib", 1, "Error: vm_compute failed\n");
        let (proved, log) = toy.verify();
        assert!(!proved.is_proved(), "{log}");
        assert!(matches!(
            proved.outcomes().get("Lib"),
            Some(Outcome::Refused(_))
        ));
        assert_eq!(
            CoreReceipt::new(toy.example(), toy.root(), None)
                .compare()
                .unwrap()
                .status(),
            Status::Missing
        );
    }
}

#[test]
fn core_gate_run_returns_exit_status_and_emits_outcomes() {
    let pass = ToyCoreGate::new();
    let (pass_code, pass_log) = pass.run();
    assert_eq!(pass_code, 0, "{pass_log}");
    assert!(
        pass_log.contains("examples/demo: Assumptions: proved\n"),
        "{pass_log}"
    );
    assert!(pass_log.contains("examples/demo: sealed ("), "{pass_log}");
    assert_eq!(
        CoreReceipt::new(pass.example(), pass.root(), None)
            .compare()
            .unwrap()
            .status(),
        Status::Current
    );

    let fail = ToyCoreGate::new();
    fail.set_probe_override("Lib", 1, "Error: vm_compute failed\n");
    let (fail_code, fail_log) = fail.run();
    assert_eq!(fail_code, 1, "{fail_log}");
    assert!(
        fail_log.contains("examples/demo: Lib: refused:"),
        "{fail_log}"
    );
    assert_eq!(
        CoreReceipt::new(fail.example(), fail.root(), None)
            .compare()
            .unwrap()
            .status(),
        Status::Missing
    );
}

#[test]
fn case_shard_allowlist_accepts_positive_digits_and_refuses_extras() {
    use std::os::unix::fs::PermissionsExt;
    for (extra_file, expect_ok) in [
        ("Cases_Tick_1.v", true),
        ("Cases_Tick_12.v", true),
        ("Cases_Tick_0.v", false),
        ("Cases_Tick_01.v", false),
        ("Cases_Unknown_1.v", false),
        ("Cases_Tick.vo", false),
        ("Extra.v", false),
    ] {
        let toy = ToyCoreGate::new();
        let fake_rustc = toy.root().join("fake/rustc_shard.sh");
        let arms_file = toy.root().join("fake/arms.txt");
        let script = format!(
            "#!/bin/sh\n\
             out=''\nctype=''\nprev=''\n\
             for a in \"$@\"; do\n\
               if [ \"$prev\" = \"-o\" ]; then out=\"$a\"; fi\n\
               if [ \"$prev\" = \"--crate-type\" ]; then ctype=\"$a\"; fi\n\
               prev=\"$a\"\n\
             done\n\
             mkdir -p \"$(dirname \"$out\")\"\n\
             if [ \"$ctype\" = \"lib\" ]; then echo 'fake-rlib' > \"$out\"; exit 0; fi\n\
             cat <<'INNER' > \"$out\"\n\
             #!/bin/sh\n\
             mkdir -p \"$1\"\n\
             echo '(* Lib *)' > \"$1/Lib.v\"\n\
             echo '(* Init *)' > \"$1/Init.v\"\n\
             while IFS= read -r arm; do [ -n \"$arm\" ] && echo \"(* Cases_$arm *)\" > \"$1/Cases_$arm.v\"; done < '{arms}'\n\
             echo '(* extra *)' > \"$1/{extra}\"\n\
             INNER\n\
             chmod +x \"$out\"\n",
            arms = arms_file.display(),
            extra = extra_file
        );
        fs::write(&fake_rustc, script).unwrap();
        let mut perms = fs::metadata(&fake_rustc).unwrap().permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&fake_rustc, perms).unwrap();
        let mut out = Vec::new();
        let proved = toy
            .gate()
            .with_rustc(&fake_rustc)
            .verify(toy.example(), &mut out)
            .unwrap();
        let log = String::from_utf8_lossy(&out);
        assert_eq!(proved.is_proved(), expect_ok, "{extra_file}: {log}");
        if !expect_ok {
            assert!(
                log.contains(&format!("unexpected file `{extra_file}`")),
                "{extra_file}: {log}"
            );
        }
    }
}

#[test]
fn check_out_rejects_subdir_symlink_and_missing_required() {
    use std::os::unix::fs::PermissionsExt;
    for (label, extra_cmd, needle) in [
        ("subdir", "mkdir -p \"$1/sub\"", "unexpected file `sub`"),
        (
            "symlink",
            "ln -s \"$1/Lib.v\" \"$1/Cases_Tick_1.v\"",
            "unexpected file `Cases_Tick_1.v`",
        ),
        (
            "missing required",
            "rm -f \"$1/Init.v\"",
            "did not emit `Init.v`",
        ),
    ] {
        let toy = ToyCoreGate::new();
        let fake_rustc = toy.root().join("fake/rustc_checkout.sh");
        let arms_file = toy.root().join("fake/arms.txt");
        let script = format!(
            "#!/bin/sh\n\
             out=''\nctype=''\nprev=''\n\
             for a in \"$@\"; do\n\
               if [ \"$prev\" = \"-o\" ]; then out=\"$a\"; fi\n\
               if [ \"$prev\" = \"--crate-type\" ]; then ctype=\"$a\"; fi\n\
               prev=\"$a\"\n\
             done\n\
             mkdir -p \"$(dirname \"$out\")\"\n\
             if [ \"$ctype\" = \"lib\" ]; then echo 'fake-rlib' > \"$out\"; exit 0; fi\n\
             cat <<'INNER' > \"$out\"\n\
             #!/bin/sh\n\
             mkdir -p \"$1\"\n\
             echo '(* Lib *)' > \"$1/Lib.v\"\n\
             echo '(* Init *)' > \"$1/Init.v\"\n\
             while IFS= read -r arm; do [ -n \"$arm\" ] && echo \"(* Cases_$arm *)\" > \"$1/Cases_$arm.v\"; done < '{arms}'\n\
             {extra_cmd}\n\
             INNER\n\
             chmod +x \"$out\"\n",
            arms = arms_file.display()
        );
        fs::write(&fake_rustc, script).unwrap();
        let mut perms = fs::metadata(&fake_rustc).unwrap().permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&fake_rustc, perms).unwrap();
        let mut out = Vec::new();
        let proved = toy
            .gate()
            .with_rustc(&fake_rustc)
            .verify(toy.example(), &mut out)
            .unwrap();
        let log = String::from_utf8_lossy(&out);
        assert!(!proved.is_proved(), "{label}: {log}");
        assert!(log.contains(needle), "{label}: `{needle}` not in `{log}`");
    }
}

fn has_pinned_rocq(repo: &Path) -> bool {
    let Ok(pinned) = rocq_pin(repo) else {
        return false;
    };
    ProcessCommand::new("rocq")
        .arg("--version")
        .output()
        .is_ok_and(|out| {
            out.status.success() && String::from_utf8_lossy(&out.stdout).contains(&pinned)
        })
}

fn generate_lease_lemmas(root: &Path, ex: &Path, files_dir: &Path) {
    let gen_out = ProcessCommand::new("cargo")
        .args([
            "run",
            "--quiet",
            "-p",
            "ultrastate_rust",
            "--bin",
            "rust_gen",
            "--",
            "--lemmas-only",
            &format!("--files={}", files_dir.display()),
            "--root",
            &root.to_string_lossy(),
            "--library",
            &root.join("rocq/lib").to_string_lossy(),
            &ex.join("rocq").to_string_lossy(),
        ])
        .output()
        .unwrap();
    assert!(
        gen_out.status.success(),
        "{}",
        String::from_utf8_lossy(&gen_out.stderr)
    );
}

#[test]
fn lease_end_to_end_when_pinned_rocq_is_installed() {
    if !has_pinned_rocq(&repo_root()) {
        return;
    }
    let checkout = ToyCheckout::new();
    let ex = stage_lease_core(&checkout);
    let root = checkout.root();
    let build = root.join("build");
    let mut log = Vec::new();
    let status = RocqGate::new(root)
        .with_build(&build)
        .with_jobs(2, Caps::default())
        .run(std::slice::from_ref(&ex), &mut log)
        .unwrap();
    assert_eq!(status, 0, "{}", String::from_utf8_lossy(&log));

    let files_dir = root.join("core_files");
    generate_lease_lemmas(root, &ex, &files_dir);

    let mut core_log = Vec::new();
    let proved = CoreGate::new(root)
        .with_build(&build)
        .with_files(&files_dir)
        .with_expected_refused("# stub refused list\n")
        .with_jobs(2, Caps::default())
        .verify(&ex, &mut core_log)
        .unwrap();
    assert!(
        proved.is_proved(),
        "lease core failed:\n{}",
        String::from_utf8_lossy(&core_log)
    );
    assert_eq!(proved.cases(), 88_590);
    assert_eq!(proved.lemmas(), 18);
    assert_eq!(
        CoreReceipt::new(&ex, root, None)
            .compare()
            .unwrap()
            .status(),
        Status::Current
    );
    assert!(!ex.join("rocq/Spec.vo").exists());
    assert!(!ex.join("out/lease_core/target").exists());
}
