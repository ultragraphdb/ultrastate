// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Self-test for `CoreGate`: confirms `lease` passes and every planted fixture under
//! `conformance/fixtures/core/` ends in the exact outcome listed in `conformance/refused/rust.txt`.

mod case;

pub use case::{CoreCase, CORE_CASES};

use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};

use super::{emit, CoreGate};
use crate::utils::hash::{files_below, posix_relative};
use crate::utils::pins::{refused, ROCQ_VERSION};
use crate::{ClusterReceipt, CoreReceipt, ReceiptError, RocqGate, RocqProof, ROCQ, RUST};

const ROCQ_FIXTURES: &str = "conformance/fixtures/rocq";
const CORE_FIXTURES: &str = "conformance/fixtures/core";
const LEASE: &str = "lease";

struct StagedBase {
    own: PathBuf,
    library: PathBuf,
    step_fallback: Option<PathBuf>,
    rocq_receipt: Vec<u8>,
}

impl CoreGate {
    /// Verifies `lease` passes and every planted error under `conformance/fixtures/core/` fails
    /// with the exact claim, outcome label, and diagnostic recorded in `conformance/refused/rust.txt`
    /// and [`CORE_CASES`]. Returns 0 on success or 1 on any mismatch or unexpected outcome.
    pub fn self_test(&self, out: &mut impl Write) -> Result<u8, ReceiptError> {
        self.check_list()?;
        let mut failures = self.unlike()?;
        let Some(base) = self.stage_base(&mut failures)? else {
            for failure in &failures {
                emit(out, &format!("self-test failed: {failure}\n"))?;
            }
            return Ok(1);
        };
        let lease_proof = base.own.join("root").join(LEASE).join("proof");
        self.run_lease_base(&base, &lease_proof, out, &mut failures)?;
        let has_lemmas = self
            .root
            .join(CORE_FIXTURES)
            .join(LEASE)
            .join("lemmas")
            .is_dir();
        for case in CORE_CASES {
            if !has_lemmas || !self.root.join(CORE_FIXTURES).join(case.name()).is_dir() {
                continue;
            }
            match self.refuses_case(&base, &case)? {
                Ok(line) => emit(
                    out,
                    &format!("self-test: refused: {}: {line}\n", case.name()),
                )?,
                Err(text) => failures.push(format!(
                    "{} did not end as `{}`:\n{text}",
                    case.name(),
                    wanted(&case)
                )),
            }
        }
        for failure in &failures {
            emit(out, &format!("self-test failed: {failure}\n"))?;
        }
        Ok(u8::from(!failures.is_empty()))
    }

    fn stage_base(&self, failures: &mut Vec<String>) -> Result<Option<StagedBase>, ReceiptError> {
        let own = self.build.join("core-self-test");
        let base_root = own.join("root").join(LEASE);
        let proof = base_root.join("proof");
        reset_dir(&base_root)?;
        copy_dir(&self.root.join(ROCQ_FIXTURES).join(LEASE), &proof)?;
        strip_if_present(&proof.join(RocqProof::FOLDER).join(RocqProof::RECORD))?;
        strip_if_present(&proof.join(CoreReceipt::FOLDER).join(CoreReceipt::RECORD))?;
        strip_if_present(
            &proof
                .join(ClusterReceipt::FOLDER)
                .join(ClusterReceipt::RECORD),
        )?;

        let holder = CoreReceipt::new(&self.root, &self.root, self.library.as_deref());
        let library = holder.library();
        let step_fallback = if has_sibling_step(&library) {
            None
        } else {
            Some(holder.step_library())
        };
        copy_root_metadata(&self.root, &base_root, step_fallback.as_deref())?;

        let mut rocq_log = Vec::new();
        let rocq_proved = RocqGate::new(&base_root)
            .with_library(&library)
            .with_build(own.join("rocq-build"))
            .with_rocq(self.rocq.clone())
            .with_jobs(self.jobs, self.caps)
            .prove(&proof, &mut rocq_log)?;
        if !rocq_proved.is_proved() {
            let text = String::from_utf8_lossy(&rocq_log);
            failures.push(format!(
                "sibling Rocq proof for {LEASE} was not proved:\n{text}"
            ));
            return Ok(None);
        }
        let receipt_path = proof.join(RocqProof::FOLDER).join(RocqProof::RECORD);
        let rocq_receipt = std::fs::read(&receipt_path)
            .map_err(|error| ReceiptError::io(&receipt_path, &error))?;
        Ok(Some(StagedBase {
            own,
            library,
            step_fallback,
            rocq_receipt,
        }))
    }

    fn run_lease_base(
        &self,
        base: &StagedBase,
        proof: &Path,
        out: &mut impl Write,
        failures: &mut Vec<String>,
    ) -> Result<(), ReceiptError> {
        let files_dir = self.root.join(CORE_FIXTURES).join(LEASE);
        if !files_dir.join("lemmas").is_dir() {
            return Ok(());
        }
        let gate = self.case_gate(&base.own, LEASE, &base.library, &files_dir, None);
        let mut text = Vec::new();
        let proved = gate.verify(proof, &mut text)?;
        let sealed = proof
            .join(CoreReceipt::FOLDER)
            .join(CoreReceipt::RECORD)
            .is_file();
        if proved.is_proved() && !proved.is_skipped() && sealed {
            emit(out, &format!("self-test: proved: {LEASE}\n"))?;
        } else {
            let text = String::from_utf8_lossy(&text);
            failures.push(format!(
                "{LEASE}, which holds no error, was not proved:\n{text}"
            ));
        }
        Ok(())
    }

    fn refuses_case(
        &self,
        base: &StagedBase,
        case: &CoreCase,
    ) -> Result<Result<String, String>, ReceiptError> {
        let case_root = base.own.join("root").join(case.name());
        let proof = case_root.join("proof");
        reset_dir(&case_root)?;
        copy_dir(&self.root.join(ROCQ_FIXTURES).join(LEASE), &proof)?;
        strip_if_present(&proof.join(RocqProof::FOLDER).join(RocqProof::RECORD))?;
        strip_if_present(&proof.join(CoreReceipt::FOLDER).join(CoreReceipt::RECORD))?;
        strip_if_present(
            &proof
                .join(ClusterReceipt::FOLDER)
                .join(ClusterReceipt::RECORD),
        )?;
        write_file(
            &proof.join(RocqProof::FOLDER).join(RocqProof::RECORD),
            &base.rocq_receipt,
        )?;
        copy_dir(&self.root.join(CORE_FIXTURES).join(case.name()), &proof)?;
        copy_root_metadata(&self.root, &case_root, base.step_fallback.as_deref())?;

        let files_dir = self.root.join(CORE_FIXTURES).join(LEASE);
        let gate = self.case_gate(
            &base.own,
            case.name(),
            &base.library,
            &files_dir,
            Some(case),
        );
        let mut text = Vec::new();
        let ended = match gate.verify(&proof, &mut text) {
            Ok(proved) => proved
                .outcomes()
                .get(case.claim())
                .map(|o| (o.label(), o.to_string())),
            Err(error) => Some(("cannot run", error.to_string())),
        };
        let sealed = proof
            .join(CoreReceipt::FOLDER)
            .join(CoreReceipt::RECORD)
            .exists();
        let text = String::from_utf8_lossy(&text).into_owned();
        if sealed {
            return Ok(Err(format!(
                "{text}\ncore.receipt.md was unexpectedly written"
            )));
        }
        let shows = |line: &str| line.contains(case.reason());
        Ok(match ended {
            Some((label, line)) if label == case.expected() => {
                if text.lines().any(shows) || shows(&line) {
                    Ok(line)
                } else {
                    Err(text + &line)
                }
            }
            Some((_, line)) => Err(text + &line),
            None => Err(text),
        })
    }

    fn case_gate(
        &self,
        own: &Path,
        name: &str,
        library: &Path,
        files_dir: &Path,
        case: Option<&CoreCase>,
    ) -> Self {
        let caps = case.and_then(CoreCase::own_caps).unwrap_or(self.caps);
        let mut gate = Self::new(&own.join("root").join(name))
            .with_library(library)
            .with_build(own.join("core-build"))
            .with_files(files_dir)
            .with_rocq(self.rocq.clone())
            .with_rustc(self.rustc.clone())
            .with_jobs(self.jobs, caps);
        gate.expected_refused.clone_from(&self.expected_refused);
        gate.only_claim = case.map(|c| c.claim().to_owned());
        gate
    }

    fn unlike(&self) -> Result<Vec<String>, ReceiptError> {
        let mut listed = BTreeMap::new();
        let mut found = Vec::new();
        for line in refused(&self.root.join(RUST))? {
            let [name, outcome, _error] = &line[..] else {
                let why = format!("{RUST}: `{}` is no line of three fields", line.join("\t"));
                return Err(ReceiptError::invalid(why));
            };
            if listed.insert(name.clone(), outcome.clone()).is_some() {
                found.push(format!("{RUST} lists {name} more than once"));
            }
        }
        let planted: BTreeMap<String, String> = CORE_CASES
            .iter()
            .map(|c| (c.name().to_owned(), wanted(c)))
            .collect();
        for (name, outcome) in &listed {
            match planted.get(name) {
                None => found.push(format!("{RUST} lists {name}, which the gate does not run")),
                Some(want) if want != outcome => found.push(format!(
                    "{RUST} lists {name} as `{outcome}`, the gate wants `{want}`"
                )),
                Some(_) => {}
            }
        }
        for name in planted.keys().filter(|name| !listed.contains_key(*name)) {
            found.push(format!("{RUST} does not list {name}"));
        }
        let fixtures_dir = self.root.join(CORE_FIXTURES);
        let present = folders(&fixtures_dir)?;
        for name in planted.keys().filter(|name| !present.contains(name)) {
            found.push(format!("{CORE_FIXTURES} has no {name}"));
        }
        for name in &present {
            if !planted.contains_key(name) && name != LEASE {
                found.push(format!("{CORE_FIXTURES}/{name} is no case of the gate"));
            }
        }
        if !fixtures_dir.join(LEASE).join("lemmas").is_dir() {
            found.push(format!("{CORE_FIXTURES}/{LEASE}/lemmas is missing"));
        }
        Ok(found)
    }
}

fn wanted(case: &CoreCase) -> String {
    format!("{} {}", case.claim(), case.expected())
}

fn has_sibling_step(library: &Path) -> bool {
    library
        .parent()
        .is_some_and(|parent| parent.join("step").is_dir())
}

fn copy_root_metadata(
    from_root: &Path,
    to_root: &Path,
    step_fallback: Option<&Path>,
) -> Result<(), ReceiptError> {
    copy_file(&from_root.join(ROCQ_VERSION), &to_root.join(ROCQ_VERSION))?;
    copy_file(&from_root.join(ROCQ), &to_root.join(ROCQ))?;
    copy_file(&from_root.join(RUST), &to_root.join(RUST))?;
    write_file(&to_root.join(RocqProof::AXIOMS), "")?;
    if let Some(step_dir) = step_fallback {
        copy_dir(step_dir, &to_root.join(CoreReceipt::STEP_LIBRARY))?;
    }
    Ok(())
}

fn reset_dir(dir: &Path) -> Result<(), ReceiptError> {
    if dir.exists() {
        std::fs::remove_dir_all(dir).map_err(|error| ReceiptError::io(dir, &error))?;
    }
    std::fs::create_dir_all(dir).map_err(|error| ReceiptError::io(dir, &error))
}

fn strip_if_present(file: &Path) -> Result<(), ReceiptError> {
    if file.is_file() {
        std::fs::remove_file(file).map_err(|error| ReceiptError::io(file, &error))?;
    }
    Ok(())
}

fn folders(folder: &Path) -> Result<Vec<String>, ReceiptError> {
    let failed = |error: std::io::Error| ReceiptError::io(folder, &error);
    let mut found = Vec::new();
    for entry in std::fs::read_dir(folder).map_err(failed)? {
        let entry = entry.map_err(failed)?;
        if entry.path().is_dir() {
            found.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    found.sort();
    Ok(found)
}

fn copy_dir(from: &Path, to: &Path) -> Result<(), ReceiptError> {
    for file in files_below(from)? {
        copy_file(&file, &to.join(posix_relative(&file, from)))?;
    }
    Ok(())
}

fn copy_file(from: &Path, to: &Path) -> Result<(), ReceiptError> {
    let bytes = std::fs::read(from).map_err(|error| ReceiptError::io(from, &error))?;
    write_file(to, bytes)
}

fn write_file(file: &Path, bytes: impl AsRef<[u8]>) -> Result<(), ReceiptError> {
    let folder = file.parent().unwrap_or(file);
    std::fs::create_dir_all(folder)
        .and_then(|()| std::fs::write(file, bytes))
        .map_err(|error| ReceiptError::io(file, &error))
}
