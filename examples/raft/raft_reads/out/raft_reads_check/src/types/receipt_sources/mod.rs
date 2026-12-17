// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:34 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_reads/spec/RaftReads.tla
// Inputs:     sha256 0c0c8a52ed276646feb6bd74767ec711042f830b08e01d349dd0f69eae87b1f8
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxIndex = 1, MaxRead = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_reads examples/raft/raft_reads/spec examples/raft/raft_reads/spec/config/MCRaftReadsCluster.cfg examples/raft/raft_reads/out
// Content:    sha256 d8700660fa441ffdf3f018105ad5804dd953d2963645a19f7e2e8e1f16ac83b8

//! The type `ReceiptSources`.

mod receipt_sources_display;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use ultrastate_tla::TlaModel;

use crate::utils::core_files::CORE_FILES;
use crate::utils::sources::{code, crate_files, digest, header_values, sha256, REFUSED_SHA256};
use crate::{CheckArgs, CheckError};

/// The header lines of the generated files a receipt names, with the files that carry each
/// value.
const HEADERS: [&str; 4] = ["Generator", "Parser", "Inputs", "Obligations"];

/// What the claims of a receipt depend on: the SHA-256 of the configuration and of each module
/// the model reads, of the core, and of the list of the errors the checks refuse. For
/// information, the SHA-256 of the check crate and the values of the generated files' headers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReceiptSources {
    config: (String, String),
    modules: Vec<(String, String)>,
    core: (usize, String),
    check: (usize, String),
    headers: Vec<(&'static str, Vec<(String, usize)>)>,
}

impl ReceiptSources {
    /// The sources of a receipt that `args` describe, of `model`. The core is the code this binary
    /// was compiled from.
    ///
    /// # Errors
    /// [`CheckError::Usage`] without the list of the refused errors or when it cannot be read, and
    /// [`CheckError::Refused`] when it is not the list this crate was generated with.
    pub fn read(model: &TlaModel, args: &CheckArgs) -> Result<Self, CheckError> {
        same_list(args)?;
        let config = args.config();
        let name = (config.file_name())
            .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
        let bytes = std::fs::read(config).unwrap_or_default();
        let check = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let core = check.join("../raft_reads");
        let mut compiled = codes(&core, |path| !path.starts_with("src/"));
        compiled.extend(
            CORE_FILES.map(|(path, text)| (path.to_owned(), sha256(code(text).as_bytes()))),
        );
        let generated = codes(&check, |_| true);
        let crates = [core, check];
        Ok(Self {
            config: (name, sha256(&bytes)),
            modules: (model.module().sources().into_iter())
                .map(|(module, text)| (format!("{module}.tla"), sha256(text.as_bytes())))
                .collect(),
            core: (compiled.len(), digest(&compiled)),
            check: (generated.len(), digest(&generated)),
            headers: HEADERS
                .iter()
                .map(|key| (*key, header_values(&crates, key)))
                .collect(),
        })
    }
}

/// Refuses `args` whose list of refused errors is not the one this crate was generated with.
fn same_list(args: &CheckArgs) -> Result<(), CheckError> {
    let file = args.refused().unwrap_or(Path::new(""));
    let shown = file.display().to_string();
    let list = std::fs::read(file)
        .map_err(|error| CheckError::Usage(format!("--refused={shown}: {error}")))?;
    let found = sha256(&list);
    if found == REFUSED_SHA256 {
        return Ok(());
    }
    Err(CheckError::Refused { file: shown, found })
}

/// The SHA-256 of the code below the header of each file of the crate folder `dir` whose path in
/// it is `wanted`, by that path.
fn codes(dir: &Path, wanted: impl Fn(&str) -> bool) -> BTreeMap<String, String> {
    (crate_files(dir).into_iter())
        .filter_map(|file| {
            let parts = file.strip_prefix(dir).ok()?.iter();
            let path = parts
                .map(|part| part.to_string_lossy())
                .collect::<Vec<_>>()
                .join("/");
            let text = wanted(&path)
                .then(|| std::fs::read_to_string(&file))?
                .ok()?;
            Some((path, sha256(code(&text).as_bytes())))
        })
        .collect()
}
