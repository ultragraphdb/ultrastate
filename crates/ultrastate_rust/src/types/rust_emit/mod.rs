// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

pub(crate) mod absent;
mod expr;
mod expr_app;
mod expr_builtins;
mod expr_kind;
mod expr_node;
mod expr_quant;
mod manifest;
mod ops;
mod step;
mod types;
mod types_inductive;

use std::collections::BTreeMap;

use crate::{CoreDomains, CoreList, CoreShape, PrintedSpec, RustGenError};

/// Manifest mode for the emitted Rust crate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ManifestMode {
    /// Inherits metadata and lints from the enclosing Cargo workspace.
    Workspace,
    /// Self-contained crate with `[workspace]`, explicit metadata, and explicit `[lints]`.
    Standalone,
}

/// Optional `ultrastate_sweep` dependency configuration behind `[features] explore`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SweepDep {
    /// No `explore` feature or `ultrastate_sweep` dependency (single-machine cores).
    None,
    /// Workspace dependency (`{ workspace = true, optional = true }`).
    Workspace,
    /// Local path dependency (`{ path = "...", optional = true }`).
    Path(String),
    /// Pinned UltraState git revision (`rev` is 40 lowercase hex chars).
    Git {
        /// Exact 40-character lowercase hex commit SHA.
        rev: String,
    },
}

/// Generated core crate files keyed by path relative to the crate root (e.g. `"src/lib.rs"`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmittedCrate {
    crate_name: String,
    files: BTreeMap<String, String>,
}

impl EmittedCrate {
    /// Creates an emitted crate wrapper (also used by `check_emit` to add `src/bin/check.rs`).
    #[must_use]
    pub const fn new(crate_name: String, files: BTreeMap<String, String>) -> Self {
        Self { crate_name, files }
    }

    /// Generated crate package name.
    #[must_use]
    pub fn crate_name(&self) -> &str {
        &self.crate_name
    }

    /// All emitted files keyed by crate-relative path.
    #[must_use]
    pub const fn files(&self) -> &BTreeMap<String, String> {
        &self.files
    }

    /// Inserts or replaces a single generated file (e.g. `src/bin/check.rs`).
    pub fn insert_file(&mut self, rel_path: String, content: String) {
        let _prev = self.files.insert(rel_path, content);
    }

    /// Library source files only (strictly excluding `src/bin/` and non-Rust files), in
    /// deterministic path order, for `ultrastate_reads::CoreSource::parse`.
    #[must_use]
    pub fn library_sources(&self) -> Vec<(&str, &str)> {
        self.files
            .iter()
            .filter(|(path, _)| {
                path.starts_with("src/") && path.ends_with(".rs") && !path.starts_with("src/bin/")
            })
            .map(|(path, text)| (path.as_str(), text.as_str()))
            .collect()
    }
}

/// Emits a deterministic `no_std`, `#![forbid(unsafe_code)]`, zero-dependency Rust core crate.
///
/// Cluster crates in `Workspace` mode automatically receive optional `ultrastate_sweep` behind
/// `[features] explore`; single-machine crates receive none.
///
/// # Errors
/// Returns [`RustGenError`] if any expression or type in the validated core cannot be lowered.
pub fn emit_rust_crate(
    spec: &PrintedSpec,
    shape: &CoreShape,
    domains: &CoreDomains,
    core_list: &CoreList,
    manifest_mode: ManifestMode,
) -> Result<EmittedCrate, RustGenError> {
    let sweep_dep = if core_list.cluster().cluster_name().is_some()
        && manifest_mode == ManifestMode::Workspace
    {
        SweepDep::Workspace
    } else {
        SweepDep::None
    };
    emit_rust_crate_with_sweep(spec, shape, domains, core_list, manifest_mode, &sweep_dep)
}

/// Emits a deterministic `no_std`, `#![forbid(unsafe_code)]`, zero-dependency Rust core crate with
/// an explicit [`SweepDep`] configuration for `[features] explore`.
///
/// # Errors
/// Returns [`RustGenError`] if any expression or type in the validated core cannot be lowered.
pub fn emit_rust_crate_with_sweep(
    spec: &PrintedSpec,
    shape: &CoreShape,
    domains: &CoreDomains,
    core_list: &CoreList,
    manifest_mode: ManifestMode,
    sweep_dep: &SweepDep,
) -> Result<EmittedCrate, RustGenError> {
    let crate_name = core_list.crate_name().to_owned();
    let derive_ord = core_list.cluster().cluster_name().is_some();
    let mut files = BTreeMap::new();
    let _m = files.insert(
        "Cargo.toml".to_owned(),
        manifest::emit_manifest(&crate_name, manifest_mode, sweep_dep),
    );
    let _l = files.insert("src/lib.rs".to_owned(), emit_lib_rs(shape, domains));
    let _t = files.insert(
        "src/types.rs".to_owned(),
        types::emit_types(spec, shape, domains, derive_ord)?,
    );
    let _o = files.insert("src/ops.rs".to_owned(), ops::emit_ops(domains));
    let _s = files.insert(
        "src/step.rs".to_owned(),
        step::emit_step(spec, shape, domains)?,
    );
    Ok(EmittedCrate::new(crate_name, files))
}

fn emit_lib_rs(shape: &CoreShape, domains: &CoreDomains) -> String {
    let mut out = String::from(
        "// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.\n\
         //\n\
         // Licensed under the Apache License, Version 2.0 (the \"License\").\n\
         // SPDX-License-Identifier: Apache-2.0\n\
         \n\
         //! Generated `no_std`, zero-allocation Rust core.\n\
         \n\
         #![no_std]\n\
         #![forbid(unsafe_code)]\n\
         \n\
         mod ops;\n\
         mod step;\n\
         mod types;\n\
         \n\
         pub use ops::{\n\
             andb, bool_eqb, card, choose, list_app, list_cons, list_existsb, list_filter,\n\
             list_flat_map, list_forallb, list_map, list_nil, look, majb, members, negb, orb,\n\
             seq_elt, seq_len, seq_nilb, subsetb, tabulate, upd, z_add, z_div, z_eqb, z_leb,\n\
             z_ltb, z_mod, z_sub, zr,\n\
         };\n\
         pub use step::{init_node, step};\n",
    );
    let mut exports: Vec<String> = vec![
        "Int".to_owned(),
        "Node".to_owned(),
        "NodeOut".to_owned(),
        "Event".to_owned(),
    ];
    if domains.set_width().is_some() {
        exports.push("Set".to_owned());
        exports.push("SetBits".to_owned());
    }
    if domains.max_out_len() > 1 {
        exports.push("OutSeq".to_owned());
    }
    if shape
        .event()
        .variants()
        .iter()
        .any(|v| !v.params().is_empty())
    {
        exports.push("EventCase".to_owned());
    }
    if let Some(msg) = shape.message() {
        exports.push("Message".to_owned());
        if msg.variants().iter().any(|v| !v.params().is_empty()) {
            exports.push("MessageCase".to_owned());
        }
    }
    for name in domains.all_records().keys() {
        if name != "Node" {
            exports.push(name.clone());
        }
    }
    for name in domains.all_enums().keys() {
        if name != "Event" {
            exports.push(name.clone());
        }
    }
    for name in domains.all_inductives().keys() {
        if name != "Event" {
            exports.push(name.clone());
            exports.push(format!("{name}Case"));
        }
    }
    for (name, _, _) in collect_seq_structs(domains) {
        exports.push(name);
    }
    exports.sort();
    exports.dedup();
    out.push_str(&format!("pub use types::{{{}}};\n", exports.join(", ")));
    out
}

pub(super) fn collect_seq_structs(
    domains: &CoreDomains,
) -> std::collections::BTreeSet<(String, usize, (String, String))> {
    let mut needed = std::collections::BTreeSet::new();
    for fields in domains.all_records().values() {
        for (_, dom) in fields {
            collect_seqs_in(dom, domains, &mut needed);
        }
    }
    for variants in domains.all_inductives().values() {
        for (_, args) in variants {
            for (_, dom) in args {
                collect_seqs_in(dom, domains, &mut needed);
            }
        }
    }
    for ctor in domains.event_arg_names() {
        if let Some(args) = domains.event_args(ctor) {
            for (_, dom) in args {
                collect_seqs_in(dom, domains, &mut needed);
            }
        }
    }
    needed
}

fn collect_seqs_in(
    dom: &crate::FieldDomain,
    domains: &CoreDomains,
    out: &mut std::collections::BTreeSet<(String, usize, (String, String))>,
) {
    match dom {
        crate::FieldDomain::Seq { max_len, elem } => {
            collect_seqs_in(elem, domains, out);
            let elem_ty = rust_type_for(elem, domains);
            let fill = fill_expr_for(elem, domains);
            let _ins = out.insert((
                seq_struct_name(*max_len, &elem_ty),
                *max_len,
                (elem_ty, fill),
            ));
        }
        crate::FieldDomain::Fun { value, .. } => collect_seqs_in(value, domains, out),
        crate::FieldDomain::Table { elem, .. } => collect_seqs_in(elem, domains, out),
        crate::FieldDomain::IntRange { .. }
        | crate::FieldDomain::Bool
        | crate::FieldDomain::Enum(_)
        | crate::FieldDomain::Record(_)
        | crate::FieldDomain::Inductive(_)
        | crate::FieldDomain::Set { .. }
        | crate::FieldDomain::Set2D { .. }
        | crate::FieldDomain::OptRecord { .. } => {}
    }
}

pub(super) fn rust_type_for(domain: &crate::FieldDomain, _domains: &CoreDomains) -> String {
    match domain {
        crate::FieldDomain::IntRange { .. } => "Int".to_owned(),
        crate::FieldDomain::Bool => "bool".to_owned(),
        crate::FieldDomain::Enum(name)
        | crate::FieldDomain::Record(name)
        | crate::FieldDomain::Inductive(name)
        | crate::FieldDomain::OptRecord { record: name, .. } => name.clone(),
        crate::FieldDomain::Fun { lo, hi, value } => {
            let len = usize::try_from((hi - lo + 1).max(0)).unwrap_or(0);
            format!("[{}; {len}]", rust_type_for(value, _domains))
        }
        crate::FieldDomain::Set { .. } => "Set".to_owned(),
        crate::FieldDomain::Set2D {
            outer_lo, outer_hi, ..
        } => {
            let len = usize::try_from((outer_hi - outer_lo + 1).max(0)).unwrap_or(0);
            format!("[Set; {len}]")
        }
        crate::FieldDomain::Seq { max_len, elem } => {
            seq_struct_name(*max_len, &rust_type_for(elem, _domains))
        }
        crate::FieldDomain::Table { lo, hi, elem } => {
            let len = usize::try_from((hi - lo + 1).max(0)).unwrap_or(0);
            format!("[{}; {len}]", rust_type_for(elem, _domains))
        }
    }
}

pub(super) fn seq_struct_name(max_len: usize, elem_ty: &str) -> String {
    let clean: String = elem_ty
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '_' })
        .collect();
    format!("Seq{clean}{max_len}")
}

pub(super) fn fill_expr_for(domain: &crate::FieldDomain, domains: &CoreDomains) -> String {
    match domain {
        crate::FieldDomain::IntRange { lo, .. } => format!("{lo}"),
        crate::FieldDomain::Bool => "false".to_owned(),
        crate::FieldDomain::Enum(name) => {
            let first = domains
                .all_enums()
                .get(name)
                .and_then(|v| v.first())
                .map_or("Default", String::as_str);
            format!("{name}::{}", domains.names().rust_variant(name, first))
        }
        crate::FieldDomain::Record(name) | crate::FieldDomain::OptRecord { record: name, .. } => {
            format!("{name}::FILL")
        }
        crate::FieldDomain::Inductive(name) => format!("{name}::FILL"),
        crate::FieldDomain::Fun { lo, hi, value } => {
            let len = usize::try_from((hi - lo + 1).max(0)).unwrap_or(0);
            format!("[{}; {len}]", fill_expr_for(value, domains))
        }
        crate::FieldDomain::Set { .. } => "Set::EMPTY".to_owned(),
        crate::FieldDomain::Set2D {
            outer_lo, outer_hi, ..
        } => {
            let len = usize::try_from((outer_hi - outer_lo + 1).max(0)).unwrap_or(0);
            format!("[Set::EMPTY; {len}]")
        }
        crate::FieldDomain::Seq { max_len, elem } => {
            let name = seq_struct_name(*max_len, &rust_type_for(elem, domains));
            format!("{name}::EMPTY")
        }
        crate::FieldDomain::Table { lo, hi, elem } => {
            let len = usize::try_from((hi - lo + 1).max(0)).unwrap_or(0);
            format!("[{}; {len}]", fill_expr_for(elem, domains))
        }
    }
}
