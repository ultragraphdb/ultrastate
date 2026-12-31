// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Computes Rocq-side per-arm read sets and verifies emitted Rust cores with `ultrastate_reads`.

use std::collections::{BTreeMap, BTreeSet};

use ultrastate_reads::CoreSource;

use crate::{
    Arg, AstTerm, CoreDomains, CoreShape, EmittedCrate, PrintedDef, PrintedSpec, RustGenError,
};

const PROOF_PREFIX: &str = "Proof.Spec.";

type NodeVars = BTreeMap<String, BTreeSet<String>>;

/// Computes the Rocq-side read set (field names of `Node`) for each `Step` arm in declaration order.
///
/// # Errors
/// Returns [`RustGenError`] if `Step` is not a `match` on its `Event` parameter.
pub fn rocq_arm_reads(
    spec: &PrintedSpec,
    shape: &CoreShape,
) -> Result<BTreeMap<String, BTreeSet<String>>, RustGenError> {
    let AstTerm::Match { branches, .. } = shape.step_body() else {
        return Err(RustGenError::at(
            "Step",
            "`Step` body must be a single `match` on its `Event` parameter",
        ));
    };
    let node_ctor = shape.node().constructor();
    let node_out_ctor = shape.node_out_ctor();
    let node_fields: Vec<&str> = shape.node().fields().iter().map(|f| f.name()).collect();
    let all_fields: BTreeSet<String> = node_fields.iter().map(|&f| f.to_owned()).collect();
    let mut result = BTreeMap::new();
    for br in branches {
        let arm = br
            .constructor()
            .strip_prefix(PROOF_PREFIX)
            .unwrap_or(br.constructor());
        let mut node_vars = NodeVars::new();
        let _ins = node_vars.insert(shape.step_node_param().to_owned(), all_fields.clone());
        let mut walker = ReadWalker {
            spec,
            node_ctor,
            node_out_ctor,
            node_fields: &node_fields,
            reads: BTreeSet::new(),
            visited_helpers: BTreeSet::new(),
        };
        walker.visit(br.body(), &node_vars);
        let _prev = result.insert(arm.to_owned(), walker.reads);
    }
    Ok(result)
}

/// Checks `emitted`'s library sources (strictly excluding `src/bin/`) with `ultrastate_reads`,
/// refusing any arm that reads the whole node or any field outside `expected_reads`.
///
/// # Errors
/// Returns [`RustGenError`] on parse failure, forbidden construct, whole-node read, unmapped
/// identifier, or extra field read.
pub fn verify_reads(
    emitted: &EmittedCrate,
    domains: &CoreDomains,
    expected_reads: &BTreeMap<String, BTreeSet<String>>,
) -> Result<(), RustGenError> {
    let lib_files = emitted.library_sources();
    if lib_files
        .iter()
        .any(|(path, _)| path.starts_with("src/bin/"))
    {
        return Err(RustGenError::new(
            "internal error: `src/bin/` passed to CoreSource::parse",
        ));
    }
    let source = CoreSource::parse(&lib_files)
        .map_err(|err| RustGenError::at("reads_check", err.to_string()))?;
    let rust_arms = source
        .arm_reads()
        .map_err(|err| RustGenError::at("reads_check", err.to_string()))?;
    for arm in rust_arms {
        let rocq_arm = domains
            .names()
            .rocq_variant("Event", arm.tag())
            .ok_or_else(|| {
                RustGenError::at(
                    arm.tag(),
                    format!("unmapped Event variant `{}` in generated core", arm.tag()),
                )
            })?;
        if let Some(why) = arm.whole() {
            return Err(RustGenError::at(
                rocq_arm,
                format!("generated arm reads the whole node: {why}"),
            ));
        }
        let expected = expected_reads.get(rocq_arm).ok_or_else(|| {
            RustGenError::at(
                rocq_arm,
                format!("missing expected read set for arm `{rocq_arm}`"),
            )
        })?;
        for rust_field in arm.fields() {
            let rocq_field = domains
                .names()
                .rocq_field("Node", rust_field)
                .ok_or_else(|| {
                    RustGenError::at(
                        rocq_arm,
                        format!("unmapped Node field `{rust_field}` in generated core"),
                    )
                })?;
            if !expected.contains(rocq_field) {
                return Err(RustGenError::at(
                    rocq_arm,
                    format!(
                        "generated arm reads `{rocq_field}`, which is outside `Step_reads_{rocq_arm}`"
                    ),
                ));
            }
        }
    }
    Ok(())
}

struct ReadWalker<'a> {
    spec: &'a PrintedSpec,
    node_ctor: &'a str,
    node_out_ctor: &'a str,
    node_fields: &'a [&'a str],
    reads: BTreeSet<String>,
    visited_helpers: BTreeSet<String>,
}

impl ReadWalker<'_> {
    fn visit(&mut self, term: &AstTerm, node_vars: &NodeVars) {
        match term {
            AstTerm::Ident(name) => {
                if let Some(fields) = node_vars.get(name) {
                    for f in fields {
                        let _ins = self.reads.insert(f.clone());
                    }
                } else if let Some(short) = name.strip_prefix(PROOF_PREFIX) {
                    self.follow_helper(short, &[], node_vars);
                }
            }
            AstTerm::Let {
                name, value, body, ..
            } => {
                self.visit(value, node_vars);
                let mut next_vars = node_vars.clone();
                let mut seen = BTreeSet::new();
                let preserved = preserved_node_fields(
                    self.spec,
                    self.node_ctor,
                    self.node_fields,
                    value,
                    node_vars,
                    &mut seen,
                );
                if preserved.is_empty() {
                    let _rm = next_vars.remove(name);
                } else {
                    let _ins = next_vars.insert(name.clone(), preserved);
                }
                self.visit(body, &next_vars);
            }
            AstTerm::Fun { binders, body } | AstTerm::Forall { binders, body } => {
                let mut next_vars = node_vars.clone();
                for b in binders {
                    let _rm = next_vars.remove(b.name());
                }
                self.visit(body, &next_vars);
            }
            AstTerm::Match {
                scrutinee,
                branches,
                ..
            } => {
                self.visit(scrutinee, node_vars);
                for br in branches {
                    let mut next_vars = node_vars.clone();
                    for b in br.binders() {
                        let _rm = next_vars.remove(b);
                    }
                    self.visit(br.body(), &next_vars);
                }
            }
            AstTerm::App { head, args, .. } => self.visit_app(head, args, node_vars),
            AstTerm::Fix { .. } => {
                for &f in self.node_fields {
                    let _ins = self.reads.insert(f.to_owned());
                }
            }
            AstTerm::Int(_) | AstTerm::BigInt(_) | AstTerm::Bool(_) | AstTerm::Sort(_) => {}
        }
    }

    fn visit_app(&mut self, head: &AstTerm, args: &[Arg], node_vars: &NodeVars) {
        let AstTerm::Ident(qname) = head else {
            self.visit(head, node_vars);
            for a in args {
                self.visit(a.term(), node_vars);
            }
            return;
        };
        let Some(short) = qname.strip_prefix(PROOF_PREFIX) else {
            for a in args {
                self.visit(a.term(), node_vars);
            }
            return;
        };
        if short == self.node_out_ctor && args.len() == 2 {
            // Returning a live node variable in `NodeOut.node` is not a field read.
            if !is_bare_node_var(args[0].term(), node_vars) {
                self.visit(args[0].term(), node_vars);
            }
            self.visit(args[1].term(), node_vars);
            return;
        }
        if short == self.node_ctor && args.len() == self.node_fields.len() {
            for (&fname, arg) in self.node_fields.iter().zip(args) {
                if is_unchanged_node_proj(arg.term(), fname, node_vars) {
                    continue;
                }
                if let Some((k_t, v_t)) = as_upd_of_node_proj(arg.term(), fname, node_vars) {
                    self.visit(k_t, node_vars);
                    self.visit(v_t, node_vars);
                    continue;
                }
                self.visit(arg.term(), node_vars);
            }
            return;
        }
        if self.node_fields.contains(&short) {
            for pos in [0usize, 1usize] {
                if let Some(AstTerm::Ident(n)) = args.get(pos).map(Arg::term) {
                    if let Some(fields) = node_vars.get(n) {
                        if fields.contains(short) {
                            let _ins = self.reads.insert(short.to_owned());
                        }
                        for extra in &args[pos + 1..] {
                            self.visit(extra.term(), node_vars);
                        }
                        return;
                    }
                }
            }
        }
        self.follow_helper(short, args, node_vars);
    }

    fn follow_helper(&mut self, short: &str, args: &[Arg], node_vars: &NodeVars) {
        let Some(PrintedDef::Definition { body, .. }) = self.spec.get(short) else {
            for a in args {
                self.visit(a.term(), node_vars);
            }
            return;
        };
        let mut binders = Vec::new();
        let mut inner = body;
        while let AstTerm::Fun {
            binders: group,
            body: next,
        } = inner
        {
            binders.extend(group.iter().cloned());
            inner = next;
        }
        let mut inner_node_vars = NodeVars::new();
        for (b, a) in binders.iter().zip(args) {
            if !is_bare_node_var(a.term(), node_vars) {
                self.visit(a.term(), node_vars);
            }
            let mut seen = BTreeSet::new();
            let preserved = preserved_node_fields(
                self.spec,
                self.node_ctor,
                self.node_fields,
                a.term(),
                node_vars,
                &mut seen,
            );
            if !preserved.is_empty() {
                let _ins = inner_node_vars.insert(b.name().to_owned(), preserved);
            }
        }
        for extra in args.iter().skip(binders.len()) {
            self.visit(extra.term(), node_vars);
        }
        if self.visited_helpers.insert(short.to_owned()) {
            self.visit(inner, &inner_node_vars);
            let _rm = self.visited_helpers.remove(short);
        }
    }
}

fn is_bare_node_var(term: &AstTerm, node_vars: &NodeVars) -> bool {
    matches!(term, AstTerm::Ident(n) if node_vars.contains_key(n))
}

fn preserved_node_fields(
    spec: &PrintedSpec,
    node_ctor: &str,
    node_fields: &[&str],
    term: &AstTerm,
    node_vars: &NodeVars,
    visited: &mut BTreeSet<String>,
) -> BTreeSet<String> {
    match term {
        AstTerm::Ident(name) => node_vars.get(name).cloned().unwrap_or_default(),
        AstTerm::App { head, args, .. } => {
            preserved_app_fields(spec, node_ctor, node_fields, head, args, node_vars, visited)
        }
        AstTerm::Int(_)
        | AstTerm::BigInt(_)
        | AstTerm::Bool(_)
        | AstTerm::Fun { .. }
        | AstTerm::Forall { .. }
        | AstTerm::Let { .. }
        | AstTerm::Match { .. }
        | AstTerm::Fix { .. }
        | AstTerm::Sort(_) => BTreeSet::new(),
    }
}

fn preserved_app_fields(
    spec: &PrintedSpec,
    node_ctor: &str,
    node_fields: &[&str],
    head: &AstTerm,
    args: &[Arg],
    node_vars: &NodeVars,
    visited: &mut BTreeSet<String>,
) -> BTreeSet<String> {
    let AstTerm::Ident(qname) = head else {
        return BTreeSet::new();
    };
    let Some(short) = qname.strip_prefix(PROOF_PREFIX) else {
        return BTreeSet::new();
    };
    if short == node_ctor && args.len() == node_fields.len() {
        return args
            .iter()
            .zip(node_fields)
            .filter(|(a, &f)| {
                is_unchanged_node_proj(a.term(), f, node_vars)
                    || as_upd_of_node_proj(a.term(), f, node_vars).is_some()
            })
            .map(|(_, &f)| f.to_owned())
            .collect();
    }
    let Some(PrintedDef::Definition { body, .. }) = spec.get(short) else {
        return BTreeSet::new();
    };
    if !visited.insert(short.to_owned()) {
        return BTreeSet::new();
    }
    let mut binders = Vec::new();
    let mut inner = body;
    while let AstTerm::Fun {
        binders: group,
        body: next,
    } = inner
    {
        binders.extend(group.iter().cloned());
        inner = next;
    }
    let mut inner_vars = NodeVars::new();
    for (b, a) in binders.iter().zip(args) {
        let p = preserved_node_fields(spec, node_ctor, node_fields, a.term(), node_vars, visited);
        if !p.is_empty() {
            let _ins = inner_vars.insert(b.name().to_owned(), p);
        }
    }
    let res = preserved_node_fields(spec, node_ctor, node_fields, inner, &inner_vars, visited);
    let _rm = visited.remove(short);
    res
}

fn is_unchanged_node_proj(term: &AstTerm, field: &str, node_vars: &NodeVars) -> bool {
    let AstTerm::App { head, args, .. } = term else {
        return false;
    };
    let AstTerm::Ident(qname) = head.as_ref() else {
        return false;
    };
    qname.strip_prefix(PROOF_PREFIX) == Some(field)
        && args.last().is_some_and(|a| {
            matches!(a.term(), AstTerm::Ident(n) if node_vars.get(n).is_some_and(|fs| fs.contains(field)))
        })
}

fn as_upd_of_node_proj<'a>(
    term: &'a AstTerm,
    field: &str,
    node_vars: &NodeVars,
) -> Option<(&'a AstTerm, &'a AstTerm)> {
    let AstTerm::App { head, args, .. } = term else {
        return None;
    };
    if !matches!(head.as_ref(), AstTerm::Ident(n) if n == "UltraState.Update.upd") {
        return None;
    }
    if args.len() < 3 {
        return None;
    }
    let n = args.len();
    is_unchanged_node_proj(args[n - 3].term(), field, node_vars)
        .then(|| (args[n - 2].term(), args[n - 1].term()))
}
