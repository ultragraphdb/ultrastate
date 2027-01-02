// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Full-cluster and `unseen-state-read-back` self-test cases executed by
//! `gate --cluster --self-test`.

use std::io::Write;
use std::path::{Path, PathBuf};

use super::case::{ClusterCase, ClusterCaseKind, CLUSTER_CASES};
use super::{
    check_case_outcome, copy_dir, copy_file, reset_dir, stage_fixture_root, strip_receipts_in,
    write_file, CLUSTER_FIXTURES,
};
use crate::types::cluster_gate::runner::rewrite_staged_manifest;
use crate::types::cluster_gate::{emit, ClusterGate};
use crate::types::core_gate::manifest::audit_manifest;
use crate::utils::pins::{tla_rs_pin, ROCQ_VERSION};
use crate::utils::text_files::read_text;
use crate::{
    ClusterReceipt, CoreGate, CoreReceipt, Job, JobEnd, ReceiptError, RocqGate, RocqProof, Runner,
    SpecPaths, Status, CLUSTER, ROCQ, RUST,
};

const COUNTER_SRC: &str = "conformance/fixtures/rocq/counter";
const STILL_COMPUTED: &str = "still-computed";
const PATHS: &str = "spec = spec\nconfig = rocq/config\nlib = spec\npaper = spec\nout = out\n";

struct CounterBase {
    own: PathBuf,
    library: PathBuf,
    rocq_receipt: Vec<u8>,
    core_receipt: Vec<u8>,
}

pub(super) fn run_cluster_suite(
    gate: &ClusterGate,
    out: &mut impl Write,
    failures: &mut Vec<String>,
) -> Result<(), ReceiptError> {
    let own = gate.build.join("cluster-self-test");
    let Some(base) = seal_counter_base(gate, &own, failures)? else {
        return Ok(());
    };
    run_clean_counter(gate, &base, out, failures)?;
    for case in CLUSTER_CASES
        .iter()
        .filter(|c| c.kind() == ClusterCaseKind::Cluster)
    {
        match case.name() {
            "stale-core-receipt" => run_stale_core(gate, &base, case, out, failures)?,
            "unproved-covered-claim" => run_unproved_covered(gate, &base, case, out, failures)?,
            "unseen-state-read-back" => run_unseen_read_back(gate, &base, case, out, failures)?,
            other => failures.push(format!("unhandled cluster case `{other}`")),
        }
    }
    Ok(())
}

fn seal_counter_base(
    gate: &ClusterGate,
    own: &Path,
    failures: &mut Vec<String>,
) -> Result<Option<CounterBase>, ReceiptError> {
    let root = own.join("root").join("counter");
    let proof = root.join("proof");
    let library = ClusterReceipt::new(&gate.root, &gate.root, gate.library.as_deref()).library();
    stage_counter_checkout(&gate.root, &root, &proof, &library, None)?;

    let mut rocq_log = Vec::new();
    let rp = RocqGate::new(&root)
        .with_library(&library)
        .with_build(own.join("rocq-build"))
        .with_cases(proof.join("cases"))
        .with_rocq(gate.rocq.clone())
        .with_jobs(gate.jobs, gate.caps)
        .prove(&proof, &mut rocq_log)?;
    if !rp.is_proved() {
        let msg = String::from_utf8_lossy(&rocq_log);
        failures.push(format!("counter sibling Rocq proof was not proved:\n{msg}"));
        return Ok(None);
    }
    let files_dir = gate.root.join(CLUSTER_FIXTURES).join(STILL_COMPUTED);
    let mut core_log = Vec::new();
    let cp = CoreGate::new(&root)
        .with_library(&library)
        .with_build(own.join("core-build"))
        .with_files(&files_dir)
        .with_rocq(gate.rocq.clone())
        .with_jobs(gate.jobs, gate.caps)
        .verify(&proof, &mut core_log)?;
    if !cp.is_proved() {
        let msg = String::from_utf8_lossy(&core_log);
        failures.push(format!("counter sibling Core proof was not proved:\n{msg}"));
        return Ok(None);
    }
    let rocq_receipt = std::fs::read(proof.join(RocqProof::FOLDER).join(RocqProof::RECORD))
        .map_err(|e| ReceiptError::io(&proof, &e))?;
    let core_receipt = std::fs::read(proof.join(CoreReceipt::FOLDER).join(CoreReceipt::RECORD))
        .map_err(|e| ReceiptError::io(&proof, &e))?;
    Ok(Some(CounterBase {
        own: own.to_path_buf(),
        library,
        rocq_receipt,
        core_receipt,
    }))
}

fn run_clean_counter(
    gate: &ClusterGate,
    base: &CounterBase,
    out: &mut impl Write,
    failures: &mut Vec<String>,
) -> Result<(), ReceiptError> {
    let root = base.own.join("root").join("counter");
    let proof = root.join("proof");
    let files_dir = gate.root.join(CLUSTER_FIXTURES).join(STILL_COMPUTED);
    let mut text = Vec::new();
    let proved = ClusterGate::new(&root)
        .with_library(&base.library)
        .with_build(base.own.join("unproved-build"))
        .with_files(&files_dir)
        .with_rocq(gate.rocq.clone())
        .with_cargo(gate.cargo.clone())
        .with_jobs(gate.jobs, gate.caps)
        .verify_cluster(&proof, &mut text)?;
    let status = ClusterReceipt::new(&proof, &root, Some(&base.library))
        .compare()?
        .status();
    if proved.is_proved() && !proved.is_skipped() && status == Status::Current {
        emit(out, "self-test: proved: counter\n")?;
    } else {
        let log = String::from_utf8_lossy(&text);
        failures.push(format!(
            "counter, which holds no error, was not sealed ({status}):\n{log}"
        ));
    }
    Ok(())
}

fn run_stale_core(
    gate: &ClusterGate,
    base: &CounterBase,
    case: &ClusterCase,
    out: &mut impl Write,
    failures: &mut Vec<String>,
) -> Result<(), ReceiptError> {
    let root = base.own.join("root").join(case.name());
    let proof = root.join("proof");
    let overlay = gate.root.join(CLUSTER_FIXTURES).join(case.name());
    stage_counter_checkout(&gate.root, &root, &proof, &base.library, Some(&overlay))?;
    write_file(
        &proof.join(RocqProof::FOLDER).join(RocqProof::RECORD),
        &base.rocq_receipt,
    )?;
    write_file(
        &proof.join(CoreReceipt::FOLDER).join(CoreReceipt::RECORD),
        &base.core_receipt,
    )?;
    let files_dir = gate.root.join(CLUSTER_FIXTURES).join(STILL_COMPUTED);
    let mut text = Vec::new();
    let err = ClusterGate::new(&root)
        .with_library(&base.library)
        .with_build(base.own.join("cluster-build"))
        .with_files(&files_dir)
        .with_rocq(gate.rocq.clone())
        .with_cargo(gate.cargo.clone())
        .with_jobs(gate.jobs, gate.caps)
        .verify_cluster(&proof, &mut text);
    let ended = match err {
        Ok(p) => p
            .outcomes()
            .get(case.claim())
            .map(|o| (o.label(), o.to_string())),
        Err(e) => Some(("cannot run", e.to_string())),
    };
    if proof
        .join(ClusterReceipt::FOLDER)
        .join(ClusterReceipt::RECORD)
        .exists()
    {
        failures.push(format!("{}: cluster.receipt.md was written", case.name()));
        return Ok(());
    }
    check_case_outcome(case, ended, &text, out, failures)
}

fn run_unproved_covered(
    gate: &ClusterGate,
    base: &CounterBase,
    case: &ClusterCase,
    out: &mut impl Write,
    failures: &mut Vec<String>,
) -> Result<(), ReceiptError> {
    let root = base.own.join("root").join(case.name());
    let proof = root.join("proof");
    let overlay = gate.root.join(CLUSTER_FIXTURES).join(case.name());
    stage_counter_checkout(&gate.root, &root, &proof, &base.library, Some(&overlay))?;
    write_file(
        &proof.join(RocqProof::FOLDER).join(RocqProof::RECORD),
        &base.rocq_receipt,
    )?;
    let files_dir = gate.root.join(CLUSTER_FIXTURES).join(STILL_COMPUTED);
    let mut core_log = Vec::new();
    let cp = CoreGate::new(&root)
        .with_library(&base.library)
        .with_build(base.own.join("core-build"))
        .with_files(&files_dir)
        .with_rocq(gate.rocq.clone())
        .with_jobs(gate.jobs, gate.caps)
        .verify(&proof, &mut core_log)?;
    if !cp.is_proved() {
        let log = String::from_utf8_lossy(&core_log);
        failures.push(format!("{} sibling Core proof failed:\n{log}", case.name()));
        return Ok(());
    }
    let mut text = Vec::new();
    let proved = ClusterGate::new(&root)
        .with_library(&base.library)
        .with_build(base.own.join("unproved-build"))
        .with_files(&files_dir)
        .with_rocq(gate.rocq.clone())
        .with_cargo(gate.cargo.clone())
        .with_jobs(gate.jobs, gate.caps)
        .verify_cluster(&proof, &mut text)?;
    if proof
        .join(ClusterReceipt::FOLDER)
        .join(ClusterReceipt::RECORD)
        .exists()
    {
        failures.push(format!("{}: cluster.receipt.md was written", case.name()));
        return Ok(());
    }
    let ended = proved
        .outcomes()
        .get(case.claim())
        .map(|o| (o.label(), o.to_string()));
    check_case_outcome(case, ended, &text, out, failures)
}

fn run_unseen_read_back(
    gate: &ClusterGate,
    base: &CounterBase,
    case: &ClusterCase,
    out: &mut impl Write,
    failures: &mut Vec<String>,
) -> Result<(), ReceiptError> {
    let staged = stage_fixture_root(
        &gate.root,
        &base.own,
        case.name(),
        case.base(),
        Some(case.name()),
    )?;
    let cluster_build = base.own.join("cluster-build");
    let mut rocq_text = Vec::new();
    let states_ok = ClusterGate::new(&staged)
        .with_library(&base.library)
        .with_build(&cluster_build)
        .with_rocq(gate.rocq.clone())
        .with_jobs(gate.jobs, gate.caps)
        .verify_states(&staged.join("fixture"), &mut rocq_text)?;
    if !states_ok.is_proved() {
        let log = String::from_utf8_lossy(&rocq_text);
        failures.push(format!(
            "{}: Rocq unexpectedly rejected tampered States_1.v:\n{log}",
            case.name()
        ));
        return Ok(());
    }
    let target_dir = base.own.join("counter-core-target");
    let bin = stage_and_build_counter_core(gate, base, &target_dir)?;
    let ws_states = cluster_build.join("states/fixture/states_work");
    let runner = Runner::new(1, gate.caps);
    let job = Job::new(bin.into_os_string(), &cluster_build)
        .arg(&ws_states)
        .arg("read");
    let mut ended = None;
    let mut read_out = Vec::new();
    runner.run(vec![((), job)], |(), report| {
        read_out = report.output().to_vec();
        let text = String::from_utf8_lossy(&read_out).into_owned();
        ended = match report.end() {
            JobEnd::Finished(Some(0)) => None,
            JobEnd::Finished(_) => Some(("refused", text)),
            JobEnd::MemoryCap => Some(("memory cap", text)),
            JobEnd::TimeCap => Some(("time cap", text)),
        };
        Ok(Vec::new())
    })?;
    check_case_outcome(case, ended, &read_out, out, failures)
}

fn stage_and_build_counter_core(
    gate: &ClusterGate,
    base: &CounterBase,
    target_dir: &Path,
) -> Result<PathBuf, ReceiptError> {
    let crate_src = gate.root.join(COUNTER_SRC).join("out/counter_core");
    let bin = target_dir.join("release/check");
    if bin.is_file() {
        return Ok(bin);
    }
    let audited = audit_manifest(&crate_src, "counter_core", &gate.root, &base.library)
        .map_err(|p| ReceiptError::invalid(p.join("; ")))?;
    let staged = base.own.join("explorer_src/counter_core");
    reset_dir(&staged)?;
    let raw_toml = read_text(&crate_src.join("Cargo.toml"))?;
    let rewritten =
        rewrite_staged_manifest(&raw_toml, &audited, &crate_src, &gate.root, &base.library)?;
    write_file(&staged.join("Cargo.toml"), rewritten)?;
    for lock_src in [crate_src.join("Cargo.lock"), gate.root.join("Cargo.lock")] {
        if lock_src.is_file() {
            copy_file(&lock_src, &staged.join("Cargo.lock"))?;
            break;
        }
    }
    copy_dir(&crate_src.join("src"), &staged.join("src"))?;
    let runner = Runner::new(1, gate.caps);
    let job = Job::new(gate.cargo.clone(), &base.own).args([
        "build",
        "--release",
        "--features",
        "explore",
        "--bin",
        "check",
        "--target-dir",
        &target_dir.to_string_lossy(),
        "--manifest-path",
        &staged.join("Cargo.toml").to_string_lossy(),
    ]);
    let mut err = None;
    runner.run(vec![((), job)], |(), report| {
        if !report.succeeded() {
            err = Some(ReceiptError::invalid(format!(
                "building counter_core failed:\n{}",
                String::from_utf8_lossy(report.output())
            )));
        }
        Ok(Vec::new())
    })?;
    if let Some(error) = err {
        return Err(error);
    }
    Ok(bin)
}

fn stage_counter_checkout(
    repo_root: &Path,
    root: &Path,
    proof: &Path,
    library: &Path,
    overlay: Option<&Path>,
) -> Result<(), ReceiptError> {
    reset_dir(root)?;
    copy_dir(&repo_root.join(COUNTER_SRC), proof)?;
    strip_receipts_in(proof)?;
    if let Some(ov) = overlay {
        copy_dir(ov, proof)?;
        let fx = proof.join("fixture.txt");
        if fx.is_file() {
            std::fs::remove_file(&fx).map_err(|e| ReceiptError::io(&fx, &e))?;
        }
        strip_receipts_in(proof)?;
    }
    write_file(&proof.join(SpecPaths::FILE), PATHS)?;
    let toml_path = proof.join("out/counter_core/Cargo.toml");
    let sweep = library
        .parent()
        .and_then(Path::parent)
        .map(|p| p.join("crates/ultrastate_sweep"))
        .and_then(|p| p.canonicalize().ok())
        .ok_or_else(|| {
            ReceiptError::invalid("missing `crates/ultrastate_sweep` beside `--library`")
        })?;
    let raw = read_text(&toml_path)?;
    let needle = "../../../../../../crates/ultrastate_sweep";
    if !raw.contains(needle) {
        return Err(ReceiptError::invalid(format!(
            "{} is missing expected `{needle}` path",
            toml_path.display()
        )));
    }
    let patched = raw.replace(
        needle,
        &sweep
            .display()
            .to_string()
            .replace('\\', "\\\\")
            .replace('"', "\\\""),
    );
    write_file(&toml_path, patched)?;
    for rel in [ROCQ_VERSION, ROCQ, RUST, CLUSTER] {
        copy_file(&repo_root.join(rel), &root.join(rel))?;
    }
    write_file(&root.join(RocqProof::AXIOMS), "")?;
    let pin = format!("tla-rs = {}\n", tla_rs_pin(repo_root)?);
    write_file(&root.join("conformance/pins"), pin)?;
    Ok(())
}
