// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Type/kind inference over Gallina AST terms and shared naming/literal helpers for lowering.

use super::expr::LowerCtx;
use crate::{to_snake_case, Arg, AstTerm, CoreDomains, CoreShape, FieldDomain, PrintedDef};

pub(super) const PROOF_PREFIX: &str = "Proof.Spec.";

#[derive(Clone, Debug)]
pub(super) enum ValKind {
    Int,
    Bool,
    Node,
    NodeOut,
    Domain(FieldDomain),
    Unknown,
}

impl ValKind {
    pub(super) fn from_ast_ty(ty: &AstTerm, domains: &CoreDomains) -> Self {
        match ty {
            AstTerm::Ident(name) if name == "Corelib.Numbers.BinNums.Z" => Self::Int,
            AstTerm::Ident(name) if name == "Corelib.Init.Datatypes.bool" => Self::Bool,
            AstTerm::Ident(name) => {
                let Some(short) = name.strip_prefix(PROOF_PREFIX) else {
                    return Self::Unknown;
                };
                if short == "Node" {
                    Self::Node
                } else if short == "NodeOut" {
                    Self::NodeOut
                } else if domains.all_enums().contains_key(short) {
                    Self::Domain(FieldDomain::Enum(short.to_owned()))
                } else if domains.all_records().contains_key(short) {
                    Self::Domain(FieldDomain::Record(short.to_owned()))
                } else if domains.all_inductives().contains_key(short) {
                    Self::Domain(FieldDomain::Inductive(short.to_owned()))
                } else {
                    Self::Unknown
                }
            }
            AstTerm::Int(_)
            | AstTerm::BigInt(_)
            | AstTerm::Bool(_)
            | AstTerm::App { .. }
            | AstTerm::Fun { .. }
            | AstTerm::Forall { .. }
            | AstTerm::Let { .. }
            | AstTerm::Match { .. }
            | AstTerm::Fix { .. }
            | AstTerm::Sort(_) => Self::Unknown,
        }
    }
}

impl LowerCtx<'_> {
    pub(super) fn infer_kind(&self, term: &AstTerm) -> ValKind {
        match term {
            AstTerm::Int(_) => ValKind::Int,
            AstTerm::Bool(_) => ValKind::Bool,
            AstTerm::Ident(name) => self.infer_ident_kind(name),
            AstTerm::Let {
                name, value, body, ..
            } => {
                let vk = self.infer_kind(value);
                self.with_local(name, safe_local_name(name), vk)
                    .infer_kind(body)
            }
            AstTerm::App { head, args, .. } => self.infer_app_kind(head, args),
            AstTerm::Match { branches, .. } => branches
                .first()
                .map_or(ValKind::Unknown, |b| self.infer_kind(b.body())),
            AstTerm::Fun { .. } => self.expected.clone().unwrap_or(ValKind::Unknown),
            AstTerm::BigInt(_)
            | AstTerm::Forall { .. }
            | AstTerm::Fix { .. }
            | AstTerm::Sort(_) => ValKind::Unknown,
        }
    }

    fn infer_ident_kind(&self, name: &str) -> ValKind {
        if let Some((_, k)) = self.locals.get(name) {
            return k.clone();
        }
        if name == "Corelib.Init.Datatypes.true" || name == "Corelib.Init.Datatypes.false" {
            return ValKind::Bool;
        }
        let Some(short) = name.strip_prefix(PROOF_PREFIX) else {
            return ValKind::Unknown;
        };
        if self.domains.const_ints().contains_key(short) {
            return ValKind::Int;
        }
        if self.domains.const_bools().contains_key(short) {
            return ValKind::Bool;
        }
        if let Some((ind, _)) = find_enum_ctor(self.domains, short) {
            return ValKind::Domain(FieldDomain::Enum(ind.to_owned()));
        }
        if let Some((ind, _)) = find_payload_ctor(self.shape, self.domains, short) {
            return ValKind::Domain(FieldDomain::Inductive(ind.to_owned()));
        }
        if let Some(PrintedDef::Definition { ty, .. }) = self.spec.get(short) {
            return ValKind::from_ast_ty(ty, self.domains);
        }
        ValKind::Unknown
    }

    fn infer_app_kind(&self, head: &AstTerm, args: &[Arg]) -> ValKind {
        let AstTerm::Ident(qname) = head else {
            return ValKind::Unknown;
        };
        if is_bool_builtin(qname) {
            return ValKind::Bool;
        }
        if is_int_builtin(qname) {
            return ValKind::Int;
        }
        if qname == "UltraState.Update.upd" && args.len() >= 3 {
            return self.infer_kind(args[args.len() - 3].term());
        }
        let Some(short) = qname.strip_prefix(PROOF_PREFIX) else {
            return ValKind::Unknown;
        };
        if short == self.shape.node().constructor() {
            return ValKind::Node;
        }
        if short == self.shape.node_out_ctor() {
            return ValKind::NodeOut;
        }
        if let Some(rec) = self.spec.iter().find_map(|(_, d)| match d {
            PrintedDef::Record(r) if r.constructor() == short => Some(r.name()),
            PrintedDef::Record(_) | PrintedDef::Inductive(_) | PrintedDef::Definition { .. } => {
                None
            }
        }) {
            return ValKind::Domain(FieldDomain::Record(rec.to_owned()));
        }
        if let Some((ind, _)) = find_payload_ctor(self.shape, self.domains, short) {
            return ValKind::Domain(FieldDomain::Inductive(ind.to_owned()));
        }
        let proj = self.infer_proj_kind(short, args);
        if !matches!(proj, ValKind::Unknown) {
            return proj;
        }
        if let Some(PrintedDef::Definition { ty, .. }) = self.spec.get(short) {
            let mut cur = ty;
            while let AstTerm::Forall { body, .. } = cur {
                cur = body;
            }
            return ValKind::from_ast_ty(cur, self.domains);
        }
        ValKind::Unknown
    }

    fn infer_proj_kind(&self, short: &str, args: &[Arg]) -> ValKind {
        for pos in [0usize, 1usize] {
            let Some(obj) = args.get(pos) else {
                continue;
            };
            let rec_name = match self.infer_kind(obj.term()) {
                ValKind::Node => "Node".to_owned(),
                ValKind::Domain(FieldDomain::Record(n)) => n,
                ValKind::Int
                | ValKind::Bool
                | ValKind::NodeOut
                | ValKind::Unknown
                | ValKind::Domain(_) => continue,
            };
            let Some((_, fdom)) = self
                .domains
                .record_fields(&rec_name)
                .and_then(|fs| fs.iter().find(|(k, _)| k == short))
            else {
                continue;
            };
            let rest_len = args.len() - pos - 1;
            if rest_len == 0 {
                return domain_to_val_kind(fdom);
            }
            if rest_len == 1 {
                return match fdom {
                    FieldDomain::Fun { value, .. } => domain_to_val_kind(value),
                    FieldDomain::Set { .. } => ValKind::Bool,
                    FieldDomain::Set2D {
                        inner_lo, inner_hi, ..
                    } => ValKind::Domain(FieldDomain::Set {
                        lo: *inner_lo,
                        hi: *inner_hi,
                    }),
                    FieldDomain::IntRange { .. }
                    | FieldDomain::Bool
                    | FieldDomain::Enum(_)
                    | FieldDomain::Record(_)
                    | FieldDomain::Inductive(_)
                    | FieldDomain::Seq { .. }
                    | FieldDomain::Table { .. }
                    | FieldDomain::OptRecord { .. } => ValKind::Unknown,
                };
            }
            if rest_len == 2 && matches!(fdom, FieldDomain::Set2D { .. }) {
                return ValKind::Bool;
            }
        }
        ValKind::Unknown
    }
}

fn domain_to_val_kind(dom: &FieldDomain) -> ValKind {
    match dom {
        FieldDomain::IntRange { .. } => ValKind::Int,
        FieldDomain::Bool => ValKind::Bool,
        other @ (FieldDomain::Enum(_)
        | FieldDomain::Record(_)
        | FieldDomain::Inductive(_)
        | FieldDomain::Fun { .. }
        | FieldDomain::Set { .. }
        | FieldDomain::Set2D { .. }
        | FieldDomain::Seq { .. }
        | FieldDomain::Table { .. }
        | FieldDomain::OptRecord { .. }) => ValKind::Domain(other.clone()),
    }
}

fn is_bool_builtin(qname: &str) -> bool {
    matches!(
        qname,
        "Corelib.Init.Datatypes.andb"
            | "Corelib.Init.Datatypes.orb"
            | "Corelib.Init.Datatypes.negb"
            | "Stdlib.Bool.Bool.eqb"
            | "Stdlib.ZArith.BinInt.Z.eqb"
            | "Stdlib.ZArith.BinInt.Z.leb"
            | "Stdlib.ZArith.BinInt.Z.ltb"
            | "Stdlib.Lists.List.forallb"
            | "Stdlib.Lists.List.existsb"
            | "UltraState.Majority.majb"
            | "UltraState.Majority.subsetb"
            | "UltraState.Sequences.nilb"
    )
}

fn is_int_builtin(qname: &str) -> bool {
    matches!(
        qname,
        "Stdlib.ZArith.BinInt.Z.add"
            | "Stdlib.ZArith.BinInt.Z.sub"
            | "Stdlib.ZArith.BinInt.Z.div"
            | "Stdlib.ZArith.BinInt.Z.modulo"
            | "UltraState.Ranges.choose"
            | "UltraState.Majority.card"
            | "UltraState.Sequences.len"
    )
}

pub(super) fn format_i64(n: i64) -> String {
    if n == i64::MIN {
        "i64::MIN".to_owned()
    } else {
        format!("{n}_i64")
    }
}

pub(super) fn safe_local_name(name: &str) -> String {
    let base = to_snake_case(name);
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

pub(super) fn helper_fn_name(rocq_name: &str) -> String {
    format!("fn_{}", to_snake_case(rocq_name))
}

pub(super) fn maybe_narrow(expr: &str, dom: &FieldDomain) -> String {
    if matches!(dom, FieldDomain::IntRange { .. }) {
        format!("narrow({expr})")
    } else {
        expr.to_owned()
    }
}

pub(super) fn is_const_true(term: &AstTerm) -> bool {
    matches!(term, AstTerm::Bool(true))
        || matches!(term, AstTerm::Ident(n) if n == "Corelib.Init.Datatypes.true")
}

pub(super) fn is_const_false(term: &AstTerm) -> bool {
    matches!(term, AstTerm::Bool(false))
        || matches!(term, AstTerm::Ident(n) if n == "Corelib.Init.Datatypes.false")
}

pub(super) fn find_enum_ctor<'a>(
    domains: &'a CoreDomains,
    ctor: &str,
) -> Option<(&'a str, &'a str)> {
    for (ind, vars) in domains.all_enums() {
        if let Some(v) = vars.iter().find(|v| v.as_str() == ctor) {
            return Some((ind.as_str(), v.as_str()));
        }
    }
    None
}

pub(super) fn find_payload_ctor<'a>(
    shape: &'a CoreShape,
    domains: &'a CoreDomains,
    ctor: &str,
) -> Option<(&'a str, &'a str)> {
    for (ind, vars) in domains.all_inductives() {
        if let Some((v, _)) = vars.iter().find(|(v, _)| v == ctor) {
            return Some((ind.as_str(), v.as_str()));
        }
    }
    if let Some(v) = shape.event().variants().iter().find(|v| v.name() == ctor) {
        return Some(("Event", v.name()));
    }
    None
}
