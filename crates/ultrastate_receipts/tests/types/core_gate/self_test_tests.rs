// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Pure-Rust unit tests for `CoreGate::self_test` using stand-in `rocq` and `rustc` binaries.

use std::path::{Path, PathBuf};

use ultrastate_receipts::{CoreGate, CORE_CASES, ROCQ, RUST};

use crate::utils_tests::processes::program;
use crate::utils_tests::toy_core_gate::LEASE_PRINT_SPEC;
use crate::utils_tests::Scratch;

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

/// Stand-in `rocq` that accepts every proof file and prints valid `lease` declarations and counts.
fn accepts_rocq_script(print_spec_path: &Path) -> String {
    format!(
        "#!/bin/sh
case \"$1\" in
--version) echo 'The Rocq Prover, version 9.3.1' ;;
dep)
    shift
    while [ $# -gt 0 ]; do
        case \"$1\" in
            -Q) shift 3 ;;
            *) echo \"${{1%.v}}.vo ${{1%.v}}.glob: $1\"; shift ;;
        esac
    done ;;
*)
    for file; do :; done
    : > \"${{file%.v}}.vo\"
    case \"$file\" in
    */print_spec.v) cat '{spec}' ;;
    */print_of_message.v) ;;
    */Of_cases_*)
        echo 'Closed under the global context'
        echo '     = 1' ;;
    */Of_Spec.v)
        echo 'Closed under the global context'
        echo 'Record State : Type := mkState {{ server : Proof.Spec.Node; grants : Proof.Spec.Grant -> Prop }}.' ;;
    */probes/Lib.v|*/probes/Init.v|*/probes/Cases_*.v)
        echo 'Closed under the global context'
        echo '     = 42'
        echo '     : Corelib.Init.Datatypes.nat' ;;
    *) echo 'Closed under the global context' ;;
    esac ;;
esac
",
        spec = print_spec_path.display()
    )
}

/// Stand-in `rustc` producing a `check` binary that emits stub `Lib.v`, `Init.v`, and `Cases_*.v`.
const ACCEPTS_RUSTC: &str = r#"#!/bin/sh
out=''
ctype=''
prev=''
for a in "$@"; do
    if [ "$prev" = "-o" ]; then out="$a"; fi
    if [ "$prev" = "--crate-type" ]; then ctype="$a"; fi
    prev="$a"
done
mkdir -p "$(dirname "$out")"
if [ "$ctype" = "lib" ]; then
    echo 'fake-rlib' > "$out"
    exit 0
fi
cat <<'INNER' > "$out"
#!/bin/sh
mkdir -p "$1"
echo '(* Lib *)' > "$1/Lib.v"
echo '(* Init *)' > "$1/Init.v"
echo '(* Cases_Tick *)' > "$1/Cases_Tick.v"
echo '(* Cases_Acquire *)' > "$1/Cases_Acquire.v"
echo '(* Cases_Release *)' > "$1/Cases_Release.v"
INNER
chmod +x "$out"
"#;

fn run_self_test(root: &Path, scratch: &Scratch, expected_refused: Option<&str>) -> (u8, String) {
    let spec_file = scratch.put("fake/print_spec.out", LEASE_PRINT_SPEC);
    let rocq = program(scratch, "bin/rocq", &accepts_rocq_script(&spec_file));
    let rustc = program(scratch, "bin/rustc", ACCEPTS_RUSTC);
    let mut gate = CoreGate::new(root)
        .with_build(scratch.root().join("build"))
        .with_rocq(rocq)
        .with_rustc(rustc);
    if let Some(text) = expected_refused {
        gate = gate.with_expected_refused(text);
    }
    let mut out = Vec::new();
    let status = gate.self_test(&mut out).unwrap();
    (status, String::from_utf8(out).unwrap())
}

#[test]
fn a_core_gate_that_accepts_everything_fails_and_names_each_case() {
    let scratch = Scratch::new();
    let (status, report) = run_self_test(&repository(), &scratch, None);
    assert_eq!(status, 1, "{report}");
    assert!(report.contains("self-test: proved: lease\n"), "{report}");
    let unasked = ["extra-field-read", "second-instance", "tampered-manifest"];
    for case in CORE_CASES {
        let name = case.name();
        let refused = report.contains(&format!("self-test: refused: {name}: "));
        assert_eq!(refused, unasked.contains(&name), "{name}\n{report}");
        let failed = format!(
            "self-test failed: {name} did not end as `{} {}`:\n",
            case.claim(),
            case.expected()
        );
        assert_eq!(report.contains(&failed), !refused, "{name}\n{report}");
    }
}

fn seed_minimal_lease(scratch: &Scratch, root: &Path, rust_text: Option<&str>, with_lemmas: bool) {
    for file in ["rocq-version", "Cargo.toml", ROCQ] {
        let _file = scratch.put(file, &std::fs::read_to_string(root.join(file)).unwrap());
    }
    let rust = rust_text.map_or_else(
        || std::fs::read_to_string(root.join(RUST)).unwrap(),
        str::to_owned,
    );
    let _rust = scratch.put(RUST, &rust);
    let _lib = scratch.put("rocq/lib/Lib.v", "\n");
    let _step = scratch.put("rocq/step/Step.v", "\n");
    copy(
        &root.join("conformance/fixtures/rocq/lease"),
        scratch,
        "conformance/fixtures/rocq/lease",
    );
    if with_lemmas {
        copy(
            &root.join("conformance/fixtures/core/lease"),
            scratch,
            "conformance/fixtures/core/lease",
        );
    }
}

#[test]
fn the_rust_list_fixtures_and_gate_hold_the_same_cases() {
    let scratch = Scratch::new();
    seed_minimal_lease(&scratch, &repository(), None, true);
    let _other = scratch.put(
        "conformance/fixtures/core/other/rocq/core.txt",
        "crate other\n",
    );
    let (status, report) = run_self_test(scratch.root(), &scratch, None);
    assert_eq!(status, 1, "{report}");
    for case in CORE_CASES {
        let missing = format!(
            "self-test failed: conformance/fixtures/core has no {}\n",
            case.name()
        );
        assert!(report.contains(&missing), "{report}");
    }
    assert!(
        report
            .contains("self-test failed: conformance/fixtures/core/other is no case of the gate\n"),
        "{report}"
    );
    assert!(!report.contains("lease is no case of the gate"), "{report}");
    assert_eq!(
        report.matches("self-test failed: ").count(),
        CORE_CASES.len() + 1,
        "{report}"
    );
}

#[test]
fn core_self_test_strips_preexisting_receipts_and_detects_list_drift() {
    let scratch = Scratch::new();
    let root = repository();
    let drifted = std::fs::read_to_string(root.join(RUST)).unwrap().replace(
        "admitted-lemma\tStep_closed open\t",
        "admitted-lemma\tStep_closed refused\t",
    );
    seed_minimal_lease(&scratch, &root, Some(&drifted), true);
    let _old_rocq = scratch.put(
        "conformance/fixtures/rocq/lease/rocq/rocq.receipt.md",
        "stale rocq receipt\n",
    );
    let _old_core = scratch.put(
        "conformance/fixtures/rocq/lease/rocq/core.receipt.md",
        "stale core receipt\n",
    );
    let _old_cluster = scratch.put(
        "conformance/fixtures/rocq/lease/rocq/cluster.receipt.md",
        "stale cluster receipt\n",
    );
    let _planted = scratch.put(
        "conformance/fixtures/core/second-instance/rocq/core.txt",
        "crate lease_core\ninstance mkConstants 2 10 3 100\ninstance mkConstants 3 10 3 100\n",
    );
    let (status, report) = run_self_test(scratch.root(), &scratch, Some(&drifted));
    assert_eq!(status, 1, "{report}");
    assert!(report.contains("self-test: proved: lease\n"), "{report}");
    let root_dir = scratch.root().join("build/core-self-test/root");
    for missing in [
        "lease/proof/rocq/cluster.receipt.md",
        "second-instance/proof/rocq/core.receipt.md",
        "second-instance/proof/rocq/cluster.receipt.md",
    ] {
        assert!(!root_dir.join(missing).exists(), "{missing} not stripped");
    }
    let staged_core = root_dir.join("lease/proof/rocq/core.receipt.md");
    assert!(
        std::fs::read_to_string(staged_core)
            .unwrap()
            .contains("# Rocq core receipt of"),
        "expected fresh core.receipt.md instead of stale placeholder"
    );
    assert_eq!(
        std::fs::read_to_string(
            scratch
                .root()
                .join("conformance/fixtures/rocq/lease/rocq/core.receipt.md")
        )
        .unwrap(),
        "stale core receipt\n"
    );
    assert!(
        report.contains(
            "conformance/refused/rust.txt lists admitted-lemma as `Step_closed refused`, the gate wants `Step_closed open`"
        ),
        "{report}"
    );
}

#[test]
fn core_self_test_reports_duplicate_unknown_missing_and_malformed_list_entries() {
    let scratch = Scratch::new();
    let custom = "\
admitted-lemma\tStep_closed open\tfirst
admitted-lemma\tStep_closed open\tdup
bogus-case\treads refused\tunknown
";
    seed_minimal_lease(&scratch, &repository(), Some(custom), false);
    let _placeholder = scratch.put(
        "conformance/fixtures/core/second-instance/rocq/core.txt",
        "crate lease_core\ninstance mkConstants 2 10 3 100\ninstance mkConstants 3 10 3 100\n",
    );
    let (status, report) = run_self_test(scratch.root(), &scratch, Some(custom));
    assert_eq!(status, 1, "{report}");
    assert!(
        report.contains("conformance/refused/rust.txt lists admitted-lemma more than once"),
        "{report}"
    );
    assert!(
        report
            .contains("conformance/refused/rust.txt lists bogus-case, which the gate does not run"),
        "{report}"
    );
    assert!(
        report.contains("conformance/refused/rust.txt does not list tampered-manifest"),
        "{report}"
    );
    assert!(
        report.contains("conformance/fixtures/core/lease/lemmas is missing"),
        "{report}"
    );
    assert!(
        !report.contains("self-test: refused: second-instance"),
        "expected planted cases skipped when lease/lemmas is missing:\n{report}"
    );

    let malformed = "only-two-columns\trefused\n";
    let _bad = scratch.put(RUST, malformed);
    let spec_file = scratch.put("fake/print_spec_bad.out", LEASE_PRINT_SPEC);
    let gate = CoreGate::new(scratch.root())
        .with_build(scratch.root().join("build-bad"))
        .with_rocq(program(
            &scratch,
            "bin/rocq_bad",
            &accepts_rocq_script(&spec_file),
        ))
        .with_rustc(program(&scratch, "bin/rustc_bad", ACCEPTS_RUSTC))
        .with_expected_refused(malformed);
    let err = gate.self_test(&mut Vec::new()).unwrap_err().to_string();
    assert!(err.contains("is no line of three fields"), "{err}");
}

fn copy(from: &Path, scratch: &Scratch, to: &str) {
    for entry in std::fs::read_dir(from).unwrap() {
        let path = entry.unwrap().path();
        let to = format!("{to}/{}", path.file_name().unwrap().to_str().unwrap());
        if path.is_dir() {
            copy(&path, scratch, &to);
        } else {
            let _file = scratch.put(&to, &std::fs::read_to_string(&path).unwrap());
        }
    }
}
