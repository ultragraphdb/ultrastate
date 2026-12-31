// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::{Path, PathBuf};
use std::process::Command;

use ultrastate_rust::{
    emit_check_rs, emit_rust_crate, rocq_arm_reads, verify_reads, CoreDomains, CoreList, CoreShape,
    ManifestMode, RocqReader, RocqTool, DEFAULT_ARM_BUDGET,
};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

fn generate_fixture(tag: &str, rel: &str, core_txt: &str, mode: ManifestMode) -> PathBuf {
    let folder = repo_root().join(rel);
    let core = CoreList::parse(core_txt).unwrap();
    let tool = RocqTool::find(&folder, None, None).unwrap();
    let spec = RocqReader::new(tool).read_spec(&folder, &core).unwrap();
    let shape = CoreShape::validate(&spec).unwrap();
    let domains = CoreDomains::analyze(&spec, &shape, &core).unwrap();
    let reads = rocq_arm_reads(&spec, &shape).unwrap();
    let mut emitted = emit_rust_crate(&spec, &shape, &domains, &core, mode).unwrap();
    verify_reads(&emitted, &domains, &reads).unwrap();
    let (check_rs, _plans) = emit_check_rs(
        core.crate_name(),
        &spec,
        &shape,
        &domains,
        &reads,
        DEFAULT_ARM_BUDGET,
    )
    .unwrap();
    emitted.insert_file("src/bin/check.rs".to_owned(), check_rs);

    let out_dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("ultrastate_rust_emit_tests")
        .join(tag);
    let _gone = std::fs::remove_dir_all(&out_dir);
    for (path, text) in emitted.files() {
        let full = out_dir.join(path);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(full, text).unwrap();
    }
    out_dir
}

#[test]
fn test_emit_and_cargo_check_lease_timers_counter_paxos() {
    if !crate::utils_tests::has_rocq("test_emit_and_cargo_check_lease_timers_counter_paxos") {
        return;
    }
    let cases = [
        (
            "lease",
            "conformance/fixtures/rocq/lease/rocq",
            "crate lease_core\ninstance mkConstants 2 10 3 100\n",
        ),
        (
            "timers",
            "conformance/fixtures/rocq/timers/rocq",
            "crate timers_core\ninstance mkConstants 2 3\n",
        ),
        (
            "counter",
            "conformance/fixtures/rocq/counter/rocq",
            "crate counter_core\ninstance mkConstants 3 2\n",
        ),
        (
            "paxos_single",
            "examples/paxos/paxos_single/rocq",
            "crate paxos_single_core\ninstance mkConstants 3 1 1 false\n",
        ),
    ];
    for (tag, rel, core_txt) in cases {
        let out_dir = generate_fixture(tag, rel, core_txt, ManifestMode::Standalone);
        let manifest = out_dir.join("Cargo.toml");
        let output = Command::new("cargo")
            .args([
                "check",
                "--offline",
                "--manifest-path",
                manifest.to_str().unwrap(),
                "--all-targets",
            ])
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            output.status.success(),
            "{tag} failed cargo check:\nstdout: {}\nstderr: {stderr}",
            String::from_utf8_lossy(&output.stdout),
        );
        assert!(
            !stderr.contains("warning:"),
            "{tag} emitted compiler warnings:\n{stderr}"
        );
        if tag == "lease" {
            let clippy = Command::new("cargo")
                .args([
                    "clippy",
                    "--offline",
                    "--manifest-path",
                    manifest.to_str().unwrap(),
                    "--all-targets",
                    "--",
                    "-D",
                    "warnings",
                ])
                .output()
                .unwrap();
            assert!(
                clippy.status.success(),
                "lease failed clippy:\n{}",
                String::from_utf8_lossy(&clippy.stderr)
            );
        }
    }
}

const OPS_SPEC_V: &str = "\
From Stdlib Require Import ZArith List Bool.
From UltraState Require Import Ranges Majority Update Finite Sequences.
Import ListNotations.
Open Scope Z_scope.
Class Constants := mkConstants { N : Z }.
Record Node := mkNode { seq : list Z; seen : Z -> bool }.
Inductive Event := | Push (v : Z).
Record NodeOut := mkOut { node : Node; out : list Node }.
Section Machine.
Context {C : Constants}.
Definition NodeOK (s : Node) : Prop :=
  len (seq s) <= 3 /\\ (forall x, In x (seq s) -> 0 <= x <= 2) /\\ SubsetOf (members N) (seen s).
Definition EventOK (e : Event) : Prop := match e with | Push v => 0 <= v <= 2 end.
Definition InitNode : Node := mkNode [] (fun _ => false).
Definition Step (s : Node) (e : Event) : NodeOut :=
  match e with
  | Push v =>
      if nilb (seq s)
      then mkOut (mkNode [v] (fun x => seen s x || (x =? v))) []
      else mkOut (mkNode (seq s) (fun x => seen s x || (x =? elt 0 (seq s) 1))) []
  end.
Definition Assumptions : Prop := N = 3.
End Machine.
";

const OPS_TEST_RS: &str = "\
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use ops_core::*;

fn hash_of<T: Hash>(v: &T) -> u64 {
    let mut h = DefaultHasher::new();
    v.hash(&mut h);
    h.finish()
}

#[test]
fn test_ops_and_fill() {
    assert!(!andb(true, false));
    assert!(andb(true, true));
    assert!(orb(false, true));
    assert!(!orb(false, false));
    assert!(!negb(true));
    assert!(bool_eqb(false, false));
    assert_eq!(z_add(2, -5), -3);
    assert_eq!(z_sub(2, 5), -3);
    assert!(z_eqb(3, 3) && !z_eqb(3, 4));
    assert!(z_leb(3, 3) && !z_leb(4, 3));
    assert!(z_ltb(2, 3) && !z_ltb(3, 3));
    assert_eq!((z_div(7, 3), z_mod(7, 3)), (2, 1));
    assert_eq!((z_div(-7, 3), z_mod(-7, 3)), (-3, 2));
    assert_eq!((z_div(7, -3), z_mod(7, -3)), (-3, -2));
    assert_eq!((z_div(-7, -3), z_mod(-7, -3)), (2, -1));
    assert_eq!((z_div(1, -2), z_mod(1, -2)), (-1, -1));
    assert_eq!((z_div(6, -3), z_mod(6, -3)), (-2, 0));
    assert_eq!((z_div(42, 0), z_mod(42, 0)), (0, 42));
    assert_eq!((z_div(i64::MIN, -1), z_mod(i64::MIN, -1)), (i64::MIN, 0));
    let (nil_b, nil_n) = list_nil::<i64, 4>(0);
    assert!(seq_nilb(&nil_b[..nil_n]));
    let (c_b, c_n) = list_cons::<i64, 4>(1, &[2, 3], 0);
    assert_eq!(&c_b[..c_n], &[1, 2, 3]);
    let (a_b, a_n) = list_app::<i64, 4>(&[1, 2], &[3], 0);
    assert_eq!(seq_len(&a_b[..a_n]), 3);
    assert_eq!(seq_elt(99, &a_b[..a_n], 0), 99);
    assert_eq!(seq_elt(99, &a_b[..a_n], 2), 2);
    assert_eq!(seq_elt(99, &a_b[..a_n], 4), 99);
    let (m_b, m_n) = list_map::<i64, i64, 4>(&[1, 2], 0, |x| x + 10);
    assert_eq!(&m_b[..m_n], &[11, 12]);
    let (f_b, f_n) = list_filter::<i64, 4>(&[1, 2, 3, 4], 0, |x| x > 2);
    assert_eq!(&f_b[..f_n], &[3, 4]);
    assert!(list_forallb(&[2, 4], |x| x % 2 == 0));
    assert!(list_existsb(&[1, 2], |x| x == 2));
    let (fm_b, fm_n) = list_flat_map::<i64, i64, 4>(&[1, 2], 0, |x| ([x, x + 5, 0, 0], 2));
    assert_eq!(&fm_b[..fm_n], &[1, 6, 2, 7]);
    let (z_b, z_n) = zr::<4>(2, 4);
    assert_eq!(&z_b[..z_n], &[2, 3, 4]);
    let (mem_b, mem_n) = members::<4>(3);
    assert_eq!(&mem_b[..mem_n], &[0, 1, 2]);
    assert_eq!(choose(&z_b[..z_n], |x| x >= 3), 3);
    assert_eq!(choose(&z_b[..z_n], |x| x >= 9), 0);
    assert_eq!(card(3, |x| x != 1), 2);
    assert!(majb(3, |x| x != 1) && !majb(3, |x| x == 1));
    assert!(subsetb(3, |x| x == 1, |x| x != 2));
    let tab = tabulate::<i64, 3>(10, 0, |x| x * 2);
    assert_eq!(look(77, 10, &tab, 11), 22);
    assert_eq!(look(77, 10, &tab, 9), 77);
    assert_eq!(look(77, 10, &tab, 13), 77);
    let u = upd(tab, 10, 12, 99);
    assert_eq!(look(0, 10, &u, 12), 99);
    let s0 = Set::EMPTY;
    let s1 = s0.with(0, 3, 1);
    let s2 = s1.with(0, 3, 2);
    assert_eq!(s0.count(), 0);
    assert!(s1.contains(0, 3, 1) && !s1.contains(0, 3, 0));
    assert!(s2.is_majority(3) && !s1.is_majority(3));
    assert!(s1.is_subset_of(s2) && !s2.is_subset_of(s1));
    assert_eq!(Set::from_pred(0, 2, |x| x == 1 || x == 2), s2);
    assert!(Set::try_new(8, 3).is_none());
    let by_push = SeqInt3::EMPTY.push(2);
    let by_slice = SeqInt3::try_from_slice(&[2]).unwrap();
    assert_eq!(by_push, by_slice);
    assert_eq!(hash_of(&by_push), hash_of(&by_slice));
    assert_eq!(
        SeqInt3::EMPTY.push_front(2).push_front(1).as_slice(),
        &[1, 2]
    );
    assert!(SeqInt3::try_from_slice(&[0, 1, 2, 0]).is_none());
}
";

#[test]
fn test_all_31_ops_edge_semantics_and_canonical_seq_fill() {
    if !crate::utils_tests::has_rocq("test_all_31_ops_edge_semantics_and_canonical_seq_fill") {
        return;
    }
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("ultrastate_rust_ops_31");
    let _gone = std::fs::remove_dir_all(&base);
    let rocq_dir = base.join("rocq");
    std::fs::create_dir_all(&rocq_dir).unwrap();
    std::fs::write(rocq_dir.join("Spec.v"), OPS_SPEC_V).unwrap();
    let core = CoreList::parse("crate ops_core\ninstance mkConstants 3\n").unwrap();
    let tool = RocqTool::find(&repo_root(), None, None).unwrap();
    let spec = RocqReader::new(tool).read_spec(&rocq_dir, &core).unwrap();
    let shape = CoreShape::validate(&spec).unwrap();
    let domains = CoreDomains::analyze(&spec, &shape, &core).unwrap();
    let reads = rocq_arm_reads(&spec, &shape).unwrap();
    let emitted =
        emit_rust_crate(&spec, &shape, &domains, &core, ManifestMode::Standalone).unwrap();
    verify_reads(&emitted, &domains, &reads).unwrap();
    let out_dir = base.join("out");
    for (path, text) in emitted.files() {
        let full = out_dir.join(path);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(full, text).unwrap();
    }
    let tests_dir = out_dir.join("tests");
    std::fs::create_dir_all(&tests_dir).unwrap();
    std::fs::write(tests_dir.join("ops_and_fill.rs"), OPS_TEST_RS).unwrap();
    let res = Command::new("cargo")
        .args([
            "test",
            "--offline",
            "--manifest-path",
            out_dir.join("Cargo.toml").to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        res.status.success(),
        "ops_core tests failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&res.stdout),
        String::from_utf8_lossy(&res.stderr)
    );
}

#[test]
fn test_cli_check_drift_detection() {
    if !crate::utils_tests::has_rocq("test_cli_check_drift_detection") {
        return;
    }
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("ultrastate_rust_cli_drift");
    let _gone = std::fs::remove_dir_all(&base);
    let rocq_dir = base.join("rocq");
    std::fs::create_dir_all(&rocq_dir).unwrap();
    let _bytes = std::fs::copy(
        repo_root().join("conformance/fixtures/rocq/lease/rocq/Spec.v"),
        rocq_dir.join("Spec.v"),
    )
    .unwrap();
    std::fs::write(
        rocq_dir.join("core.txt"),
        "crate lease_core\ninstance mkConstants 2 10 3 100\n",
    )
    .unwrap();
    let bin = env!("CARGO_BIN_EXE_rust_gen");
    let gen = Command::new(bin)
        .args([
            "--manifest=standalone",
            "--root",
            repo_root().to_str().unwrap(),
            rocq_dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        gen.status.success(),
        "rust_gen failed:\n{}",
        String::from_utf8_lossy(&gen.stderr)
    );
    let ok = Command::new(bin)
        .args([
            "--check",
            "--manifest=standalone",
            "--root",
            repo_root().to_str().unwrap(),
            rocq_dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        ok.status.success(),
        "rust_gen --check failed:\n{}",
        String::from_utf8_lossy(&ok.stderr)
    );
    let lib_path = base.join("out/lease_core/src/lib.rs");
    let drifted = format!(
        "{}\n// drifted\n",
        std::fs::read_to_string(&lib_path).unwrap()
    );
    std::fs::write(&lib_path, &drifted).unwrap();
    let fail = Command::new(bin)
        .args([
            "--check",
            "--manifest=standalone",
            "--root",
            repo_root().to_str().unwrap(),
            rocq_dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(!fail.status.success(), "--check must fail on drift");
    let stderr = String::from_utf8_lossy(&fail.stderr);
    assert!(stderr.contains("src/lib.rs"), "{stderr}");
    assert_eq!(std::fs::read_to_string(&lib_path).unwrap(), drifted);
}

#[test]
fn test_standalone_manifest_has_explicit_metadata_and_zero_deps() {
    if !crate::utils_tests::has_rocq("test_standalone_manifest_has_explicit_metadata_and_zero_deps")
    {
        return;
    }
    let folder = repo_root().join("conformance/fixtures/rocq/lease/rocq");
    let core = CoreList::parse("crate lease_core\ninstance mkConstants 2 10 3 100\n").unwrap();
    let tool = RocqTool::find(&folder, None, None).unwrap();
    let spec = RocqReader::new(tool).read_spec(&folder, &core).unwrap();
    let shape = CoreShape::validate(&spec).unwrap();
    let domains = CoreDomains::analyze(&spec, &shape, &core).unwrap();
    let emitted =
        emit_rust_crate(&spec, &shape, &domains, &core, ManifestMode::Standalone).unwrap();
    let toml = emitted.files().get("Cargo.toml").unwrap();
    assert!(toml.contains("[workspace]"));
    assert!(toml.contains("edition = \"2021\""));
    assert!(toml.contains("rust-version = \"1.90\""));
    assert!(toml.contains("license = \"Apache-2.0\""));
    assert!(toml.contains("publish = false"));
    let lib = emitted.files().get("src/lib.rs").unwrap();
    assert!(lib.contains("#![no_std]"));
    assert!(lib.contains("#![forbid(unsafe_code)]"));
}
