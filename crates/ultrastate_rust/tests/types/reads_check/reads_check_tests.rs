// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use ultrastate_rust::{
    emit_rust_crate, rocq_arm_reads, verify_reads, CoreDomains, CoreList, CoreShape, ManifestMode,
    RocqReader, RocqTool,
};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

#[test]
fn test_reads_check_excludes_bin_and_refuses_extra_read() {
    if !crate::utils_tests::has_rocq("test_reads_check_excludes_bin_and_refuses_extra_read") {
        return;
    }
    let folder = repo_root().join("conformance/fixtures/rocq/lease/rocq");
    let core = CoreList::parse("crate lease_core\ninstance mkConstants 2 10 3 100\n").unwrap();
    let tool = RocqTool::find(&folder, None, None).unwrap();
    let spec = RocqReader::new(tool).read_spec(&folder, &core).unwrap();
    let shape = CoreShape::validate(&spec).unwrap();
    let domains = CoreDomains::analyze(&spec, &shape, &core).unwrap();
    let reads = rocq_arm_reads(&spec, &shape).unwrap();

    assert_eq!(reads.get("Tick"), Some(&BTreeSet::from(["now".to_owned()])));
    assert_eq!(
        reads.get("Release"),
        Some(&BTreeSet::from(["holder".to_owned()]))
    );
    assert_eq!(
        reads.get("Acquire"),
        Some(&BTreeSet::from([
            "now".to_owned(),
            "holder".to_owned(),
            "deadline".to_owned(),
        ]))
    );

    let mut emitted =
        emit_rust_crate(&spec, &shape, &domains, &core, ManifestMode::Standalone).unwrap();
    // Adding `src/bin/check.rs` using `std` must never trip `CoreSourceGuard`.
    emitted.insert_file(
        "src/bin/check.rs".to_owned(),
        "use std::fs;\nfn main() { let _ = fs::read; }\n".to_owned(),
    );
    assert!(verify_reads(&emitted, &domains, &reads).is_ok());

    // Shrinking the expected read set must refuse generation cleanly.
    let mut too_small: BTreeMap<String, BTreeSet<String>> = reads.clone();
    let _prev = too_small.insert("Tick".to_owned(), BTreeSet::new());
    let err = verify_reads(&emitted, &domains, &too_small).unwrap_err();
    assert!(
        err.to_string().contains("outside `Step_reads_Tick`"),
        "{err}"
    );
}

#[test]
fn test_reads_check_let_shadowing_does_not_mark_node_read() {
    if !crate::utils_tests::has_rocq("test_reads_check_let_shadowing_does_not_mark_node_read") {
        return;
    }
    let spec_v = "\
From Stdlib Require Import ZArith List Bool.
Import ListNotations.
Open Scope Z_scope.
Class Constants := mkConstants { M : Z }.
Record Node := mkNode { x : Z; y : Z }.
Inductive Event : Set := | Go.
Record NodeOut := mkOut { node : Node; out : list Node }.
Section Machine.
Context {C : Constants}.
Definition NodeOK (s : Node) : Prop := 0 <= x s <= M /\\ 0 <= y s <= M.
Definition EventOK (e : Event) : Prop := match e with | Go => True end.
Definition InitNode : Node := mkNode 0 0.
Definition Step (s : Node) (e : Event) : NodeOut :=
  match e with
  | Go => let s := 0 in let _ := s in mkOut InitNode []
  end.
Definition Assumptions : Prop := M = 1.
End Machine.
";
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("ultrastate_rust_reads_shadow");
    let _gone = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    std::fs::write(base.join("Spec.v"), spec_v).unwrap();
    let core = CoreList::parse("crate shadow_core\ninstance mkConstants 1\n").unwrap();
    let tool = RocqTool::find(&repo_root(), None, None).unwrap();
    let spec = RocqReader::new(tool).read_spec(&base, &core).unwrap();
    let shape = CoreShape::validate(&spec).unwrap();
    let reads = rocq_arm_reads(&spec, &shape).unwrap();
    assert_eq!(reads.get("Go"), Some(&BTreeSet::new()));
}
