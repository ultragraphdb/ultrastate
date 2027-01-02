// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Builds sibling `lib/` and `proof/` temp dirs and fetches reachable `Proof.Spec.*` definitions.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use super::ast_items::{PrintedDef, PrintedSpec};
use super::parser::parse_print_block;
use super::tool::{RocqTool, LIB_ORDER};
use crate::RustGenError;

const ROOT_CANDIDATES: [&str; 12] = [
    "Constants",
    "Node",
    "Event",
    "NodeOut",
    "NodeOK",
    "EventOK",
    "LocalEventOK",
    "MessageOK",
    "of_message",
    "InitNode",
    "Step",
    "Assumptions",
];

static NEXT_TMP_ID: AtomicU64 = AtomicU64::new(0);

/// RAII temporary workspace holding sibling `lib/` and `proof/` directories.
pub(super) struct WorkDir {
    root: PathBuf,
    lib_dir: PathBuf,
    proof_dir: PathBuf,
}

impl WorkDir {
    pub(super) fn create(tool: &RocqTool, spec_path: &Path) -> Result<Self, RustGenError> {
        let pid = std::process::id();
        let seq = NEXT_TMP_ID.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!("ultrastate_rust_{pid}_{seq}"));
        let _stale = std::fs::remove_dir_all(&root);
        let lib_dir = root.join("lib");
        let proof_dir = root.join("proof");
        std::fs::create_dir_all(&lib_dir)
            .map_err(|error| RustGenError::at(lib_dir.display().to_string(), error.to_string()))?;
        std::fs::create_dir_all(&proof_dir).map_err(|error| {
            RustGenError::at(proof_dir.display().to_string(), error.to_string())
        })?;
        for name in LIB_ORDER {
            let src = tool.library().join(name);
            let dst = lib_dir.join(name);
            let _bytes = std::fs::copy(&src, &dst)
                .map_err(|error| RustGenError::at(src.display().to_string(), error.to_string()))?;
        }
        let spec_dst = proof_dir.join("Spec.v");
        let _bytes = std::fs::copy(spec_path, &spec_dst).map_err(|error| {
            RustGenError::at(spec_path.display().to_string(), error.to_string())
        })?;
        Ok(Self {
            root,
            lib_dir,
            proof_dir,
        })
    }

    pub(super) fn lib_dir(&self) -> &Path {
        &self.lib_dir
    }

    pub(super) fn proof_dir(&self) -> &Path {
        &self.proof_dir
    }

    pub(super) fn compile_base(&self, tool: &RocqTool) -> Result<(), RustGenError> {
        for name in LIB_ORDER {
            let _out = tool.compile(&self.lib_dir, &self.proof_dir, &self.lib_dir.join(name))?;
        }
        let _out = tool.compile(
            &self.lib_dir,
            &self.proof_dir,
            &self.proof_dir.join("Spec.v"),
        )?;
        Ok(())
    }

    pub(super) fn compile_exec(
        &self,
        tool: &RocqTool,
        exec_path: &Path,
    ) -> Result<(), RustGenError> {
        let exec_dst = self.proof_dir.join("Exec.v");
        let _bytes = std::fs::copy(exec_path, &exec_dst).map_err(|error| {
            RustGenError::at(exec_path.display().to_string(), error.to_string())
        })?;
        let _out = tool.compile(&self.lib_dir, &self.proof_dir, &exec_dst)?;
        Ok(())
    }
}

impl Drop for WorkDir {
    fn drop(&mut self) {
        let _ignored = std::fs::remove_dir_all(&self.root);
    }
}

/// Resolves `<rocq_folder>/Spec.v` (preferred) or `<rocq_folder>/out/Spec.v`.
pub(super) fn locate_spec(rocq_folder: &Path) -> Result<PathBuf, RustGenError> {
    let direct = rocq_folder.join("Spec.v");
    if direct.is_file() {
        return Ok(direct);
    }
    let generated = rocq_folder.join("out").join("Spec.v");
    if generated.is_file() {
        return Ok(generated);
    }
    Err(RustGenError::at(
        rocq_folder.display().to_string(),
        "no `Spec.v` or `out/Spec.v` found",
    ))
}

/// Loads all definitions transitively reachable from `candidates` in `module` (e.g.
/// `"Proof.Spec"` or `"Proof.Exec"`), optionally adding `<T>OK` predicates for discovered records
/// and inductives, and skipping names in `skip`.
pub(super) fn load_module_reachable(
    work: &WorkDir,
    tool: &RocqTool,
    module: &str,
    candidates: &[&str],
    include_ok: bool,
    skip: &BTreeSet<String>,
) -> Result<PrintedSpec, RustGenError> {
    let prefix = format!("{module}.");
    let roots = locate_names_in(work, tool, module, candidates)?;
    let mut visited: BTreeSet<String> = skip.clone();
    let mut queue = VecDeque::new();
    for root in roots {
        if visited.insert(root.clone()) {
            queue.push_back(root);
        }
    }
    let mut defs = BTreeMap::new();
    while !queue.is_empty() {
        let wave: Vec<String> = queue.drain(..).collect();
        let fetched = fetch_wave_in(work, tool, module, &wave)?;
        let mut ok_candidates = Vec::new();
        for (short, def) in fetched {
            let key = record_key_and_ok(&def, include_ok, &visited, &mut ok_candidates, short);
            let mut idents = Vec::new();
            def.collect_idents(&mut idents);
            for ident in idents {
                if let Some(target) = ident.strip_prefix(&prefix) {
                    if !target.is_empty() && visited.insert(target.to_owned()) {
                        queue.push_back(target.to_owned());
                    }
                }
            }
            let _prev = defs.insert(key, def);
        }
        if !ok_candidates.is_empty() {
            let refs: Vec<&str> = ok_candidates.iter().map(String::as_str).collect();
            for found_ok in locate_names_in(work, tool, module, &refs)? {
                if visited.insert(found_ok.clone()) {
                    queue.push_back(found_ok);
                }
            }
        }
    }
    Ok(PrintedSpec::new(defs))
}

fn record_key_and_ok(
    def: &PrintedDef,
    include_ok: bool,
    visited: &BTreeSet<String>,
    ok_candidates: &mut Vec<String>,
    short: String,
) -> String {
    match def {
        PrintedDef::Record(record) => {
            if include_ok {
                let ok = format!("{}OK", record.name());
                if !visited.contains(&ok)
                    && record.name() != "Constants"
                    && record.name() != "NodeOut"
                {
                    ok_candidates.push(ok);
                }
            }
            record.name().to_owned()
        }
        PrintedDef::Inductive(ind) => {
            if include_ok {
                let ok = format!("{}OK", ind.name());
                if !visited.contains(&ok) && ind.name() != "Event" && ind.name() != "Message" {
                    ok_candidates.push(ok);
                }
            }
            ind.name().to_owned()
        }
        PrintedDef::Definition { .. } => short,
    }
}

/// Loads all `Proof.Spec.*` definitions transitively reachable from the core root set,
/// plus `<T>OK` predicates for any discovered record or inductive type `T`.
pub(super) fn load_reachable(work: &WorkDir, tool: &RocqTool) -> Result<PrintedSpec, RustGenError> {
    load_module_reachable(
        work,
        tool,
        "Proof.Spec",
        &ROOT_CANDIDATES,
        true,
        &BTreeSet::new(),
    )
}

pub(super) fn locate_names_in(
    work: &WorkDir,
    tool: &RocqTool,
    module: &str,
    candidates: &[&str],
) -> Result<Vec<String>, RustGenError> {
    if candidates.is_empty() {
        return Ok(Vec::new());
    }
    let prefix = format!("{module}.");
    let mut script = format!("Require {module}.\n");
    for name in candidates {
        script.push_str(&format!(
            "Goal True. idtac \"===LOC {name}===\". Abort.\nLocate {prefix}{name}.\n"
        ));
    }
    script.push_str("Goal True. idtac \"===LOC_END===\". Abort.\n");
    let probe = work.proof_dir().join("LocateRoots.v");
    std::fs::write(&probe, script)
        .map_err(|error| RustGenError::at(probe.display().to_string(), error.to_string()))?;
    let stdout = tool.compile(work.lib_dir(), work.proof_dir(), &probe)?;
    let mut found = Vec::new();
    let mut current: Option<&str> = None;
    for line in stdout.lines() {
        let trimmed = line.trim();
        if let Some(name) = trimmed
            .strip_prefix("===LOC ")
            .and_then(|rest| rest.strip_suffix("==="))
        {
            current = candidates.iter().copied().find(|c| *c == name);
        } else if trimmed == "===LOC_END===" {
            current = None;
        } else if let Some(name) = current {
            let qualified = format!("{prefix}{name}");
            let is_match = [
                "Constant ",
                "Inductive ",
                "Record ",
                "CoInductive ",
                "Variant ",
            ]
            .iter()
            .any(|kind| {
                trimmed.strip_prefix(kind).is_some_and(|rest| {
                    rest == qualified || rest.starts_with(&format!("{qualified} "))
                })
            });
            if is_match && !found.iter().any(|existing| existing == name) {
                found.push(name.to_owned());
            }
        }
    }
    Ok(found)
}

fn fetch_wave_in(
    work: &WorkDir,
    tool: &RocqTool,
    module: &str,
    wave: &[String],
) -> Result<Vec<(String, PrintedDef)>, RustGenError> {
    let prefix = format!("{module}.");
    let mut script = format!(
        "Require {module}.\n\
         Set Printing All.\n\
         Set Printing Fully Qualified.\n\
         Set Printing Depth 100000.\n\
         Set Printing Width 10000.\n"
    );
    for name in wave {
        let qname = format!("{prefix}{name}");
        script.push_str(&format!(
            "Goal True. idtac \"===ABOUT {name}===\". Abort.\nAbout {qname}.\n\
             Goal True. idtac \"===PRINT {name}===\". Abort.\nPrint {qname}.\n\
             Goal True. idtac \"===END {name}===\". Abort.\n"
        ));
    }
    let probe = work.proof_dir().join("PrintWave.v");
    std::fs::write(&probe, script)
        .map_err(|error| RustGenError::at(probe.display().to_string(), error.to_string()))?;
    let stdout = tool.compile(work.lib_dir(), work.proof_dir(), &probe)?;
    let mut results = Vec::new();
    for name in wave {
        let about = extract_section(
            &stdout,
            &format!("===ABOUT {name}==="),
            &format!("===PRINT {name}==="),
        )?;
        let print = extract_section(
            &stdout,
            &format!("===PRINT {name}==="),
            &format!("===END {name}==="),
        )?;
        if is_opaque(&prefix, name, about) {
            return Err(RustGenError::at(
                name.clone(),
                "an opaque definition has no Rust counterpart",
            ));
        }
        let qname = format!("{prefix}{name}");
        let def = parse_print_block(&qname, print)?;
        results.push((name.clone(), def));
    }
    Ok(results)
}

fn extract_section<'a>(stdout: &'a str, start: &str, end: &str) -> Result<&'a str, RustGenError> {
    let from = stdout
        .find(start)
        .ok_or_else(|| RustGenError::new(format!("missing marker `{start}` in Rocq output")))?
        + start.len();
    let tail = &stdout[from..];
    let to = tail
        .find(end)
        .ok_or_else(|| RustGenError::new(format!("missing marker `{end}` in Rocq output")))?;
    Ok(tail[..to].trim())
}

fn is_opaque(prefix: &str, short: &str, about: &str) -> bool {
    let qualified = format!("{prefix}{short} is opaque");
    let unqualified = format!("{short} is opaque");
    about.lines().any(|line| {
        let trimmed = line.trim();
        trimmed == qualified || trimmed == unqualified
    })
}
