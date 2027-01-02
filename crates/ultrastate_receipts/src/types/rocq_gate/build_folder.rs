// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeSet;
use std::fs::{File, TryLockError};
use std::path::{Path, PathBuf};

use super::plan::{Plan, UnitId};
use crate::utils::hash::{files_below, posix_relative, sha256, sha256_of};
use crate::ReceiptError;

/// Where the gate puts copies of the files it compiles, and what Rocq writes. Every path it gives
/// is from [`Self::root`], where Rocq runs.
///
/// ```text
/// lib/                    the shared library, as UltraState
/// <proof>/files/          every file of a proof, as Proof; of a lemma the attempt last tried
/// <proof>/tried/<n>/      the attempts of a lemma after the first, for rocq dep alone
/// <proof>/compared/       the files of the cases, as Cases
/// <proof>/probes/         the files the gate writes itself
/// <proof>/outputs/        what Rocq printed on a file it did not accept
/// ```
///
/// Beside a compiled file lies its key, `<file>.key`: a hash of the version of Rocq, the text and
/// the compiled forms of what it requires, and the hash of the compiled file. While both hold,
/// the file is not compiled again.
#[derive(Clone, Debug)]
pub(crate) struct BuildFolder {
    root: PathBuf,
    proof: String,
}

/// Lock guard for a build folder; explicitly unlocks on drop so a concurrent child `fork()` in
/// another thread cannot hold the `flock` open until `execve()`.
#[derive(Debug)]
pub(crate) struct BuildLock(File);

impl Drop for BuildLock {
    fn drop(&mut self) {
        let _unlocked = self.0.unlock();
    }
}

impl BuildFolder {
    /// The folder `root`, with that of the proof named `proof`, a path from the checkout's root.
    pub(super) fn new(root: &Path, proof: &str) -> Self {
        let proof = if proof.is_empty() { "root" } else { proof };
        Self {
            root: root.to_path_buf(),
            proof: proof.trim_start_matches('/').to_owned(),
        }
    }

    /// The folder in which Rocq runs.
    pub(super) fn root(&self) -> &Path {
        &self.root
    }

    /// The folder of the proof.
    fn folder(&self) -> PathBuf {
        self.root.join(&self.proof)
    }

    /// The folder where the cases lie unless another is named.
    pub(super) fn cases(&self) -> PathBuf {
        self.folder().join("cases")
    }

    /// The options that give Rocq the folders and their logical names.
    pub(super) fn options(&self) -> Vec<String> {
        let mut found = Vec::new();
        for (folder, name) in [
            ("lib".to_owned(), "UltraState"),
            (format!("{}/files", self.proof), "Proof"),
            (format!("{}/compared", self.proof), "Cases"),
        ] {
            found.extend(["-Q".to_owned(), folder, name.to_owned()]);
        }
        found
    }

    /// The file that is compiled as the unit `id`.
    pub(super) fn source(&self, id: &UnitId) -> String {
        match id {
            UnitId::Library(name) => format!("lib/{name}.v"),
            UnitId::Proof(name) => format!("{}/files/{name}.v", self.proof),
            UnitId::Case(name) => format!("{}/compared/{name}.v", self.proof),
        }
    }

    /// The copy of the candidate number `at` of `id` that `rocq dep` reads: the first lies where
    /// it is compiled, so that another file that requires the unit finds it.
    pub(super) fn laid_out(&self, id: &UnitId, at: usize) -> String {
        match id {
            UnitId::Proof(name) if at > 0 => format!("{}/tried/{at}/{name}.v", self.proof),
            UnitId::Proof(_) | UnitId::Library(_) | UnitId::Case(_) => self.source(id),
        }
    }

    /// The gate's own file on `name`.
    pub(super) fn probe(&self, name: &str) -> String {
        format!("{}/probes/{name}.v", self.proof)
    }

    /// Locks the folder for this gate until the returned guard is dropped or the gate ends; an
    /// error while another gate holds it.
    pub(crate) fn lock(root: &Path) -> Result<BuildLock, ReceiptError> {
        create(root)?;
        let path = root.join("lock");
        let file = File::create(&path).map_err(|error| ReceiptError::io(&path, &error))?;
        match file.try_lock() {
            Ok(()) => Ok(BuildLock(file)),
            Err(TryLockError::WouldBlock) => {
                let why = format!("another gate runs in {}", root.display());
                Err(ReceiptError::invalid(why))
            }
            Err(TryLockError::Error(error)) => Err(ReceiptError::io(&path, &error)),
        }
    }

    /// Writes a copy of every file of `plan` where [`Self::laid_out`] says, and removes what an
    /// earlier run left there of files that the plan does not have. Returns the copies.
    pub(super) fn lay_out(&self, plan: &Plan) -> Result<Vec<String>, ReceiptError> {
        let mut laid_out = BTreeSet::new();
        for (id, unit) in plan.units() {
            for (at, candidate) in unit.candidates.iter().enumerate() {
                let path = self.laid_out(id, at);
                self.write(&path, &candidate.text)?;
                let _new = laid_out.insert(path);
            }
        }
        for part in ["files", "tried", "compared", "probes", "outputs"] {
            self.sweep(&self.folder().join(part), &laid_out)?;
        }
        self.sweep(&self.root.join("lib"), &laid_out)?;
        for part in ["files", "compared"] {
            create(&self.folder().join(part))?;
        }
        Ok(laid_out.into_iter().collect())
    }

    /// Removes each file below `folder` that belongs to none of the files `kept`.
    fn sweep(&self, folder: &Path, kept: &BTreeSet<String>) -> Result<(), ReceiptError> {
        for file in files_below(folder)? {
            let path = posix_relative(&file, &self.root);
            let (parent, name) = path.rsplit_once('/').unwrap_or(("", &path));
            // `.L.aux` and `L.vo` belong to `L.v`.
            let stem = name.trim_start_matches('.').split('.').next();
            let source = format!("{parent}/{}.v", stem.unwrap_or_default());
            if !kept.contains(&source) {
                std::fs::remove_file(&file).map_err(|error| ReceiptError::io(&file, &error))?;
            }
        }
        Ok(())
    }

    /// Writes `bytes` to the file at `path`, with its folders.
    pub(super) fn write(&self, path: &str, bytes: &[u8]) -> Result<(), ReceiptError> {
        let file = self.root.join(path);
        create(file.parent().unwrap_or(&self.root))?;
        std::fs::write(&file, bytes).map_err(|error| ReceiptError::io(&file, &error))
    }

    /// Keeps what Rocq printed on `file`, a path from `rocq/` or a probe's name.
    pub(super) fn keep_output(&self, file: &str, output: &[u8]) -> Result<(), ReceiptError> {
        self.write(&format!("{}/outputs/{file}.txt", self.proof), output)
    }

    /// The key of the unit `id` compiled from `text` with Rocq `version`, over the compiled forms
    /// of `needs` as they lie in the folder.
    pub(super) fn key(
        &self,
        version: &str,
        id: &UnitId,
        text: &[u8],
        needs: &BTreeSet<UnitId>,
    ) -> Result<String, ReceiptError> {
        let mut named = format!("{version}\n{}\n{}\n", self.source(id), sha256(text));
        for needed in needs {
            let compiled = self.compiled(needed)?.unwrap_or_default();
            named.push_str(&format!("{} {compiled}\n", self.source(needed)));
        }
        Ok(sha256(named))
    }

    /// Whether the compiled file of `id` is there and was written under `key`.
    pub(super) fn is_built(&self, id: &UnitId, key: &str) -> Result<bool, ReceiptError> {
        let Some(compiled) = self.compiled(id)? else {
            return Ok(false);
        };
        let held = std::fs::read_to_string(self.beside(id, "key")).unwrap_or_default();
        Ok(held == format!("{key} {compiled}\n"))
    }

    /// Notes that the compiled file of `id` was written under `key`; an error where Rocq wrote
    /// none.
    pub(super) fn built(&self, id: &UnitId, key: &str) -> Result<(), ReceiptError> {
        let Some(compiled) = self.compiled(id)? else {
            let why = format!("rocq wrote no {}o", self.source(id));
            return Err(ReceiptError::invalid(why));
        };
        let file = self.beside(id, "key");
        std::fs::write(&file, format!("{key} {compiled}\n"))
            .map_err(|error| ReceiptError::io(&file, &error))
    }

    /// Writes `text` as the source of `id` and removes what an earlier file gave.
    pub(super) fn place(&self, id: &UnitId, text: &[u8]) -> Result<(), ReceiptError> {
        for suffix in ["vo", "key"] {
            let file = self.beside(id, suffix);
            if file.exists() {
                std::fs::remove_file(&file).map_err(|error| ReceiptError::io(&file, &error))?;
            }
        }
        self.write(&self.source(id), text)
    }

    /// The hash of the compiled file of `id`.
    fn compiled(&self, id: &UnitId) -> Result<Option<String>, ReceiptError> {
        sha256_of(&self.beside(id, "vo"))
    }

    fn beside(&self, id: &UnitId, suffix: &str) -> PathBuf {
        self.root.join(self.source(id)).with_extension(suffix)
    }
}

fn create(folder: &Path) -> Result<(), ReceiptError> {
    std::fs::create_dir_all(folder).map_err(|error| ReceiptError::io(folder, &error))
}
