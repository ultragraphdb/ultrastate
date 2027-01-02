// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Emits multi-file cluster check binary `src/bin/check/{main,explore,states_emit,states_read}.rs`
//! with optional `#[cfg(feature = "explore")]` support for `ultrastate_sweep`.

mod explore_model;
mod explore_rs;
mod expr;
mod expr_calls;
mod expr_lower;
mod expr_match;
mod states_emit_fmt;
mod states_emit_rs;
mod states_read_parse;
mod states_read_rs;

use std::collections::{BTreeMap, BTreeSet};

use crate::{
    ArmCasePlan, ClusterSchema, CoreDomains, CoreList, CoreShape, FieldDomain, HistoryElem,
    HistoryField, PrintedCluster, PrintedSpec, RustGenError,
};

pub(super) const HEADER: &str = "\
// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the \"License\").
// SPDX-License-Identifier: Apache-2.0

";

/// Emits all four files of a cluster crate's multi-file `src/bin/check/` binary.
///
/// # Errors
/// Returns [`RustGenError`] if core case planning, cluster expression lowering, or `Text.v`
/// compatibility validation fails.
#[expect(
    clippy::too_many_arguments,
    reason = "cluster check binary emitter coordinates core case emitter, cluster schema, and sweep metadata"
)]
pub fn emit_cluster_check_bin(
    crate_name: &str,
    spec: &PrintedSpec,
    cluster: &PrintedCluster,
    shape: &CoreShape,
    domains: &CoreDomains,
    schema: &ClusterSchema,
    core_list: &CoreList,
    expected_reads: &BTreeMap<String, BTreeSet<String>>,
    arm_budget: usize,
) -> Result<(BTreeMap<String, String>, Vec<ArmCasePlan>), RustGenError> {
    let (core_fns, plans) = crate::types::check_emit::emit_check_core_fns(
        crate_name,
        spec,
        shape,
        domains,
        expected_reads,
        arm_budget,
    )?;
    let mut files = BTreeMap::new();
    let _m = files.insert("src/bin/check/main.rs".to_owned(), emit_main_rs(&core_fns));
    let _e = files.insert(
        "src/bin/check/explore.rs".to_owned(),
        explore_rs::emit_explore_rs(crate_name, spec, cluster, shape, domains, schema, core_list)?,
    );
    let _se = files.insert(
        "src/bin/check/states_emit.rs".to_owned(),
        states_emit_rs::emit_states_emit_rs(
            crate_name, spec, cluster, shape, domains, schema, core_list,
        )?,
    );
    let _sr = files.insert(
        "src/bin/check/states_read.rs".to_owned(),
        states_read_rs::emit_states_read_rs(
            crate_name, spec, cluster, shape, domains, schema, core_list,
        )?,
    );
    Ok((files, plans))
}

fn emit_main_rs(core_fns: &str) -> String {
    let mut out = String::from(HEADER);
    out.push_str(
        "//! Cluster check binary: writes core `Cases_<Arm>.v` files by default, and under\n\
         //! `--features explore` runs full or covering state exploration (`states` / `read`).\n\n\
         #[cfg(feature = \"explore\")]\n\
         mod explore;\n\
         #[cfg(feature = \"explore\")]\n\
         mod states_emit;\n\
         #[cfg(feature = \"explore\")]\n\
         mod states_read;\n\n\
         fn main() {\n\
             let args: Vec<String> = std::env::args().skip(1).collect();\n\
             if args.len() >= 2 && (args[1] == \"states\" || args[1] == \"read\") {\n\
                 run_explore_cmd(&args);\n\
                 return;\n\
             }\n\
             let out_dir = args.first().map_or(\".\", String::as_str);\n\
             emit_all_core_cases(std::path::Path::new(out_dir));\n\
         }\n\n\
         #[cfg(feature = \"explore\")]\n\
         fn run_explore_cmd(args: &[String]) {\n\
             let per_file = match args.get(2) {\n\
                 Some(raw) => match raw.parse::<usize>() {\n\
                     Ok(n) if n > 0 => n,\n\
                     Ok(_) | Err(_) => {\n\
                         eprintln!(\"invalid per-file state count `{raw}` (expected positive integer)\");\n\
                         std::process::exit(2);\n\
                     }\n\
                 },\n\
                 None => 5_000,\n\
             };\n\
             let dir = std::path::Path::new(&args[0]);\n\
             let res = if args[1] == \"states\" {\n\
                 explore::run_states(dir, per_file)\n\
             } else {\n\
                 explore::run_read(dir, per_file)\n\
             };\n\
             if let Err(err) = res {\n\
                 eprintln!(\"{err}\");\n\
                 std::process::exit(1);\n\
             }\n\
         }\n\n\
         #[cfg(not(feature = \"explore\"))]\n\
         fn run_explore_cmd(_args: &[String]) {\n\
             eprintln!(\"rebuild with `--features explore` to run `states` or `read`\");\n\
             std::process::exit(2);\n\
         }\n\n",
    );
    out.push_str(core_fns);
    out
}

pub(super) fn rust_ident(name: &str) -> String {
    let base = crate::to_snake_case(name);
    if base.is_empty() || base == "_" {
        return "_unused".to_owned();
    }
    match base.as_str() {
        "as" | "async" | "await" | "break" | "const" | "continue" | "crate" | "dyn" | "else"
        | "enum" | "extern" | "false" | "fn" | "for" | "if" | "impl" | "in" | "let" | "loop"
        | "match" | "mod" | "move" | "mut" | "pub" | "ref" | "return" | "self" | "static"
        | "struct" | "super" | "trait" | "true" | "try" | "type" | "unsafe" | "use" | "where"
        | "while" => format!("v_{base}"),
        _ => base,
    }
}

pub(super) fn contains_ident(code: &str, ident: &str) -> bool {
    let bytes = code.as_bytes();
    let needle = ident.as_bytes();
    let mut i = 0usize;
    while i + needle.len() <= bytes.len() {
        if &bytes[i..i + needle.len()] == needle {
            let before_ok = i == 0 || !is_ident_char(bytes[i - 1]);
            let after_idx = i + needle.len();
            let after_ok = after_idx == bytes.len() || !is_ident_char(bytes[after_idx]);
            if before_ok && after_ok {
                return true;
            }
        }
        i += 1;
    }
    false
}

const fn is_ident_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

pub(super) fn int_rust_ty(domains: &CoreDomains) -> &'static str {
    domains.int_width().as_rust()
}

pub(super) fn set_bits_rust_ty(domains: &CoreDomains) -> &'static str {
    domains.set_width().map_or("u64", crate::SetWidth::as_rust)
}

pub(super) fn to_i64_expr(expr: &str, dom: &FieldDomain, domains: &CoreDomains) -> String {
    if matches!(dom, FieldDomain::IntRange { .. }) && int_rust_ty(domains) == "i64" {
        expr.to_owned()
    } else {
        format!("i64::from({expr})")
    }
}

pub(super) fn narrow_int_expr(crate_name: &str, expr: &str, domains: &CoreDomains) -> String {
    if int_rust_ty(domains) == "i64" {
        expr.to_owned()
    } else {
        format!("{crate_name}::Int::try_from({expr}).unwrap_or(0)")
    }
}

pub(super) fn hist_elem_rust_ty(elem: &HistoryElem) -> String {
    match elem {
        HistoryElem::IntRange { .. } => "i64".to_owned(),
        HistoryElem::Bool => "bool".to_owned(),
        HistoryElem::Enum(n) | HistoryElem::Record(n) => n.clone(),
        HistoryElem::Pair(a, b) => {
            format!("({}, {})", hist_elem_rust_ty(a), hist_elem_rust_ty(b))
        }
        HistoryElem::Triple(a, b, c) => format!(
            "(({}, {}), {})",
            hist_elem_rust_ty(a),
            hist_elem_rust_ty(b),
            hist_elem_rust_ty(c)
        ),
    }
}

pub(super) fn hist_rust_ty(hist: &HistoryField) -> String {
    let mut ty = format!("Vec<{}>", hist_elem_rust_ty(hist.elem()));
    for idx in hist.indices().iter().rev() {
        let len = usize::try_from((idx.hi() - idx.lo() + 1).max(0)).unwrap_or(0);
        ty = format!("[{ty}; {len}]");
    }
    ty
}

pub(super) fn hist_param_ty(hist: &HistoryField) -> String {
    if hist.indices().is_empty() {
        format!("&[{}]", hist_elem_rust_ty(hist.elem()))
    } else {
        format!("&{}", hist_rust_ty(hist))
    }
}

pub(super) fn hist_empty_expr(hist: &HistoryField) -> String {
    if hist.indices().is_empty() {
        return "Vec::new()".to_owned();
    }
    let mut expr = "Vec::new()".to_owned();
    for _idx in hist.indices().iter().rev() {
        expr = format!("std::array::from_fn(|_| {expr})");
    }
    expr
}

pub(super) type HistoryOnlyRecord = (String, String, Vec<(String, String)>);

pub(super) fn collect_history_only_records(
    cluster: &PrintedCluster,
    domains: &CoreDomains,
    schema: &ClusterSchema,
) -> Vec<HistoryOnlyRecord> {
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for hist in schema.histories() {
        walk_hist_records(hist.elem(), &mut |r| {
            if domains.record_fields(r).is_some() || !seen.insert(r.to_owned()) {
                return;
            }
            if let Some(crate::PrintedDef::Record(rec)) = cluster.spec_defs().get(r) {
                let fields = rec
                    .fields()
                    .iter()
                    .map(|f| (f.name().to_owned(), "i64".to_owned()))
                    .collect();
                out.push((r.to_owned(), rec.constructor().to_owned(), fields));
            }
        });
    }
    out
}

pub(super) fn collect_used_types(
    shape: &CoreShape,
    domains: &CoreDomains,
    schema: &ClusterSchema,
) -> (BTreeSet<String>, BTreeSet<String>) {
    let mut recs = BTreeSet::new();
    let mut enums = BTreeSet::new();
    if let Some(fields) = domains.record_fields("Node") {
        for (_, d) in fields {
            walk_domain_types(d, domains, &mut recs, &mut enums);
        }
    }
    if let Some(msg) = shape.message() {
        let msg_vars = domains.all_inductives().get("Message");
        for v in msg.variants() {
            let args = msg_vars
                .and_then(|vs| {
                    vs.iter()
                        .find(|(n, _)| n == v.name())
                        .map(|(_, a)| a.as_slice())
                })
                .or_else(|| {
                    shape
                        .event_map()
                        .get(v.name())
                        .and_then(|ev| domains.event_args(ev))
                })
                .unwrap_or(&[]);
            for (_, d) in args {
                walk_domain_types(d, domains, &mut recs, &mut enums);
            }
        }
    }
    for hist in schema.histories() {
        walk_hist_types(hist.elem(), domains, &mut recs, &mut enums);
    }
    (recs, enums)
}

fn walk_domain_types(
    dom: &FieldDomain,
    domains: &CoreDomains,
    recs: &mut BTreeSet<String>,
    enums: &mut BTreeSet<String>,
) {
    match dom {
        FieldDomain::Enum(e) => {
            let _ins = enums.insert(e.clone());
        }
        FieldDomain::Record(r) | FieldDomain::OptRecord { record: r, .. } => {
            if r != "Node" && recs.insert(r.clone()) {
                if let Some(fields) = domains.record_fields(r) {
                    for (_, d) in fields {
                        walk_domain_types(d, domains, recs, enums);
                    }
                }
            }
        }
        FieldDomain::Fun { value, .. } => walk_domain_types(value, domains, recs, enums),
        FieldDomain::Seq { elem, .. } | FieldDomain::Table { elem, .. } => {
            walk_domain_types(elem, domains, recs, enums);
        }
        FieldDomain::IntRange { .. }
        | FieldDomain::Bool
        | FieldDomain::Inductive(_)
        | FieldDomain::Set { .. }
        | FieldDomain::Set2D { .. } => {}
    }
}

fn walk_hist_types(
    elem: &HistoryElem,
    domains: &CoreDomains,
    recs: &mut BTreeSet<String>,
    enums: &mut BTreeSet<String>,
) {
    match elem {
        HistoryElem::Enum(e) => {
            let _ins = enums.insert(e.clone());
        }
        HistoryElem::Record(r) => {
            if recs.insert(r.clone()) {
                if let Some(fields) = domains.record_fields(r) {
                    for (_, d) in fields {
                        walk_domain_types(d, domains, recs, enums);
                    }
                }
            }
        }
        HistoryElem::Pair(a, b) => {
            walk_hist_types(a, domains, recs, enums);
            walk_hist_types(b, domains, recs, enums);
        }
        HistoryElem::Triple(a, b, c) => {
            walk_hist_types(a, domains, recs, enums);
            walk_hist_types(b, domains, recs, enums);
            walk_hist_types(c, domains, recs, enums);
        }
        HistoryElem::IntRange { .. } | HistoryElem::Bool => {}
    }
}

fn walk_hist_records<F: FnMut(&str)>(elem: &HistoryElem, f: &mut F) {
    match elem {
        HistoryElem::Record(r) => f(r),
        HistoryElem::Pair(a, b) => {
            walk_hist_records(a, f);
            walk_hist_records(b, f);
        }
        HistoryElem::Triple(a, b, c) => {
            walk_hist_records(a, f);
            walk_hist_records(b, f);
            walk_hist_records(c, f);
        }
        HistoryElem::IntRange { .. } | HistoryElem::Bool | HistoryElem::Enum(_) => {}
    }
}
