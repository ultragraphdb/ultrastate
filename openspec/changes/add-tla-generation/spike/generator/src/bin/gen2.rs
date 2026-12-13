// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Spike, version 2: the Synod priest generated as a `no_std` core under the Ultra lint set.
//!
//! Differences from version 1 (`src/main.rs`):
//!   - fields store `Int`, the smallest signed type holding every value of the model's integer
//!     domains; expressions compute in `i32`, so no intermediate of a bounded domain overflows;
//!     a store narrows back to `Int` through `narrow`, total, whose fallback T3 makes unreachable;
//!   - subsets are `Set`, the smallest unsigned type holding the largest domain as bits;
//!   - no implicit panic: reads of a function go through `at` (clamped), writes through
//!     `get_mut` (TLA+'s EXCEPT outside the domain changes nothing), CHOOSE through `witness`;
//!   - each arm of a top-level CASE is a function of its own, so `step` stays short;
//!   - no unused binding, no redundant parenthesis or brace: the output passes `-D warnings`;
//!   - every public item carries its documentation, with the line of the spec it comes from;
//!   - `message_index`: the position of a message among all messages, by arithmetic;
//!   - the output is formatted by rustfmt.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use tla_tools_checker::load::{self, Library};
use tla_tools_eval::{Evaluator, Value, bind_model};
use tla_tools_resolve::{
    Builtin, DefBody, DefId, ExceptKey, Expr, ExprKind, Local, Pattern, RootName, Scope, Spec,
};

#[derive(Clone, Debug, PartialEq)]
enum Ty {
    /// An integer, computed as `i32` and stored as `Int`.
    Int,
    Bool,
    Enum(String),
    /// A subset of the domain const named, as a bitset.
    Bits(String),
    /// A function over the domain const, as an array.
    Array(String, usize, Box<Ty>),
    Struct(String),
    Union(String),
    /// A sequence of at most one element.
    Opt(Box<Ty>),
    Unknown,
}

fn merge(a: &Ty, b: &Ty) -> Ty {
    match (a, b) {
        (Ty::Unknown, t) | (t, Ty::Unknown) => t.clone(),
        (Ty::Opt(x), Ty::Opt(y)) => Ty::Opt(Box::new(merge(x, y))),
        (Ty::Bits(x), Ty::Bits(y)) if x.is_empty() => Ty::Bits(y.clone()),
        (Ty::Bits(x), Ty::Bits(y)) if y.is_empty() => Ty::Bits(x.clone()),
        (x, y) if x == y => x.clone(),
        (x, y) => panic!("types {x:?} and {y:?} do not merge"),
    }
}

/// A field with its type and the line of the spec that declares it.
type Field = (String, Ty, usize);

/// A generated type: its definition, and its other `impl` blocks by file suffix (`from`, `index`).
struct TypeItem {
    name: String,
    def: String,
    impls: Vec<(String, String)>,
}

/// Where a generated function belongs: `step`, an arm of it, or another operator.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Group {
    Step,
    Arm,
    Op,
}

/// A generated function: its name, its code, its group, and whether the crate exports it.
struct FnItem {
    name: String,
    code: String,
    group: Group,
    public: bool,
}

/// `U::T` for a variant without fields, `U::T { inner }` otherwise.
fn variant(union: &str, tag: &str, inner: &str) -> String {
    if inner.trim().is_empty() { format!("{union}::{tag}") } else { format!("{union}::{tag} {{ {inner} }}") }
}

/// Whether `code` is an identifier or an integer literal: an argument that needs no `let`.
fn is_simple(code: &str) -> bool {
    let c = bare(code);
    let ident = !c.is_empty() && !c.starts_with(|ch: char| ch.is_ascii_digit()) && c.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_');
    let number = !c.is_empty() && c.trim_start_matches('-').chars().all(|ch| ch.is_ascii_digit());
    ident || number
}

/// Drops the widening an integer field gets for an expression where both sides stay `Int`:
/// `narrow(i32::from(x))` is `x`, and a comparison of two widened fields compares them as stored.
fn tidy(code: &str) -> String {
    let narrow = regex::Regex::new(r"narrow\(i32::from\(([A-Za-z_][\w.]*)\)\)").expect("a regex");
    let code = narrow.replace_all(code, "$1").into_owned();
    let index = regex::Regex::new(r"usize::try_from\(i32::from\(([A-Za-z_][\w.]*)\)\)").expect("a regex");
    let code = index.replace_all(&code, "usize::try_from($1)").into_owned();
    let cmp = regex::Regex::new(r"i32::from\(([A-Za-z_][\w.]*)\) (==|!=|<=|>=|<|>) i32::from\(([A-Za-z_][\w.]*)\)").expect("a regex");
    let arith = |c: char| matches!(c, '+' | '-' | '*' | '/' | '%');
    let mut out = String::new();
    let mut last = 0;
    for m in cmp.captures_iter(&code) {
        let whole = m.get(0).expect("a match");
        // An arithmetic operand next to the comparison keeps its `i32`: `a < b + 1` must not wrap.
        let before = code[..whole.start()].trim_end().chars().last().is_some_and(arith);
        let after = code[whole.end()..].trim_start().chars().next().is_some_and(arith);
        if before || after {
            continue;
        }
        out.push_str(&code[last..whole.start()]);
        out.push_str(&format!("{} {} {}", &m[1], &m[2], &m[3]));
        last = whole.end();
    }
    out.push_str(&code[last..]);
    out
}

/// Binds once each call that `code` makes more than once on the function's own parameters:
/// operators are pure and total, so evaluating one call early cannot change the result.
fn hoist(code: &str, params: &[String], fns: &[String]) -> String {
    let mut lets = String::new();
    let mut code = code.to_owned();
    for f in fns {
        let args = params.join(", ");
        for call in [format!("{f}({args})"), format!("{f}({})", params.first().cloned().unwrap_or_default())] {
            let count = code.match_indices(&call).filter(|(i, _)| *i == 0 || !code.as_bytes()[i - 1].is_ascii_alphanumeric() && code.as_bytes()[i - 1] != b'_').count();
            if count >= 2 && !uses(&code, &format!("{f}_value")) {
                let local = format!("{f}_value");
                code = code.replace(&call, &local);
                lets.push_str(&format!("let {local} = {call}; "));
                break;
            }
        }
    }
    format!("{lets}{}", if lets.is_empty() { code } else { bare(&code) })
}

enum TyDef {
    Struct(Vec<Field>),
    Enum(Vec<String>),
    Union(Vec<(String, Vec<Field>)>),
}

fn snake(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_uppercase() {
            if i > 0 {
                out.push('_');
            }
            out.extend(c.to_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

fn upper(name: &str) -> String {
    snake(name).to_uppercase()
}

fn pascal(name: &str) -> String {
    let mut chars = name.chars();
    chars.next().map(|c| c.to_uppercase().chain(chars).collect()).unwrap_or_default()
}

/// Whether `code` uses the variable `name`: as a whole identifier, not as a field after `.`.
fn uses(code: &str, name: &str) -> bool {
    let bytes = code.as_bytes();
    let ident = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    let mut from = 0;
    while let Some(at) = code[from..].find(name) {
        let start = from + at;
        let end = start + name.len();
        let before = start == 0 || (!ident(bytes[start - 1]) && bytes[start - 1] != b'.');
        let after = end == bytes.len() || !ident(bytes[end]);
        if before && after {
            return true;
        }
        from = end;
    }
    false
}

/// `code` without parentheses that enclose all of it.
fn bare(code: &str) -> String {
    let s = code.trim();
    if s.starts_with('(') && s.ends_with(')') {
        let mut depth = 0i32;
        for (i, c) in s.char_indices() {
            match c {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 && i != s.len() - 1 {
                        return s.to_owned();
                    }
                }
                _ => {}
            }
        }
        return bare(&s[1..s.len() - 1]);
    }
    s.to_owned()
}

/// Whether `code` needs no parentheses as an operand: no space outside brackets, no prefix.
fn atomic(code: &str) -> bool {
    let s = bare(code);
    if s.starts_with('-') || s.starts_with('!') || s.starts_with('&') {
        return false;
    }
    let mut depth = 0i32;
    for c in s.chars() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ' ' if depth == 0 => return false,
            _ => {}
        }
    }
    true
}

/// `code` as an operand: in parentheses unless it is atomic.
fn paren(code: &str) -> String {
    let s = bare(code);
    if atomic(&s) { s } else { format!("({s})") }
}

struct Frame {
    parent: Option<usize>,
    slots: HashMap<usize, (String, Ty)>,
}

struct Env {
    frames: Vec<Frame>,
    cur: usize,
    module: usize,
    /// A local matched as one variant of its union: name -> (union, tag).
    variant: HashMap<String, (String, String)>,
}

impl Env {
    fn new(module: usize) -> Self {
        Self { frames: vec![Frame { parent: None, slots: HashMap::new() }], cur: 0, module, variant: HashMap::new() }
    }
    fn ancestor(&self, hops: usize) -> usize {
        let mut at = self.cur;
        for _ in 0..hops {
            at = self.frames[at].parent.expect("a frame that far up");
        }
        at
    }
    fn local(&self, local: &Local) -> (String, Ty) {
        let frame = self.ancestor(local.hops);
        self.frames[frame].slots.get(&local.slot).cloned().unwrap_or_else(|| panic!("unbound {local:?}"))
    }
    fn bind(&mut self, slot: usize, name: String, ty: Ty) {
        self.frames[self.cur].slots.insert(slot, (name, ty));
    }
    fn push(&mut self, parent: Option<usize>) -> usize {
        let saved = self.cur;
        self.frames.push(Frame { parent, slots: HashMap::new() });
        self.cur = self.frames.len() - 1;
        saved
    }
}

/// The function whose body is a CASE: its arms become functions of their own.
struct TopCase {
    name: String,
    def_name: String,
    params: Vec<(String, Ty)>,
}

struct Gen<'a> {
    spec: &'a Spec,
    ev: Evaluator,
    defs: Vec<(String, TyDef, usize)>,
    classified: HashMap<String, Ty>,
    domains: BTreeMap<String, Vec<i64>>,
    consts: Vec<(String, String, String)>,
    fns: Vec<FnItem>,
    /// Zero-argument operators with a constant integer value: (name, value, spec line).
    sentinels: Vec<(String, i64, usize)>,
    /// The local names the function being printed has taken.
    used: std::collections::HashSet<String>,
    instances: HashMap<DefId, (String, Ty)>,
    /// The least and greatest value of every integer domain evaluated.
    int_lo: i64,
    int_hi: i64,
    /// The values of each integer field of a tagged record: (tag, field) -> values.
    field_doms: HashMap<(String, String), Vec<i64>>,
    top: Option<TopCase>,
}

impl<'a> Gen<'a> {
    fn def_id(&self, name: &str) -> DefId {
        match self.spec.lookup(name) {
            Some(RootName::Def(def)) => def,
            _ => panic!("no definition {name}"),
        }
    }

    /// `stem`, or `stem_2`, `stem_3`, ... if the function already uses it: no local shadows another.
    fn fresh(&mut self, stem: &str) -> String {
        let mut name = stem.to_owned();
        let mut k = 1;
        while self.used.contains(&name) {
            k += 1;
            name = format!("{stem}_{k}");
        }
        let _ = self.used.insert(name.clone());
        name
    }

    /// Frees `name` once its scope has ended: a sibling scope may take it again.
    fn release(&mut self, name: &str) {
        let _ = self.used.remove(name);
    }

    /// The line of the spec at byte `offset` of module `module`.
    fn line(&self, module: usize, offset: u32) -> usize {
        self.spec.modules[module].source[..offset as usize].matches('\n').count() + 1
    }

    fn def_line(&self, def: DefId) -> usize {
        let info = self.spec.def(def);
        self.line(info.module.index(), info.span.start)
    }

    fn note(&mut self, values: &[i64]) {
        for v in values {
            self.int_lo = self.int_lo.min(*v);
            self.int_hi = self.int_hi.max(*v);
        }
    }

    /// The integers of the set `expr`, written in definition `def`.
    fn int_values(&mut self, def: DefId, expr: &Expr) -> Vec<i64> {
        let values: Vec<i64> = match &expr.kind {
            ExprKind::Call { def: d, args, .. } if args.is_empty() => {
                let value = self.ev.eval_def(*d, None).expect("a set evaluates");
                value.elements().expect("finite").iter().map(|v| i64::from(v.as_int().expect("an integer"))).collect()
            }
            _ => {
                let expr = self.ev.spec_expr(def, expr).expect("spec_expr");
                let frames = self.ev.module_frames(def);
                let value = self.ev.eval_in(&frames, &expr, None, None).expect("a set evaluates");
                value.elements().expect("finite").iter().map(|v| i64::from(v.as_int().expect("an integer"))).collect()
            }
        };
        self.note(&values);
        values
    }

    /// The domain const for the integer set `expr`, named after a definition if it is one.
    fn domain(&mut self, def: DefId, expr: &Expr) -> String {
        let name = match &expr.kind {
            ExprKind::Call { def: d, args, .. } if args.is_empty() => upper(self.spec.def(*d).name.as_str()),
            _ => self.fresh("DOM").to_uppercase(),
        };
        if !self.domains.contains_key(&name) {
            let values = self.int_values(def, expr);
            self.domains.insert(name.clone(), values);
        }
        name
    }

    fn is_user(&self, def: DefId) -> bool {
        !self.spec.modules[self.spec.def(def).module.index()].is_standard
    }

    /// The type of the elements of the set `expr`, written in definition `ctx`.
    fn elem_ty(&mut self, ctx: DefId, expr: &Expr) -> Ty {
        match &expr.kind {
            ExprKind::Call { def, args, .. } if args.is_empty() && self.is_user(*def) => {
                let name = self.spec.def(*def).name.as_str().to_owned();
                if let Some(ty) = self.classified.get(&name) {
                    return ty.clone();
                }
                let spec: &'a Spec = self.spec;
                let DefBody::Expr(body) = &spec.def(*def).body else { panic!("{name}") };
                let ty = self.classify(*def, &name, body);
                self.classified.insert(name, ty.clone());
                ty
            }
            ExprKind::Call { def, .. } if self.spec.def(*def).name.as_str() == ".." => {
                let _ = self.int_values(ctx, expr);
                Ty::Int
            }
            ExprKind::Builtin { op: Builtin::Powerset, args } => {
                assert_eq!(self.elem_ty(ctx, &args[0]), Ty::Int, "SUBSET of integers only");
                let dom = self.domain(ctx, &args[0]);
                assert!(self.domains[&dom].iter().all(|v| (0..64).contains(v)), "a bitset holds 0..64");
                Ty::Bits(dom)
            }
            ExprKind::FuncSet { domain, range } => {
                let dom = self.domain(ctx, domain);
                let values = &self.domains[&dom];
                assert!(values.iter().enumerate().all(|(i, v)| *v == i as i64), "a 0-based domain");
                let len = values.len();
                Ty::Array(dom, len, Box::new(self.elem_ty(ctx, range)))
            }
            ExprKind::SetEnum(items) if items.iter().all(|i| matches!(i.kind, ExprKind::Bool(_))) => Ty::Bool,
            _ => {
                let _ = self.int_values(ctx, expr);
                Ty::Int
            }
        }
    }

    fn union_parts<'e>(expr: &'e Expr, out: &mut Vec<&'e Expr>) {
        match &expr.kind {
            ExprKind::Builtin { op: Builtin::Cup, args } => args.iter().for_each(|a| Self::union_parts(a, out)),
            _ => out.push(expr),
        }
    }

    fn record_fields(&mut self, ctx: DefId, fields: &[(tla_tools_value::Symbol, Expr)]) -> Vec<Field> {
        let module = self.spec.def(ctx).module.index();
        fields
            .iter()
            .map(|(n, set)| {
                let line = self.line(module, set.span.start);
                (n.as_str().to_owned(), self.elem_ty(ctx, set), line)
            })
            .collect()
    }

    fn classify(&mut self, def: DefId, name: &str, body: &Expr) -> Ty {
        let line = self.def_line(def);
        match &body.kind {
            ExprKind::RecordSet(fields) => {
                let fields = self.record_fields(def, fields);
                self.defs.push((name.to_owned(), TyDef::Struct(fields), line));
                Ty::Struct(name.to_owned())
            }
            ExprKind::SetEnum(items) if items.iter().all(|i| matches!(i.kind, ExprKind::Str(_))) => {
                let names = items
                    .iter()
                    .map(|i| match &i.kind {
                        ExprKind::Str(s) => s.as_str().to_owned(),
                        _ => unreachable!(),
                    })
                    .collect();
                self.defs.push((name.to_owned(), TyDef::Enum(names), line));
                Ty::Enum(name.to_owned())
            }
            ExprKind::Builtin { op: Builtin::Cup, .. } => {
                let mut parts = Vec::new();
                Self::union_parts(body, &mut parts);
                let tagged = |e: &Expr| matches!(&e.kind, ExprKind::RecordSet(f) if f.iter().any(|(n, _)| n.as_str() == "tag"));
                let is_union_call = |g: &mut Self, e: &Expr| {
                    matches!(&e.kind, ExprKind::Call { args, .. } if args.is_empty())
                        && matches!(g.elem_ty(def, e), Ty::Union(_))
                };
                if parts.iter().all(|p| tagged(p) || is_union_call(self, p)) {
                    let mut variants = Vec::new();
                    for part in parts {
                        match &part.kind {
                            ExprKind::RecordSet(fields) => {
                                let (tags, raw): (Vec<_>, Vec<_>) =
                                    fields.iter().cloned().partition(|(n, _)| n.as_str() == "tag");
                                let rest = self.record_fields(def, &raw);
                                let ExprKind::SetEnum(tags) = &tags[0].1.kind else { panic!("tag set") };
                                for tag in tags {
                                    let ExprKind::Str(tag) = &tag.kind else { panic!("tag") };
                                    for ((n, set), (_, ty, _)) in raw.iter().zip(&rest) {
                                        if *ty == Ty::Int {
                                            let values = self.int_values(def, set);
                                            self.field_doms.insert((tag.as_str().to_owned(), n.as_str().to_owned()), values);
                                        }
                                    }
                                    variants.push((tag.as_str().to_owned(), rest.clone()));
                                }
                            }
                            _ => {
                                let Ty::Union(other) = self.elem_ty(def, part) else { unreachable!() };
                                let Some((_, TyDef::Union(vs), _)) = self.defs.iter().find(|(n, _, _)| *n == other)
                                else {
                                    unreachable!()
                                };
                                variants.extend(vs.iter().cloned());
                            }
                        }
                    }
                    self.defs.push((name.to_owned(), TyDef::Union(variants), line));
                    return Ty::Union(name.to_owned());
                }
                if let Some(ExprKind::RecordSet(fields)) =
                    parts.iter().map(|p| &p.kind).find(|k| matches!(k, ExprKind::RecordSet(_)))
                {
                    // {r} \cup [f : S, ...]: one struct, with the fields of the record set.
                    let fields = self.record_fields(def, fields);
                    self.defs.push((name.to_owned(), TyDef::Struct(fields), line));
                    return Ty::Struct(name.to_owned());
                }
                let _ = self.int_values(def, body);
                Ty::Int
            }
            _ => self.elem_ty(def, body),
        }
    }

    fn struct_fields(&self, name: &str) -> Vec<Field> {
        match self.defs.iter().find(|(n, _, _)| n == name) {
            Some((_, TyDef::Struct(fields), _)) => fields.clone(),
            _ => panic!("no struct {name}"),
        }
    }

    fn union_variants(&self, name: &str) -> Vec<(String, Vec<Field>)> {
        match self.defs.iter().find(|(n, _, _)| n == name) {
            Some((_, TyDef::Union(vs), _)) => vs.clone(),
            _ => panic!("no union {name}"),
        }
    }

    fn field_ty_of(fields: &[Field], name: &str) -> Ty {
        fields.iter().find(|(f, _, _)| f == name).unwrap_or_else(|| panic!("field {name}")).1.clone()
    }

    /// The struct with exactly these field names, defined if none is.
    fn struct_for(&mut self, names: &[String], line: usize) -> String {
        let mut sorted = names.to_vec();
        sorted.sort();
        for (n, d, _) in &self.defs {
            if let TyDef::Struct(fields) = d {
                let mut own: Vec<String> = fields.iter().map(|(f, _, _)| f.clone()).collect();
                own.sort();
                if own == sorted {
                    return n.clone();
                }
            }
        }
        let name: String = names.iter().map(|n| pascal(n)).collect();
        let fields = names.iter().map(|n| (n.clone(), Ty::Unknown, line)).collect();
        self.defs.push((name.clone(), TyDef::Struct(fields), line));
        name
    }

    fn refine_field(&mut self, strukt: &str, field: &str, ty: &Ty) {
        for (n, d, _) in &mut self.defs {
            if n == strukt {
                if let TyDef::Struct(fields) = d {
                    for (f, t, _) in fields.iter_mut() {
                        if f == field {
                            *t = merge(t, ty);
                        }
                    }
                }
            }
        }
    }

    fn bound_name(&mut self, env: &Env, set: &Expr) -> String {
        let source = &self.spec.modules[env.module].source;
        let before = source[..set.span.start as usize].trim_end();
        let before = before.strip_suffix("\\in").expect("x \\in S").trim_end();
        let name: String = before.chars().rev().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
        let stem = snake(&name.chars().rev().collect::<String>());
        self.fresh(&stem)
    }

    /// An iterator over the integer set `set`, as Rust.
    fn iter_of(&mut self, ctx: DefId, set: &Expr, env: &mut Env) -> String {
        match &set.kind {
            ExprKind::Call { def, args, .. } if args.is_empty() && self.is_user(*def) => {
                let dom = self.domain(ctx, set);
                format!("{dom}.iter().copied()")
            }
            ExprKind::Call { def, args, .. } if self.spec.def(*def).name.as_str() == ".." => {
                let (a, _) = self.ex(ctx, &args[0], env, None);
                let (b, _) = self.ex(ctx, &args[1], env, None);
                format!("({}..={})", paren(&a), paren(&b))
            }
            _ => {
                let (s, ty) = self.ex(ctx, set, env, None);
                assert!(matches!(ty, Ty::Bits(_)), "iteration over {ty:?}");
                format!("bits({})", bare(&s))
            }
        }
    }

    fn std_op(&mut self, ctx: DefId, name: &str, args: &[Expr], env: &mut Env) -> (String, Ty) {
        let mut a = |g: &mut Self, i: usize| g.ex(ctx, &args[i], env, None).0;
        let mut bin = |g: &mut Self, op: &str, ty: Ty| {
            let (x, y) = (a(g, 0), a(g, 1));
            (format!("{} {op} {}", paren(&x), paren(&y)), ty)
        };
        match name {
            "+" => bin(self, "+", Ty::Int),
            "-" => bin(self, "-", Ty::Int),
            "*" => bin(self, "*", Ty::Int),
            "<" => bin(self, "<", Ty::Bool),
            ">" => bin(self, ">", Ty::Bool),
            "\\leq" => bin(self, "<=", Ty::Bool),
            "\\geq" => bin(self, ">=", Ty::Bool),
            "%" => {
                let (x, y) = (a(self, 0), a(self, 1));
                (format!("{}.rem_euclid({})", paren(&x), bare(&y)), Ty::Int)
            }
            "-." => (format!("-{}", paren(&a(self, 0))), Ty::Int),
            "Cardinality" => (format!("card({})", bare(&a(self, 0))), Ty::Int),
            other => panic!("standard operator {other} is not in TLA-core here"),
        }
    }

    /// Ensures the function for the module-level definition `def` with arguments of `tys`,
    /// and returns its Rust name and result type.
    fn instance(&mut self, def: DefId, tys: &[Ty]) -> (String, Ty) {
        if let Some(found) = self.instances.get(&def) {
            return found.clone();
        }
        let spec: &'a Spec = self.spec;
        let info = spec.def(def);
        let name = snake(info.name.as_str());
        let names: Vec<String> = spec.param_names[&def].iter().map(|n| snake(n.as_str())).collect();
        let DefBody::Expr(body) = &info.body else { panic!("{name}") };
        let mut env = Env::new(info.module.index());
        for (slot, (n, t)) in names.iter().zip(tys).enumerate() {
            env.bind(slot, n.clone(), t.clone());
        }
        let saved_used = std::mem::replace(&mut self.used, names.iter().cloned().collect());
        let saved_top = self.top.take();
        if matches!(body.kind, ExprKind::Case { .. }) {
            self.top = Some(TopCase {
                name: name.clone(),
                def_name: info.name.as_str().to_owned(),
                params: names.iter().cloned().zip(tys.iter().cloned()).collect(),
            });
        }
        let (code, ty) = self.ex(def, body, &mut env, None);
        self.top = saved_top;
        self.used = saved_used;
        let fn_names: Vec<String> = self.fns.iter().map(|f| f.name.clone()).collect();
        let code = bare(&tidy(&hoist(&code, &names, &fn_names)));
        let params: Vec<String> = names
            .iter()
            .zip(tys)
            .map(|(n, t)| {
                let n = if uses(&code, n) { n.clone() } else { format!("_{n}") };
                format!("{n}: {}", self.rust_ty(t))
            })
            .collect();
        let public = matches!(info.name.as_str(), "Step" | "InitNode");
        let vis = if public { "pub " } else { "" };
        let line = self.def_line(def);
        let code = format!(
            "/// From `{}` (SynodPriest.tla:{line}).\n{}{vis}fn {name}({}) -> {} {{\n    {code}\n}}\n",
            info.name.as_str(),
            if public { "#[must_use]\n" } else { "" },
            params.join(", "),
            self.rust_ty(&ty)
        );
        let group = if info.name.as_str() == "Step" { Group::Step } else { Group::Op };
        self.fns.push(FnItem { name: name.clone(), code, group, public });
        self.instances.insert(def, (name.clone(), ty.clone()));
        (name, ty)
    }

    /// `P(v)` for a CHOOSE body `P(v) && (0..=(v - 1)).all(|x| !P(x))` over a domain that is
    /// exactly `0..len`: `find` visits it in ascending order, so its first witness has no smaller
    /// one in `0..v`. Over a subset or a domain with gaps the conjunct is kept.
    fn least(&self, it: &str, v: &str, body: &str) -> String {
        let dom = it.split('.').next().unwrap_or_default();
        let ascending = self.domains.get(dom).is_some_and(|vs| vs.iter().copied().eq(0..vs.len() as i64));
        let tail = regex::Regex::new(&format!(r"^(.*) && \(0\.\.=\({v} - 1\)\)\.all\(\|(\w+)\| !(.*)\)$")).expect("a regex");
        let Some(m) = tail.captures(body) else { return body.to_owned() };
        let (head, x, rest) = (&m[1], &m[2], &m[3]);
        let renamed = regex::Regex::new(&format!(r"\b{x}\b")).expect("a regex").replace_all(rest, v).into_owned();
        if ascending && bare(&renamed) == bare(head) { bare(head) } else { body.to_owned() }
    }

    /// A zero-argument operator whose value is an integer, as a constant: `NO_BALLOT`.
    fn sentinel(&mut self, def: DefId) -> Option<(String, Ty)> {
        let info = self.spec.def(def);
        if self.spec.param_names.get(&def).is_some_and(|p| !p.is_empty()) {
            return None;
        }
        let name = upper(info.name.as_str());
        if self.sentinels.iter().any(|(n, _, _)| *n == name) {
            return Some((name, Ty::Int));
        }
        let Ok(Value::Int(value)) = self.ev.eval_def(def, None) else { return None };
        let line = self.def_line(def);
        self.sentinels.push((name.clone(), i64::from(value), line));
        Some((name, Ty::Int))
    }

    /// The Rust type of a value as expressions compute it.
    fn rust_ty(&self, ty: &Ty) -> String {
        match ty {
            Ty::Int => "i32".into(),
            Ty::Bool => "bool".into(),
            Ty::Enum(n) | Ty::Struct(n) | Ty::Union(n) => n.clone(),
            Ty::Bits(_) => "Set".into(),
            Ty::Array(_, len, t) => format!("[{}; {len}]", self.field_ty(t)),
            Ty::Opt(t) => format!("Option<{}>", self.field_ty(t)),
            Ty::Unknown => panic!("an unknown type is printed"),
        }
    }

    /// The Rust type of a value as a field stores it.
    fn field_ty(&self, ty: &Ty) -> String {
        match ty {
            Ty::Int => "Int".into(),
            other => self.rust_ty(other),
        }
    }

    /// `code`, computed as `ty`, as a field of type `ty` stores it.
    fn store(code: &str, ty: &Ty) -> String {
        if *ty == Ty::Int { format!("narrow({})", bare(code)) } else { bare(code) }
    }

    /// `code`, a field of type `ty`, as expressions compute it.
    fn load(code: &str, ty: &Ty) -> String {
        if *ty == Ty::Int { format!("i32::from({code})") } else { code.to_owned() }
    }

    /// A string literal as a variant of the enum `ty`.
    fn str_lit(&self, text: &str, ty: Option<&Ty>) -> (String, Ty) {
        match ty {
            Some(Ty::Enum(n)) => (format!("{n}::{}", pascal(text)), Ty::Enum(n.clone())),
            other => panic!("string {text:?} where {other:?} is expected"),
        }
    }

    fn path_ty(&self, base: &Ty, path: &[ExceptKey]) -> Ty {
        let mut ty = base.clone();
        for key in path {
            ty = match (key, &ty) {
                (ExceptKey::Field(f), Ty::Struct(n)) => Self::field_ty_of(&self.struct_fields(n), f.as_str()),
                (ExceptKey::Apply(_), Ty::Array(_, _, t)) => (**t).clone(),
                other => panic!("EXCEPT path {other:?}"),
            };
        }
        ty
    }

    /// Rust for `expr` and its type; `want` is the type the context expects.
    fn ex(&mut self, ctx: DefId, expr: &Expr, env: &mut Env, want: Option<&Ty>) -> (String, Ty) {
        match &expr.kind {
            ExprKind::Bool(b) => (b.to_string(), Ty::Bool),
            ExprKind::Int(i) => (i.to_string(), Ty::Int),
            ExprKind::Str(s) => self.str_lit(s.as_str(), want),
            ExprKind::Const(id) => {
                let name = upper(self.spec.constants[id.index()].name.as_str());
                // A boolean of the model is folded: the code holds no switch the model fixed.
                if let Some((_, _, value)) = self.consts.iter().find(|(c, t, _)| *c == name && t == "bool") {
                    return (value.clone(), Ty::Bool);
                }
                (name, Ty::Int)
            }
            ExprKind::Local(local) => env.local(local),
            ExprKind::Call { def, scope, args } => {
                let info = self.spec.def(*def);
                if !self.is_user(*def) {
                    let name = info.name.as_str().to_owned();
                    return self.std_op(ctx, &name, args, env);
                }
                match scope {
                    Scope::Global => {
                        if args.is_empty() {
                            if let Some(found) = self.sentinel(*def) {
                                return found;
                            }
                        }
                        let printed: Vec<(String, Ty)> = args.iter().map(|a| self.ex(ctx, a, env, None)).collect();
                        let tys: Vec<Ty> = printed.iter().map(|(_, t)| t.clone()).collect();
                        let (name, ty) = self.instance(*def, &tys);
                        let args: Vec<String> = printed.into_iter().map(|(c, _)| bare(&c)).collect();
                        (format!("{name}({})", args.join(", ")), ty)
                    }
                    Scope::Up(hops) => {
                        // A LET definition: inlined, its parameters bound once.
                        let parent = env.ancestor(*hops);
                        let printed: Vec<(String, Ty)> = args.iter().map(|a| self.ex(ctx, a, env, None)).collect();
                        let names: Vec<String> = self.spec.param_names[def].iter().map(|n| snake(n.as_str())).collect();
                        let spec: &'a Spec = self.spec;
                        let DefBody::Expr(body) = &spec.def(*def).body else { panic!("LET") };
                        let saved = env.push(Some(parent));
                        let mut locals = Vec::new();
                        for (slot, (n, (code, ty))) in names.iter().zip(printed).enumerate() {
                            if is_simple(&code) {
                                env.bind(slot, bare(&code), ty);
                                continue;
                            }
                            let local = self.fresh(n);
                            locals.push((local.clone(), code));
                            env.bind(slot, local, ty);
                        }
                        let (code, ty) = self.ex(*def, body, env, want);
                        env.cur = saved;
                        for (l, _) in &locals {
                            self.release(l);
                        }
                        let lets: String = locals
                            .iter()
                            .filter(|(l, _)| uses(&code, l))
                            .map(|(l, c)| format!("let {l} = {}; ", bare(c)))
                            .collect();
                        if lets.is_empty() { (code, ty) } else { (format!("{{ {lets}{} }}", bare(&code)), ty) }
                    }
                    Scope::Instance { .. } => panic!("INSTANCE is not in TLA-core"),
                }
            }
            ExprKind::Builtin { op, args } => self.builtin(ctx, *op, args, env, want),
            ExprKind::And(items) | ExprKind::Or(items) => {
                let and = matches!(expr.kind, ExprKind::And(_));
                let (unit, zero, op) = if and { ("true", "false", " && ") } else { ("false", "true", " || ") };
                let parts: Vec<String> = items.iter().map(|i| paren(&self.ex(ctx, i, env, None).0)).filter(|p| p != unit).collect();
                if parts.iter().any(|p| p == zero) {
                    return (zero.to_owned(), Ty::Bool);
                }
                if parts.is_empty() { (unit.to_owned(), Ty::Bool) } else { (parts.join(op), Ty::Bool) }
            }
            ExprKind::If { cond, then, otherwise } => {
                let (c, _) = self.ex(ctx, cond, env, None);
                let (t, tt) = self.ex(ctx, then, env, want);
                let (o, ot) = self.ex(ctx, otherwise, env, want.or(Some(&tt)));
                (format!("if {} {{ {} }} else {{ {} }}", bare(&c), bare(&t), bare(&o)), merge(&tt, &ot))
            }
            ExprKind::Case { arms, other } => self.case(ctx, arms, other.as_deref(), env, want),
            ExprKind::Quant { quantifier, bounds, body } => {
                let method = match format!("{quantifier:?}").as_str() {
                    "Exists" => "any",
                    "Forall" => "all",
                    q => panic!("quantifier {q}"),
                };
                self.nested(ctx, bounds, 0, body, env, method)
            }
            ExprKind::Choose { pattern: Pattern::Names(slots), set: Some(set), body } if slots.len() == 1 => {
                let it = self.iter_of(ctx, set, env);
                let name = self.bound_name(env, set);
                env.bind(slots[0], name.clone(), Ty::Int);
                let (b, _) = self.ex(ctx, body, env, None);
                self.release(&name);
                let b = self.least(&it, &name, &bare(&b));
                (format!("witness({it}.find(|&{name}| {}))", bare(&b)), Ty::Int)
            }
            ExprKind::SetEnum(items) => {
                let ty = match want {
                    Some(Ty::Bits(d)) => Ty::Bits(d.clone()),
                    _ => Ty::Bits(String::new()),
                };
                if items.is_empty() {
                    return ("0".into(), ty);
                }
                let parts: Vec<String> =
                    items.iter().map(|i| format!("bit({})", bare(&self.ex(ctx, i, env, None).0))).collect();
                (parts.join(" | "), ty)
            }
            ExprKind::SetFilter { bound, pred } => {
                let Pattern::Names(slots) = &bound.pattern else { panic!("pattern") };
                let it = self.iter_of(ctx, &bound.set, env);
                let dom = self.domain(ctx, &bound.set);
                let name = self.bound_name(env, &bound.set);
                env.bind(slots[0], name.clone(), Ty::Int);
                let (p, _) = self.ex(ctx, pred, env, None);
                self.release(&name);
                (format!("{it}.filter(|&{name}| {}).fold(0, |acc, x| acc | bit(x))", bare(&p)), Ty::Bits(dom))
            }
            ExprKind::Tuple(items) => match items.as_slice() {
                [] => ("None".into(), Ty::Opt(Box::new(Ty::Unknown))),
                [one] => {
                    let (c, t) = self.ex(ctx, one, env, None);
                    (format!("Some({})", Self::store(&c, &t)), Ty::Opt(Box::new(t)))
                }
                _ => panic!("a sequence of more than one element"),
            },
            ExprKind::Record(fields) => self.record(ctx, fields, env),
            ExprKind::Function { bounds, body } => {
                let [bound] = bounds.as_slice() else { panic!("one bound") };
                let Pattern::Names(slots) = &bound.pattern else { panic!("pattern") };
                let dom = self.domain(ctx, &bound.set);
                let len = self.domains[&dom].len();
                let name = self.bound_name(env, &bound.set);
                env.bind(slots[0], name.clone(), Ty::Int);
                let (b, t) = self.ex(ctx, body, env, None);
                self.release(&name);
                let param = if uses(&b, &name) { name } else { "_".into() };
                (format!("{dom}.map(|{param}| {})", Self::store(&b, &t)), Ty::Array(dom, len, Box::new(t)))
            }
            ExprKind::FuncApp { func, args } => {
                let (f, ft) = self.ex(ctx, func, env, None);
                let Ty::Array(_, _, elem) = ft else { panic!("application of {ft:?}") };
                let (a, _) = self.ex(ctx, &args[0], env, None);
                (Self::load(&format!("at(&{}, {})", paren(&f), bare(&a)), &elem), *elem)
            }
            ExprKind::Dot { record, field } => {
                let (r, rt) = self.ex(ctx, record, env, None);
                match rt {
                    Ty::Struct(n) => {
                        let ty = Self::field_ty_of(&self.struct_fields(&n), field.as_str());
                        (Self::load(&format!("{}.{}", paren(&r), snake(field.as_str())), &ty), ty)
                    }
                    Ty::Union(u) => {
                        let (union, tag) = env.variant.get(&r).cloned().unwrap_or_else(|| panic!("{r}.{field} outside a match"));
                        assert_eq!(union, u);
                        let fields = self.union_variants(&u).into_iter().find(|(t, _)| *t == tag).expect("variant").1;
                        let ty = Self::field_ty_of(&fields, field.as_str());
                        (Self::load(&format!("{r}_{}", snake(field.as_str())), &ty), ty)
                    }
                    other => panic!("field of {other:?}"),
                }
            }
            ExprKind::Except { base, updates } => self.except(ctx, base, updates, env),
            other => panic!("not in TLA-core: {other:?}"),
        }
    }

    fn except(&mut self, ctx: DefId, base: &Expr, updates: &[tla_tools_resolve::ExceptUpdate], env: &mut Env) -> (String, Ty) {
        let (b, bt) = self.ex(ctx, base, env, None);
        let r = self.fresh("r");
        let mut code = format!("{{ let mut {r} = {}; ", bare(&b));
        for update in updates {
            let ty = self.path_ty(&bt, &update.path);
            let old = self.fresh("old");
            let mut lvalue = r.clone();
            let mut deref = false;
            let mut guards = Vec::new();
            let mut slots = Vec::new();
            let mut cur = bt.clone();
            for key in &update.path {
                match key {
                    ExceptKey::Field(f) => {
                        lvalue = format!("{lvalue}.{}", snake(f.as_str()));
                        deref = false;
                        cur = self.path_ty(&cur, std::slice::from_ref(key));
                    }
                    ExceptKey::Apply(keys) => {
                        let (k, _) = self.ex(ctx, &keys[0], env, None);
                        let slot = self.fresh("slot");
                        // A key outside the domain leaves the function as it is.
                        guards.push(format!(
                            "if let Some({slot}) = usize::try_from({}).ok().and_then(|i| {lvalue}.get_mut(i)) {{ ",
                            bare(&k)
                        ));
                        lvalue = slot.clone();
                        slots.push(slot);
                        deref = true;
                        cur = self.path_ty(&cur, std::slice::from_ref(key));
                    }
                }
            }
            let target = if deref { format!("*{lvalue}") } else { lvalue };
            env.bind(update.at, old.clone(), ty.clone());
            let (v, _) = self.ex(ctx, &update.value, env, Some(&ty));
            let read = if uses(&v, &old) { format!("let {old} = {}; ", Self::load(&target, &ty)) } else { String::new() };
            let closing = "} ".repeat(guards.len());
            self.release(&old);
            for slot in &slots {
                self.release(slot);
            }
            code.push_str(&format!("{}{read}{target} = {}; {closing}", guards.join(""), Self::store(&v, &ty)));
        }
        code.push_str(&format!("{r} }}"));
        self.release(&r);
        (code, bt)
    }

    fn nested(&mut self, ctx: DefId, bounds: &[tla_tools_resolve::Bound], at: usize, body: &Expr, env: &mut Env, method: &str) -> (String, Ty) {
        if at == bounds.len() {
            return self.ex(ctx, body, env, None);
        }
        let bound = &bounds[at];
        let Pattern::Names(slots) = &bound.pattern else { panic!("pattern") };
        let it = self.iter_of(ctx, &bound.set, env);
        let name = self.bound_name(env, &bound.set);
        assert_eq!(slots.len(), 1, "one name to a bound");
        env.bind(slots[0], name.clone(), Ty::Int);
        let (inner, _) = self.nested(ctx, bounds, at + 1, body, env, method);
        self.release(&name);
        let param = if uses(&inner, &name) { name } else { "_".into() };
        (format!("{it}.{method}(|{param}| {})", bare(&inner)), Ty::Bool)
    }

    fn builtin(&mut self, ctx: DefId, op: Builtin, args: &[Expr], env: &mut Env, _want: Option<&Ty>) -> (String, Ty) {
        match op {
            Builtin::Eq | Builtin::Neq => {
                let sym = if op == Builtin::Eq { "==" } else { "!=" };
                let (l, r) = if matches!(args[0].kind, ExprKind::Str(_)) { (&args[1], &args[0]) } else { (&args[0], &args[1]) };
                let (a, at) = self.ex(ctx, l, env, None);
                let (b, _) = self.ex(ctx, r, env, Some(&at));
                (format!("{} {sym} {}", paren(&a), paren(&b)), Ty::Bool)
            }
            Builtin::Not => (format!("!{}", paren(&self.ex(ctx, &args[0], env, None).0)), Ty::Bool),
            Builtin::Implies => {
                let a = self.ex(ctx, &args[0], env, None).0;
                let b = self.ex(ctx, &args[1], env, None).0;
                (format!("!{} || {}", paren(&a), paren(&b)), Ty::Bool)
            }
            Builtin::In | Builtin::NotIn => {
                let (x, _) = self.ex(ctx, &args[0], env, None);
                let (s, st) = self.ex(ctx, &args[1], env, None);
                assert!(matches!(st, Ty::Bits(_)), "membership in {st:?}");
                let test = format!("bit_in({}, {})", bare(&x), bare(&s));
                (if op == Builtin::In { test } else { format!("!{test}") }, Ty::Bool)
            }
            Builtin::SubsetEq => {
                let a = self.ex(ctx, &args[0], env, None).0;
                let b = self.ex(ctx, &args[1], env, None).0;
                (format!("{} & !{} == 0", paren(&a), paren(&b)), Ty::Bool)
            }
            Builtin::Cup | Builtin::Cap | Builtin::SetMinus => {
                let (a, at) = self.ex(ctx, &args[0], env, None);
                let (b, bt) = self.ex(ctx, &args[1], env, Some(&at));
                let (a, b) = (paren(&a), paren(&b));
                let code = match op {
                    Builtin::Cup => format!("{a} | {b}"),
                    Builtin::Cap => format!("{a} & {b}"),
                    _ => format!("{a} & !{b}"),
                };
                (code, merge(&at, &bt))
            }
            other => panic!("not in TLA-core: {other:?}"),
        }
    }

    fn record(&mut self, ctx: DefId, fields: &[(tla_tools_value::Symbol, Expr)], env: &mut Env) -> (String, Ty) {
        let tag = fields.iter().find(|(n, _)| n.as_str() == "tag").map(|(_, e)| match &e.kind {
            ExprKind::Str(s) => s.as_str().to_owned(),
            _ => panic!("a literal tag"),
        });
        if let Some(tag) = tag {
            // The union with the fewest variants that has this tag.
            let mut best: Option<(String, Vec<Field>, usize)> = None;
            for (n, d, _) in &self.defs {
                if let TyDef::Union(vs) = d {
                    if let Some((_, fs)) = vs.iter().find(|(t, _)| *t == tag) {
                        if best.as_ref().is_none_or(|(_, _, size)| vs.len() < *size) {
                            best = Some((n.clone(), fs.clone(), vs.len()));
                        }
                    }
                }
            }
            let (union, variant_fields, _) = best.unwrap_or_else(|| panic!("no union has tag {tag}"));
            let mut parts = Vec::new();
            for (name, ty, _) in &variant_fields {
                let (_, value) = fields.iter().find(|(n, _)| n.as_str() == name).expect("field");
                let (c, _) = self.ex(ctx, value, env, Some(ty));
                parts.push(format!("{}: {}", snake(name), Self::store(&c, ty)));
            }
            return (variant(&union, &tag, &parts.join(", ")), Ty::Union(union));
        }
        let names: Vec<String> = fields.iter().map(|(n, _)| n.as_str().to_owned()).collect();
        let line = self.line(self.spec.def(ctx).module.index(), fields[0].1.span.start);
        let strukt = self.struct_for(&names, line);
        let declared = self.struct_fields(&strukt);
        let mut parts = Vec::new();
        for (name, value) in fields {
            let want = declared.iter().find(|(f, _, _)| f == name.as_str()).map(|(_, t, _)| t.clone());
            let want = want.filter(|t| *t != Ty::Unknown);
            let (c, t) = self.ex(ctx, value, env, want.as_ref());
            self.refine_field(&strukt, name.as_str(), &t);
            parts.push(format!("{}: {}", snake(name.as_str()), Self::store(&c, &t)));
        }
        (format!("{strukt} {{ {} }}", parts.join(", ")), Ty::Struct(strukt))
    }

    fn case(&mut self, ctx: DefId, arms: &[(Expr, Expr)], other: Option<&Expr>, env: &mut Env, want: Option<&Ty>) -> (String, Ty) {
        // CASE x.tag = "A" -> ... [] x.tag = "B" -> ...: a match on x's variant.
        let tag_of = |cond: &Expr| -> Option<(Local, String)> {
            let ExprKind::Builtin { op: Builtin::Eq, args } = &cond.kind else { return None };
            let (ExprKind::Dot { record, field }, ExprKind::Str(tag)) = (&args[0].kind, &args[1].kind) else { return None };
            let ExprKind::Local(local) = &record.kind else { return None };
            (field.as_str() == "tag").then(|| (local.clone(), tag.as_str().to_owned()))
        };
        let tags: Option<Vec<(Local, String)>> = arms.iter().map(|(c, _)| tag_of(c)).collect();
        let Some(tags) = tags else { panic!("a CASE on other than a tag") };
        let (scrutinee, sty) = env.local(&tags[0].0);
        let Ty::Union(union) = sty else { panic!("CASE on {sty:?}") };
        let variants = self.union_variants(&union);
        let covered = variants.iter().all(|(t, _)| tags.iter().any(|(_, x)| x == t));
        assert!(covered || other.is_some(), "a CASE whose tags do not cover {union} (T3)");
        let top = self.top.take();
        let mut ty = want.cloned().unwrap_or(Ty::Unknown);
        let mut code = format!("match {scrutinee} {{\n");
        let module = env.module;
        for ((_, tag), (cond, body)) in tags.iter().zip(arms) {
            let fields = &variants.iter().find(|(t, _)| t == tag).unwrap_or_else(|| panic!("no variant {tag}")).1;
            env.variant.insert(scrutinee.clone(), (union.clone(), tag.clone()));
            let arm_names: std::collections::HashSet<String> = top
                .iter()
                .flat_map(|t| t.params.iter().map(|(n, _)| n.clone()))
                .chain(fields.iter().map(|(f, _, _)| format!("{scrutinee}_{}", snake(f))))
                .collect();
            let saved_used = top.is_some().then(|| std::mem::replace(&mut self.used, arm_names));
            let (b, bt) = self.ex(ctx, body, env, if ty == Ty::Unknown { None } else { Some(&ty) });
            if let Some(saved) = saved_used {
                self.used = saved;
            }
            env.variant.remove(&scrutinee);
            ty = merge(&ty, &bt);
            let used: Vec<&Field> = fields.iter().filter(|(f, _, _)| uses(&b, &format!("{scrutinee}_{}", snake(f)))).collect();
            let mut binds: Vec<String> = used.iter().map(|(f, _, _)| format!("{}: {scrutinee}_{}", snake(f), snake(f))).collect();
            if used.len() < fields.len() {
                binds.push("..".into());
            }
            let pattern = variant(&union, tag, &binds.join(", "));
            let arm = match &top {
                Some(t) => {
                    // The arm as a function of its own, named after its caller and its tag.
                    let helper = format!("{}_{}", t.name, snake(tag));
                    let mut params: Vec<(String, String)> = t
                        .params
                        .iter()
                        .filter(|(n, _)| *n != scrutinee && uses(&b, n))
                        .map(|(n, ty)| (n.clone(), self.rust_ty(ty)))
                        .collect();
                    params.extend(used.iter().map(|(f, fty, _)| (format!("{scrutinee}_{}", snake(f)), self.field_ty(fty))));
                    let sig: Vec<String> = params.iter().map(|(n, t)| format!("{n}: {t}")).collect();
                    let args: Vec<String> = params.iter().map(|(n, _)| n.clone()).collect();
                    let line = self.line(module, cond.span.start);
                    let fn_names: Vec<String> = self.fns.iter().map(|f| f.name.clone()).collect();
                    let body = bare(&tidy(&hoist(&b, &args, &fn_names)));
                    let code = format!(
                        "/// From the arm `{scrutinee}.tag = \"{tag}\"` of `{}` (SynodPriest.tla:{line}).\nfn {helper}({}) -> {} {{\n    {body}\n}}\n",
                        t.def_name,
                        sig.join(", "),
                        self.rust_ty(&bt),
                    );
                    self.fns.push(FnItem { name: helper.clone(), code, group: Group::Arm, public: false });
                    format!("{helper}({})", args.join(", "))
                }
                None => bare(&b),
            };
            code.push_str(&format!("        {pattern} => {arm},\n"));
        }
        if !covered {
            let o = other.expect("checked above");
            let rest = self.ex(ctx, o, env, Some(&ty)).0;
            code.push_str(&format!("        _ => {},\n", bare(&rest)));
        }
        self.top = top;
        code.push_str("    }");
        (code, ty)
    }

    /// A tla-rs value of type `ty` as a Rust literal.
    fn lit(&self, value: &Value, ty: &Ty) -> String {
        match ty {
            Ty::Int => value.as_int().expect("int").to_string(),
            Ty::Bool => value.as_bool().expect("bool").to_string(),
            Ty::Enum(n) => match value {
                Value::Str(s) => format!("{n}::{}", pascal(s.as_str())),
                _ => panic!("enum value"),
            },
            Ty::Bits(_) => {
                let bits = value.elements().expect("set").iter().fold(0u64, |acc, v| acc | 1 << v.as_int().expect("int"));
                bits.to_string()
            }
            Ty::Union(u) => {
                let tag = value.field(tla_tools_value::Symbol::intern("tag")).expect("tag");
                let Value::Str(tag) = tag else { panic!("tag") };
                let fields = self.union_variants(u).into_iter().find(|(t, _)| t == tag.as_str()).expect("variant").1;
                let parts: Vec<String> = fields
                    .iter()
                    .map(|(f, t, _)| format!("{}: {}", snake(f), self.lit(&value.field(tla_tools_value::Symbol::intern(f)).expect("field"), t)))
                    .collect();
                variant(u, tag.as_str(), &parts.join(", "))
            }
            other => panic!("literal of {other:?}"),
        }
    }

    /// The values of the set definition `name`, of union type, as a Rust array.
    fn values_const(&mut self, name: &str, of: &str) -> String {
        let def = self.def_id(name);
        let line = self.def_line(def);
        let value = self.ev.eval_def(def, None).expect("a set");
        let elements = value.elements().expect("finite");
        let ty = Ty::Union(of.to_owned());
        // In Rust's order of the values (variant, then fields), not tla-rs's: tla-rs orders strings
        // by when they were interned, which depends on which modules the run loaded.
        let variants = self.union_variants(of);
        let key = |v: &Value| -> Vec<i64> {
            let tag = match v.field(tla_tools_value::Symbol::intern("tag")) {
                Ok(Value::Str(t)) => t.as_str().to_owned(),
                _ => panic!("a tagged record"),
            };
            let position = variants.iter().position(|(t, _)| *t == tag).expect("a variant");
            let mut key = vec![position as i64];
            for (f, fty, _) in &variants[position].1 {
                let field = v.field(tla_tools_value::Symbol::intern(f)).expect("a field");
                key.push(match fty {
                    Ty::Int => i64::from(field.as_int().expect("an integer")),
                    Ty::Bool => i64::from(field.as_bool().expect("a boolean")),
                    Ty::Bits(_) => field.elements().expect("a set").iter().fold(0, |m, x| m | 1 << x.as_int().expect("an integer")),
                    other => panic!("an ordering key for {other:?}"),
                });
            }
            key
        };
        let mut elements: Vec<&Value> = elements.iter().collect();
        elements.sort_by_key(|v| key(v));
        let items: Vec<String> = elements.iter().map(|v| format!("    {},", self.lit(v, &ty))).collect();
        format!(
            "/// The values of `{name}` (SynodPriest.tla:{line}).\npub const {}: [{of}; {}] = [\n{}\n];\n",
            upper(name),
            items.len(),
            items.join("\n")
        )
    }

    /// The inherent `impl` of the union `of`: `COUNT`, `index` and its inverse `from_index`, by
    /// mixed-radix arithmetic over the domains of the fields, so no table of values is needed.
    fn index_impl(&self, of: &str) -> String {
        let mut offset: i64 = 0;
        let (mut to_index, mut from_index) = (Vec::new(), Vec::new());
        for (tag, fields) in self.union_variants(of) {
            let (mut terms, mut binds, mut digits, mut checks) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
            let mut radix: i64 = 1;
            for (f, ty, _) in fields.iter().rev() {
                assert_eq!(*ty, Ty::Int, "{tag}.{f}: an index over integer fields only");
                let values = &self.field_doms[&(tag.clone(), f.clone())];
                let (lo, hi) = (*values.iter().min().expect("a value"), *values.iter().max().expect("a value"));
                assert_eq!(values.len() as i64, hi - lo + 1, "{tag}.{f}: a contiguous domain");
                let len = hi - lo + 1;
                let x = snake(f);
                let pos = match lo {
                    0 => format!("i32::from({x})"),
                    l if l < 0 => format!("(i32::from({x}) + {})", -l),
                    l => format!("(i32::from({x}) - {l})"),
                };
                terms.push(if radix == 1 { pos } else { format!("{pos} * {radix}") });
                let r = if offset == 0 { "i" } else { "r" };
                digits.push(format!("{x}: digit({r}, {radix}, {len}, {lo})"));
                checks.push(format!("({lo}..={hi}).contains(&{x})"));
                binds.push(x);
                radix *= len;
            }
            if offset != 0 {
                terms.push(offset.to_string());
            }
            terms.reverse();
            binds.reverse();
            digits.reverse();
            let sum = if terms.is_empty() { "0".to_owned() } else { terms.join(" + ") };
            checks.reverse();
            let index = if checks.is_empty() { format!("Some({sum})") } else { format!("({}).then_some({sum})", checks.join(" && ")) };
            to_index.push(format!("            {} => {index},", variant("Self", &tag, &binds.join(", "))));
            let value = format!("Some({})", variant("Self", &tag, &digits.join(", ")));
            let last = offset + radix - 1;
            let range = if radix == 1 { offset.to_string() } else { format!("{offset}..={last}") };
            let arm = if digits.is_empty() || offset == 0 {
                value
            } else {
                format!("{{ let r = i - {offset}; {value} }}")
            };
            from_index.push(format!("            {range} => {arm},"));
            offset += radix;
        }
        format!(
            "impl {of} {{\n    /// The number of values of `{of}`.\n    pub const COUNT: usize = {offset};\n\n    \
             /// The position of `self` among all values of `{of}`, in `0..{of}::COUNT`: a mixed-radix\n    \
             /// number over the domains of its fields. `None` for a value outside `{of}`.\n    \
             #[must_use]\n    pub fn index(self) -> Option<usize> {{\n        let i = match self {{\n{}\n        }};\n        \
             i.and_then(|i| usize::try_from(i).ok())\n    }}\n\n    \
             /// The value of `{of}` at position `i`, the inverse of `index`. `None` from `{of}::COUNT` on.\n    \
             #[must_use]\n    pub fn from_index(i: usize) -> Option<Self> {{\n        match i {{\n{}\n            _ => None,\n        }}\n    }}\n}}\n",
            to_index.join("\n"),
            from_index.join("\n")
        )
    }

    /// The number of values of the set definition `name`.
    fn count(&mut self, name: &str) -> usize {
        let def = self.def_id(name);
        self.ev.eval_def(def, None).expect("a set").elements().expect("finite").len()
    }

    // ---- α: each generated type to its tla-rs value

    fn enc(&self, x: &str, ty: &Ty) -> String {
        match ty {
            Ty::Int => format!("v_int(i32::from({x}))"),
            Ty::Bool => format!("Value::Bool({x})"),
            Ty::Enum(n) | Ty::Struct(n) | Ty::Union(n) => format!("{}_value(&{x})", snake(n)),
            Ty::Bits(d) => format!("v_bits({x}, &{d})"),
            Ty::Array(d, _, t) => format!(
                "Value::function({d}.iter().enumerate().map(|(i, d)| (v_int(*d), {})).collect()).expect(\"a function\")",
                self.enc(&format!("{x}[i]"), t)
            ),
            Ty::Opt(t) => format!("Value::tuple({x}.iter().map(|y| {}).collect())", self.enc("*y", t)),
            Ty::Unknown => panic!("unknown"),
        }
    }

    fn value_fns(&self) -> String {
        let mut out = String::new();
        for (name, def, _) in &self.defs {
            let f = snake(name);
            match def {
                TyDef::Enum(vs) => {
                    let arms: Vec<String> = vs.iter().map(|v| format!("        {name}::{} => Value::str({v:?}),", pascal(v))).collect();
                    out.push_str(&format!("pub fn {f}_value(x: &{name}) -> Value {{\n    match x {{\n{}\n    }}\n}}\n\n", arms.join("\n")));
                }
                TyDef::Struct(fields) => {
                    let parts: Vec<String> = fields
                        .iter()
                        .map(|(n, t, _)| format!("        (sym({n:?}), {}),", self.enc(&format!("x.{}()", snake(n)), t)))
                        .collect();
                    out.push_str(&format!("pub fn {f}_value(x: &{name}) -> Value {{\n    Value::record(vec![\n{}\n    ])\n}}\n\n", parts.join("\n")));
                }
                TyDef::Union(vs) => {
                    let arms: Vec<String> = vs
                        .iter()
                        .map(|(tag, fields)| {
                            let binds: Vec<String> = fields.iter().map(|(n, _, _)| snake(n)).collect();
                            let mut parts = vec![format!("(sym(\"tag\"), Value::str({tag:?}))")];
                            parts.extend(fields.iter().map(|(n, t, _)| format!("(sym({n:?}), {})", self.enc(&format!("(*{})", snake(n)), t))));
                            format!("        {} => Value::record(vec![{}]),", variant(name, tag, &binds.join(", ")), parts.join(", "))
                        })
                        .collect();
                    out.push_str(&format!("pub fn {f}_value(x: &{name}) -> Value {{\n    match x {{\n{}\n    }}\n}}\n\n", arms.join("\n")));
                }
            }
        }
        out
    }

    /// One item per type: its definition (with its getters) and its other `impl` blocks, each
    /// named by the file suffix it takes in the multi-file layout. `field_vis` is the fields'
    /// visibility: private in one file, `pub(crate) ` across files.
    fn type_items(&self, field_vis: &str) -> Vec<TypeItem> {
        let mut items: Vec<TypeItem> = Vec::new();
        let derive = "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]";
        for (name, def, line) in &self.defs {
            let doc = format!("/// `{name}` (SynodPriest.tla:{line}).");
            match def {
                TyDef::Struct(fields) => {
                    // Private fields: a value comes only from the crate's functions, and a getter
                    // gives an integer field as `i32`, so the storage type stays internal.
                    let fs: Vec<String> = fields
                        .iter()
                        .map(|(n, t, l)| format!("    /// `{n}` (SynodPriest.tla:{l}).\n    {field_vis}{}: {},", snake(n), self.field_ty(t)))
                        .collect();
                    let getters: Vec<String> = fields
                        .iter()
                        .map(|(n, t, l)| {
                            let f = snake(n);
                            let (ty, get) = if *t == Ty::Int { ("i32".to_owned(), format!("i32::from(self.{f})")) } else { (self.field_ty(t), format!("self.{f}")) };
                            format!("    /// `{n}` (SynodPriest.tla:{l}).\n    #[must_use]\n    pub fn {f}(&self) -> {ty} {{\n        {get}\n    }}")
                        })
                        .collect();
                    let def = format!(
                        "{doc}\n{derive}\npub struct {name} {{\n{}\n}}\n\nimpl {name} {{\n{}\n}}\n",
                        fs.join("\n"),
                        getters.join("\n\n")
                    );
                    items.push(TypeItem { name: name.clone(), def, impls: Vec::new() });
                }
                TyDef::Enum(vs) => {
                    let vs: Vec<String> = vs.iter().map(|v| format!("    /// `\"{v}\"`.\n    {},", pascal(v))).collect();
                    let def = format!("{doc}\n{derive}\npub enum {name} {{\n{}\n}}\n", vs.join("\n"));
                    items.push(TypeItem { name: name.clone(), def, impls: Vec::new() });
                }
                TyDef::Union(vs) => {
                    let vs: Vec<String> = vs
                        .iter()
                        .map(|(tag, fields)| {
                            let fs: Vec<String> = fields
                                .iter()
                                .map(|(n, t, l)| format!("        /// `{n}` (SynodPriest.tla:{l}).\n        {}: {},", snake(n), self.field_ty(t)))
                                .collect();
                            if fs.is_empty() {
                                format!("    /// `tag = \"{tag}\"`.\n    {tag},")
                            } else {
                                format!("    /// `tag = \"{tag}\"`.\n    {tag} {{\n{}\n    }},", fs.join("\n"))
                            }
                        })
                        .collect();
                    let def = format!("{doc}\n{derive}\npub enum {name} {{\n{}\n}}\n", vs.join("\n"));
                    items.push(TypeItem { name: name.clone(), def, impls: Vec::new() });
                }
            }
        }
        // A union whose variants all belong to another converts into it.
        for (small, d, _) in &self.defs {
            let TyDef::Union(svs) = d else { continue };
            for (big, e, _) in &self.defs {
                let TyDef::Union(bvs) = e else { continue };
                if small == big || bvs.len() <= svs.len() || !svs.iter().all(|v| bvs.contains(v)) {
                    continue;
                }
                let arms: Vec<String> = svs
                    .iter()
                    .map(|(tag, fields)| {
                        let fs: Vec<String> = fields.iter().map(|(n, _, _)| snake(n)).collect();
                        let inner = fs.join(", ");
                        format!("            {} => {},", variant(small, tag, &inner), variant(big, tag, &inner))
                    })
                    .collect();
                let code = format!(
                    "impl From<{small}> for {big} {{\n    fn from(x: {small}) -> Self {{\n        match x {{\n{}\n        }}\n    }}\n}}\n",
                    arms.join("\n")
                );
                let item = items.iter_mut().find(|i| i.name == *big).expect("the target type");
                match item.impls.iter_mut().find(|(suffix, _)| suffix == "from") {
                    Some((_, all)) => {
                        all.push('\n');
                        all.push_str(&code);
                    }
                    None => item.impls.push(("from".into(), code)),
                }
            }
        }
        items
    }
}

/// UTC now as `YYYY-MM-DD HH:MM:SS UTC`, from the system clock.
fn utc_now() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).expect("after 1970").as_secs() as i64;
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02} UTC", rem / 3_600, rem % 3_600 / 60, rem % 60)
}

/// `git` run in `dir`, its trimmed output, or `unknown`.
fn git(dir: &Path, args: &[&str]) -> String {
    std::process::Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .unwrap_or_else(|| "unknown".into())
}

/// The header of every generated file: what made it, from what, and when.
fn header(spec_dir: &Path, consts: &[(String, String)], command: &str) -> String {
    // The source as a path from the repository's root, so the header names no machine.
    let top = git(spec_dir, &["rev-parse", "--show-toplevel"]);
    let full = spec_dir.join("SynodPriest.tla");
    let source = full.strip_prefix(&top).map(Path::to_path_buf).unwrap_or(full);
    let commit = git(spec_dir, &["rev-parse", "--short=12", "HEAD"]);
    let dirty = git(spec_dir, &["status", "--porcelain", "--", "SynodPriest.tla"]);
    let state = if dirty.is_empty() { "committed" } else { "uncommitted changes" };
    let tla_rs = TLA_RS_COMMIT;
    let model: Vec<String> = consts.iter().map(|(n, v)| format!("{n} = {v}")).collect();
    format!(
        "// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.\n\
         //\n\
         // Generated:  {}\n\
         // Generator:  {} {} (gen2)\n\
         // Parser:     tla-rs {tla_rs}\n\
         // Source:     {} (ultrastate {commit}, {state})\n\
         // Model:      {}\n\
         // Command:    {command}\n\n",
        utc_now(),
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION"),
        source.display(),
        model.join(", "),
    )
}

/// The tla-rs commit this generator is pinned to (Cargo.toml).
const TLA_RS_COMMIT: &str = "f1f6c668965d";

/// The license header of the repository's sources (scripts/license-headers.py).
const LICENSE: &str = "// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.\n\
//\n\
// Licensed under the Apache License, Version 2.0 (the \"License\").\n\
// SPDX-License-Identifier: Apache-2.0\n";

/// The documentation and crate attributes of a generated crate. The crate takes the workspace's
/// lint table; the attributes add what a generated core holds beyond it.
const CRATE_DOC: &str = "//! The Synod priest of *The Part-Time Parliament*, generated from `SynodPriest.tla`: its types,\n\
//! `step` and `init_node`. `no_std`, no heap, no `unsafe`, and no implicit panic: a function is\n\
//! read through `at`, written through `get_mut`, and every integer is stored as `Int` and computed\n\
//! in `i32`. The tests of the crate that explores it hold `step` to the specification's `Step`.\n\
#![no_std]\n\
#![forbid(unsafe_code)]\n\
#![deny(clippy::indexing_slicing, clippy::as_conversions, clippy::cast_possible_truncation)]\n\n";

/// The manifest of a generated crate, after the header.
const CRATE_MANIFEST: &str = "[package]\n\
name = \"{name}\"\n\
description = \"The Synod priest of The Part-Time Parliament, generated from SynodPriest.tla: no_std, no heap, no unsafe\"\n\
edition.workspace = true\n\
rust-version.workspace = true\n\
version.workspace = true\n\
license = \"Apache-2.0\"\n\
publish = false\n\n\
[lints]\n\
workspace = true\n";

/// The smallest signed type holding `lo..=hi`.
fn int_type(lo: i64, hi: i64) -> &'static str {
    if lo >= i64::from(i8::MIN) && hi <= i64::from(i8::MAX) {
        "i8"
    } else if lo >= i64::from(i16::MIN) && hi <= i64::from(i16::MAX) {
        "i16"
    } else {
        assert!(lo >= i64::from(i32::MIN) && hi <= i64::from(i32::MAX), "an integer domain past i32");
        "i32"
    }
}

/// The smallest unsigned type with at least `bits` bits.
fn set_type(bits: i64) -> (&'static str, u32) {
    match bits {
        0..=8 => ("u8", 8),
        9..=16 => ("u16", 16),
        17..=32 => ("u32", 32),
        _ => ("u64", 64),
    }
}

/// The helpers the generated code may call; each is printed only where it is used.
fn helpers(set_bits: u32) -> Vec<(&'static str, String)> {
    vec![
        (
            "narrow",
            "/// `x` as a field stores it. T3 proves that every stored value lies in its domain, so the\n\
             /// fallback is never taken.\nfn narrow(x: i32) -> Int {\n    \
             debug_assert!(Int::try_from(x).is_ok(), \"a value of its domain (T3)\");\n    \
             Int::try_from(x).unwrap_or(Int::MIN)\n}\n"
                .into(),
        ),
        (
            "bit",
            "/// The set `{x}`; empty for an `x` no `Set` holds.\nfn bit(x: i32) -> Set {\n    \
             let one: Set = 1;\n    u32::try_from(x).ok().and_then(|x| one.checked_shl(x)).unwrap_or(0)\n}\n"
                .into(),
        ),
        ("bit_in", "/// `x \\in s`.\nfn bit_in(x: i32, s: Set) -> bool {\n    (bit(x) & s) != 0\n}\n".into()),
        (
            "bits",
            format!(
                "/// The elements of `s`, least first.\nfn bits(s: Set) -> impl Iterator<Item = i32> {{\n    \
                 (0..{set_bits}u8).filter(move |&i| ((s >> i) & 1) == 1).map(i32::from)\n}}\n"
            ),
        ),
        (
            "card",
            "/// `Cardinality(s)`.\nfn card(s: Set) -> i32 {\n    i32::try_from(s.count_ones()).unwrap_or(i32::MAX)\n}\n"
                .into(),
        ),
        (
            "digit",
            "/// The value of a field at mixed-radix position `r`: digit `r / radix % len`, from `lo`.\n\
             fn digit(r: usize, radix: usize, len: usize, lo: i32) -> Int {\n    \
             narrow(lo + i32::try_from(r / radix % len).unwrap_or(0))\n}\n"
                .into(),
        ),
        (
            "witness",
            "/// The value a CHOOSE found. T3 proves that every CHOOSE has a witness, so the fallback is\n\
             /// never taken.\nfn witness(found: Option<i32>) -> i32 {\n    \
             debug_assert!(found.is_some(), \"CHOOSE has a witness (T3)\");\n    found.unwrap_or(0)\n}\n"
                .into(),
        ),
        (
            "at",
            "/// `a[i]` for a function over `0..L`. T3 proves that every application lies in its domain;\n\
             /// the clamp keeps the read total.\n\
             #[expect(clippy::indexing_slicing, reason = \"the index is clamped to 0..L, and L > 0 holds at compile time\")]\n\
             fn at<T: Copy, const L: usize>(a: &[T; L], i: i32) -> T {\n    \
             const { assert!(L > 0) };\n    a[usize::try_from(i).unwrap_or(0).min(L - 1)]\n}\n"
                .into(),
        ),
    ]
}

/// The edition rustfmt formats with: the workspace's, which the generated manifest inherits, so
/// `cargo fmt` leaves the output as it is.
const EDITION: &str = "2021";

/// Whether `--multiple_out_files` was given.
static MULTIPLE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let (flags, positional): (Vec<String>, Vec<String>) = std::env::args().skip(1).partition(|a| a.starts_with("--"));
    let mut crate_name: Option<String> = None;
    for flag in &flags {
        if flag == "--multiple_out_files" {
            MULTIPLE.store(true, std::sync::atomic::Ordering::Relaxed);
        } else if let Some(name) = flag.strip_prefix("--folder_out_name=") {
            let valid = name.starts_with(|c: char| c.is_ascii_lowercase())
                && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
            assert!(valid, "--folder_out_name={name}: a crate name of lowercase letters, digits and `_`");
            crate_name = Some(name.to_owned());
        } else {
            panic!("unknown flag {flag}");
        }
    }
    let mut args = positional.into_iter();
    let spec_dir = PathBuf::from(args.next().expect("the directory of SynodPriest.tla"));
    let cfg = PathBuf::from(args.next().expect("a model config"));
    // A directory is a crate to write in full: its Cargo.toml and src/lib.rs.
    let core_out = PathBuf::from(args.next().expect("the core file, or the crate directory, to write"));
    let value_out = args.next().map(PathBuf::from);

    let spec_dir_abs = std::fs::canonicalize(&spec_dir).expect("the spec directory exists");
    // The run as a command from the repository's root, which scripts/check-generated.py replays.
    let top = PathBuf::from(git(&spec_dir_abs, &["rev-parse", "--show-toplevel"]));
    let from_top = |p: &Path| {
        let abs = std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
        abs.strip_prefix(&top).map(|r| r.display().to_string()).unwrap_or_else(|_| p.display().to_string())
    };
    let mut command = vec!["gen2".to_owned()];
    command.extend(flags.iter().cloned());
    command.extend([from_top(&spec_dir), from_top(&cfg), from_top(&core_out)]);
    let command = command.join(" ");
    // The model's root module shares its config's stem, as with TLC: MCSynodCluster.cfg checks
    // MCSynodCluster.tla. Without one, the spike's own root extends SynodPriest alone.
    let model_root = cfg.with_extension("tla");
    let model_root = if model_root.exists() { model_root } else { root.join("tla/PriestRoot.tla") };
    let library = Library::new(&[spec_dir.clone(), spec_dir.join("lib")]);
    let Ok(loaded) = load::load(&model_root, &cfg, &library) else { panic!("load failed") };
    let Ok(bound) = bind_model(&loaded.spec, &loaded.config) else { panic!("bind failed") };
    let spec = Arc::new(loaded.spec);
    let ev = Evaluator::new(spec.clone(), bound.constants.clone()).with_overrides(bound.overrides.clone());

    let mut consts = Vec::new();
    let mut model = Vec::new();
    for c in &spec.constants {
        let def_name = c.name.as_str();
        let id = match spec.lookup(def_name) {
            Some(RootName::Const(id)) => id,
            _ => continue,
        };
        let tla_tools_eval::ConstBinding::Value(value) = &bound.constants[id.index()] else {
            panic!("constant {def_name} is not a value")
        };
        model.push((def_name.to_owned(), value.to_string()));
        match value {
            Value::Int(i) => consts.push((upper(def_name), "i32".to_owned(), i.to_string())),
            Value::Bool(b) => consts.push((upper(def_name), "bool".to_owned(), b.to_string())),
            other => panic!("constant {def_name} = {other}"),
        }
    }

    let mut g = Gen {
        spec: &spec,
        ev,
        defs: Vec::new(),
        classified: HashMap::new(),
        domains: BTreeMap::new(),
        consts,
        fns: Vec::new(),
        sentinels: Vec::new(),
        used: std::collections::HashSet::new(),
        instances: HashMap::new(),
        int_lo: 0,
        int_hi: 0,
        field_doms: HashMap::new(),
        top: None,
    };

    // The interface of a TLA-core node: Node, Event, Step(s \in Node, e \in Event), InitNode(p).
    let node_def = g.def_id("Node");
    let node_expr = Expr::new(ExprKind::Call { def: node_def, scope: Scope::Global, args: vec![] }, Default::default());
    let node_ty = g.elem_ty(node_def, &node_expr);
    for name in ["Event", "Message", "LocalEvent", "Priest"] {
        let def = g.def_id(name);
        let e = Expr::new(ExprKind::Call { def, scope: Scope::Global, args: vec![] }, Default::default());
        let _ = g.elem_ty(def, &e);
        if name == "Priest" {
            let _ = g.domain(def, &e);
        }
    }
    let step = g.def_id("Step");
    let _ = g.instance(step, &[node_ty.clone(), Ty::Union("Event".into())]);
    let init = g.def_id("InitNode");
    let (_, init_ty) = g.instance(init, &[Ty::Int]);
    assert_eq!(init_ty, node_ty);
    let local_events = g.values_const("LocalEvent", "Event");
    let local_events = local_events.trim_end().to_owned() + "\n";
    let index = g.index_impl("Message");
    let messages = g.count("Message");
    assert!(index.contains(&format!("pub const COUNT: usize = {messages};")), "the index counts every value of Message");

    let int_ty = int_type(g.int_lo, g.int_hi);
    let widest = g.domains.values().filter(|v| v.iter().all(|x| (0..64).contains(x))).map(|v| v.len() as i64).max().unwrap_or(1);
    let (set_ty, set_bits) = set_type(widest);

    let multiple = MULTIPLE.load(std::sync::atomic::Ordering::Relaxed);
    let mut constants = Vec::new();
    for (name, ty, value) in g.consts.iter().filter(|(_, t, _)| t != "bool") {
        constants.push((name.clone(), format!("/// The model's `{name}`.\npub const {name}: {ty} = {value};\n")));
    }
    for (name, value, line) in &g.sentinels {
        constants.push((name.clone(), format!("/// From `{name}` (SynodPriest.tla:{line}).\npub const {name}: i32 = {value};\n")));
    }
    for (name, values) in &g.domains {
        let vs: Vec<String> = values.iter().map(i64::to_string).collect();
        constants.push((name.clone(), format!("/// The domain `{name}`.\npub const {name}: [i32; {}] = [{}];\n", values.len(), vs.join(", "))));
    }
    constants.push(("LOCAL_EVENT".into(), local_events));
    let aliases = vec![
        (
            "Int".to_owned(),
            format!(
                "/// An integer as a field stores it: the smallest signed type holding every value of the\n\
                 /// model's integer domains, {}..={}. Expressions compute in `i32`.\npub type Int = {int_ty};\n",
                g.int_lo, g.int_hi
            ),
        ),
        ("Set".to_owned(), format!("/// A subset of a domain of at most {set_bits} integers in `0..{set_bits}`, as a bitset.\npub type Set = {set_ty};\n")),
    ];
    let mut types = g.type_items(if multiple { "pub(crate) " } else { "" });
    types.iter_mut().find(|t| t.name == "Message").expect("Message").impls.push(("index".into(), index));
    let all_code: String = types.iter().map(|t| t.def.clone() + &t.impls.iter().map(|(_, c)| c.clone()).collect::<String>()).collect::<String>()
        + &g.fns.iter().map(|f| f.code.clone()).collect::<String>()
        + &constants.iter().map(|(_, c)| c.clone()).collect::<String>();
    // A helper may call another (bit_in calls bit): the second pass picks those up.
    let mut wanted: Vec<&str> = helpers(set_bits).iter().filter(|(n, _)| uses(&all_code, n)).map(|(n, _)| *n).collect();
    let callers: String = helpers(set_bits).iter().filter(|(n, _)| wanted.contains(n)).map(|(_, c)| c.clone()).collect();
    wanted.extend(helpers(set_bits).iter().filter(|(n, _)| uses(&callers, n)).map(|(n, _)| *n));
    let helper_items: Vec<(String, String)> =
        helpers(set_bits).into_iter().filter(|(n, _)| wanted.contains(n)).map(|(n, c)| (n.to_owned(), c)).collect();

    let head = header(&spec_dir_abs, &model, &command);
    let is_crate = core_out.is_dir();
    assert!(is_crate || !multiple, "--multiple_out_files writes a crate: name its directory");
    // A crate is written to a staging folder inside it, formatted there, and then published file
    // by file: a file whose code is unchanged keeps its header.
    let crate_dir = if is_crate {
        let name = crate_name.clone().expect("--folder_out_name=<crate name>: the folder and name of the crate");
        Some((core_out.join(&name), name))
    } else {
        None
    };
    let staging = crate_dir.as_ref().map(|(dir, _)| dir.join(".staging"));
    if let (Some((dir, name)), Some(staging)) = (&crate_dir, &staging) {
        check_generated(&dir.join("src"));
        let _ = std::fs::remove_dir_all(staging);
        std::fs::create_dir_all(staging.join("src")).expect("create the staging folder");
        let manifest = format!("{}{}", head.replace("// ", "# ").replace("//", "#"), CRATE_MANIFEST.replace("{name}", name));
        std::fs::write(staging.join("Cargo.toml"), manifest).expect("write Cargo.toml");
    }
    let core_out = staging.clone().unwrap_or(core_out);
    let core_file = if is_crate { core_out.join("src/lib.rs") } else { core_out.clone() };
    let file_head = if is_crate { format!("{LICENSE}//\n{head}") } else { head.clone() };
    if multiple {
        let layout = Layout { constants, aliases, types, fns: &g.fns, helpers: helper_items };
        for (path, content) in layout.files(&file_head) {
            let file = core_out.join("src").join(path);
            std::fs::create_dir_all(file.parent().expect("a directory")).expect("create a module directory");
            std::fs::write(&file, content).expect("write a module");
        }
    } else {
        let mut core = file_head.clone();
        core.push_str(if is_crate { CRATE_DOC } else { "//! The Synod priest: types, `step` and `init_node` from SynodPriest.tla.\n\n" });
        for (_, code) in constants.iter().filter(|(n, _)| n != "LOCAL_EVENT").chain(&aliases) {
            core.push_str(code);
            core.push('\n');
        }
        for t in &types {
            core.push_str(&t.def);
            core.push('\n');
            for (_, code) in &t.impls {
                core.push_str(code);
                core.push('\n');
            }
        }
        for f in &g.fns {
            core.push_str(&f.code);
            core.push('\n');
        }
        for (_, code) in constants.iter().filter(|(n, _)| n == "LOCAL_EVENT").chain(&helper_items) {
            core.push_str(code);
            core.push('\n');
        }
        std::fs::write(&core_file, core).expect("write the core");
    }
    // rustfmt follows the `mod` declarations from lib.rs into every module file.
    let status = std::process::Command::new("rustfmt").args(["--edition", EDITION]).arg(&core_file).status().expect("rustfmt runs");
    assert!(status.success(), "rustfmt formats the core");
    if let (Some((dir, _)), Some(staging)) = (&crate_dir, &staging) {
        publish(staging, dir);
        std::fs::remove_dir_all(staging).expect("remove the staging folder");
    }

    if let Some(value_out) = value_out {
        let mut value = head;
        value.push_str(
            "//! α: each type of the generated core to its tla-rs value.\n\
             use crate::priest::*;\nuse tla_tools_value::{Symbol, Value};\n\n\
             fn sym(name: &str) -> Symbol {\n    Symbol::intern(name)\n}\n\n\
             pub fn v_int(x: i32) -> Value {\n    Value::Int(x)\n}\n\n\
             fn v_bits(x: Set, dom: &[i32]) -> Value {\n    Value::set(dom.iter().filter(|d| (x >> **d) & 1 == 1).map(|d| v_int(*d)).collect()).expect(\"a set\")\n}\n\n",
        );
        value.push_str(&g.value_fns());
        std::fs::write(&value_out, value).expect("write α");
    }
    eprintln!("wrote {} (Int = {int_ty}, Set = {set_ty})", core_file.display());
}

/// Every file below `dir`, as paths.
fn files_below(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries {
            let path = entry.expect("a directory entry").path();
            if path.is_dir() { files.extend(files_below(&path)) } else { files.push(path) }
        }
    }
    files
}

/// Whether `text` begins with the generated-code header.
fn is_generated(text: &str) -> bool {
    text.lines().take(15).any(|l| l.contains("GENERATED CODE. DO NOT EDIT"))
}

/// Refuses to go on if a file below `dir` lacks the generated-code header: the generator never
/// replaces or deletes a file it did not write.
fn check_generated(dir: &Path) {
    for file in files_below(dir) {
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        assert!(is_generated(&text), "{} is not generated: move it out of src/ before generating", file.display());
    }
}

/// `text` split into its header (the leading comment lines, `//` in Rust and `#` in TOML) and
/// the rest, without the blank lines between them.
fn split_header(text: &str) -> (Vec<&str>, String) {
    let comment = |l: &str| l == "//" || l.starts_with("// ") || l == "#" || l.starts_with("# ");
    let header: Vec<&str> = text.lines().take_while(|l| comment(l)).collect();
    let body: Vec<&str> = text.lines().skip(header.len()).skip_while(|l| l.is_empty()).collect();
    (header, body.join("\n") + "\n")
}

/// Removes the directories below `dir` that a removal left empty, deepest first.
fn remove_empty_dirs(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            remove_empty_dirs(&path);
            // Fails, and changes nothing, unless the directory is empty.
            let _ = std::fs::remove_dir(&path);
        }
    }
}

/// The SHA-256 of `body`, in hexadecimal.
fn sha256(body: &str) -> String {
    use sha2::Digest;
    sha2::Sha256::digest(body.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

/// The hash a file's header records on its `Content:` line.
fn recorded_hash(header: &[&str]) -> Option<String> {
    header.iter().find_map(|l| l.split_once("Content:").map(|(_, h)| h.trim().trim_start_matches("sha256").trim().to_owned()))
}

/// Moves the formatted files of `staging` into `dir`. Each gets a `Content:` line with the hash
/// of everything below its header. A file in `dir` whose recorded hash and actual content both
/// equal the new hash stays as it is, header and time included; a file edited by hand no longer
/// matches its hash and is replaced. Generated files the run no longer produces are removed.
fn publish(staging: &Path, dir: &Path) {
    let mut written = std::collections::HashSet::new();
    let (mut kept, mut changed) = (0, 0);
    for file in files_below(staging) {
        let rel = file.strip_prefix(staging).expect("below the staging folder").to_path_buf();
        let text = std::fs::read_to_string(&file).expect("read a staged file");
        let (header, body) = split_header(&text);
        let hash = sha256(&body);
        let mark = if rel.extension().is_some_and(|e| e == "toml") { "#" } else { "//" };
        let dest = dir.join(&rel);
        let _ = written.insert(dest.clone());
        let old = std::fs::read_to_string(&dest).unwrap_or_default();
        let (old_header, old_body) = split_header(&old);
        if recorded_hash(&old_header).as_deref() == Some(hash.as_str()) && sha256(&old_body) == hash {
            kept += 1;
            continue;
        }
        let mut out: String = header.iter().map(|l| format!("{l}\n")).collect();
        out.push_str(&format!("{mark} Content:    sha256 {hash}\n\n{body}"));
        std::fs::create_dir_all(dest.parent().expect("a directory")).expect("create a module directory");
        std::fs::write(&dest, out).expect("write a generated file");
        changed += 1;
    }
    let mut removed = 0;
    for file in files_below(&dir.join("src")) {
        if !written.contains(&file) {
            std::fs::remove_file(&file).expect("remove a generated file the run no longer produces");
            removed += 1;
        }
    }
    remove_empty_dirs(&dir.join("src"));
    eprintln!("published {}: {changed} written, {kept} unchanged, {removed} removed", dir.display());
}

/// `fn` at the start of a line as `pub(crate) fn`: an item other modules of the crate call.
fn crate_visible(code: &str) -> String {
    code.lines().map(|l| if l.starts_with("fn ") { format!("pub(crate) {l}") } else { l.to_owned() }).collect::<Vec<_>>().join("\n") + "\n"
}

/// A module file of the multi-file layout.
struct ModFile {
    /// The module's path below the crate root; empty for lib.rs.
    path: Vec<String>,
    /// Whether the module has children, so its file is `<path>/mod.rs`.
    dir: bool,
    doc: String,
    /// The names the file defines, each with whether the crate exports it.
    names: Vec<(String, bool)>,
    code: String,
}

impl ModFile {
    fn new(path: &[&str], dir: bool, doc: &str, names: Vec<(String, bool)>, code: String) -> Self {
        Self { path: path.iter().map(|p| (*p).to_owned()).collect(), dir, doc: doc.to_owned(), names, code }
    }

    fn file(&self) -> PathBuf {
        if self.path.is_empty() {
            return PathBuf::from("lib.rs");
        }
        let joined = self.path.join("/");
        PathBuf::from(if self.dir { format!("{joined}/mod.rs") } else { format!("{joined}.rs") })
    }
}

/// The items of the generated crate, to be written one module per type and per arm of `step`.
struct Layout<'a> {
    constants: Vec<(String, String)>,
    aliases: Vec<(String, String)>,
    types: Vec<TypeItem>,
    fns: &'a [FnItem],
    helpers: Vec<(String, String)>,
}

impl Layout<'_> {
    fn modules(&self) -> Vec<ModFile> {
        let concat = |items: &[(String, String)]| items.iter().map(|(_, c)| c.clone()).collect::<Vec<_>>().join("\n");
        let mut mods = vec![
            ModFile::new(&[], true, "", Vec::new(), String::new()),
            ModFile::new(
                &["constants"],
                false,
                "The model's constants, the specification's constant operators, the domains and the local events.",
                self.constants.iter().map(|(n, _)| (n.clone(), true)).collect(),
                concat(&self.constants),
            ),
            ModFile::new(&["types"], true, "The types of the priest, one module each.", Vec::new(), String::new()),
        ];
        for (name, code) in &self.aliases {
            let module = snake(name);
            mods.push(ModFile::new(&["types", &module], false, &format!("The type `{name}`."), vec![(name.clone(), true)], code.clone()));
        }
        for t in &self.types {
            let module = snake(&t.name);
            let small = t.impls.is_empty() && t.def.lines().count() <= 25;
            mods.push(ModFile::new(&["types", &module], !small, &format!("The type `{}`.", t.name), vec![(t.name.clone(), true)], t.def.clone()));
            for (suffix, code) in &t.impls {
                let doc = match suffix.as_str() {
                    "from" => format!("The conversions into `{}`.", t.name),
                    _ => format!("The position of a `{0}` among all values of `{0}`, and its inverse.", t.name),
                };
                mods.push(ModFile::new(&["types", &module, &format!("{module}_{suffix}")], false, &doc, Vec::new(), code.clone()));
            }
        }
        let step: Vec<&FnItem> = self.fns.iter().filter(|f| f.group == Group::Step).collect();
        mods.push(ModFile::new(
            &["step"],
            true,
            "`step`: a priest's next state and outgoing message for one event, one module per event.",
            step.iter().map(|f| (f.name.clone(), f.public)).collect(),
            step.iter().map(|f| f.code.clone()).collect(),
        ));
        for f in self.fns.iter().filter(|f| f.group == Group::Arm) {
            let module = f.name.strip_prefix("step_").unwrap_or(&f.name).to_owned();
            let doc = format!("The arm of `step` for the event `{}`.", pascal_of(&module));
            mods.push(ModFile::new(&["step", &module], false, &doc, vec![(f.name.clone(), false)], crate_visible(&f.code)));
        }
        let ops: Vec<&FnItem> = self.fns.iter().filter(|f| f.group == Group::Op).collect();
        mods.push(ModFile::new(
            &["operators"],
            false,
            "The operators of SynodPriest.tla that `step` and `init_node` call.",
            ops.iter().map(|f| (f.name.clone(), f.public)).collect(),
            ops.iter().map(|f| if f.public { f.code.clone() } else { crate_visible(&f.code) }).collect::<Vec<_>>().join("\n"),
        ));
        mods.push(ModFile::new(
            &["utils"],
            false,
            "The helpers the generated code calls.",
            self.helpers.iter().map(|(n, _)| (n.clone(), false)).collect(),
            self.helpers.iter().map(|(_, c)| crate_visible(c)).collect::<Vec<_>>().join("\n"),
        ));
        mods
    }

    /// Each file's path below `src/` and its content: header, module doc, `mod` declarations,
    /// re-exports, the crate items it uses, and its code.
    fn files(&self, head: &str) -> Vec<(PathBuf, String)> {
        let mods = self.modules();
        let code_of = |m: &ModFile| m.code.lines().filter(|l| !l.trim_start().starts_with("//")).collect::<Vec<_>>().join("\n");
        // Who uses each name, by module path.
        let mut users: HashMap<String, Vec<Vec<String>>> = HashMap::new();
        for m in &mods {
            let code = code_of(m);
            for d in &mods {
                for (name, _) in &d.names {
                    if d.path != m.path && uses(&code, name) {
                        users.entry(name.clone()).or_default().push(m.path.clone());
                    }
                }
            }
        }
        // The re-exports each module makes: a name climbs to the crate root if the crate exports
        // it or a module other than its parent uses it, else it stops at its parent.
        let mut exports: HashMap<Vec<String>, Vec<(String, String, &'static str)>> = HashMap::new();
        for d in &mods {
            for (name, public) in &d.names {
                let k = d.path.len();
                let parent = d.path[..k - 1].to_vec();
                let used_elsewhere = users.get(name).is_some_and(|us| !us.is_empty());
                if !*public && !used_elsewhere {
                    continue;
                }
                let to_root = *public || users.get(name).is_some_and(|us| us.iter().any(|u| *u != parent));
                let vis = if *public { "pub" } else { "pub(crate)" };
                let from = if to_root { 1 } else { k };
                for j in from..=k {
                    exports.entry(d.path[..j - 1].to_vec()).or_default().push((d.path[j - 1].clone(), name.clone(), vis));
                }
            }
        }
        let mut out = Vec::new();
        for m in &mods {
            let mut text = head.to_owned();
            if m.path.is_empty() {
                text.push_str(CRATE_DOC);
            } else {
                text.push_str(&format!("//! {}\n\n", m.doc));
            }
            let children: Vec<&ModFile> = mods.iter().filter(|c| c.path.len() == m.path.len() + 1 && c.path.starts_with(&m.path)).collect();
            for c in &children {
                text.push_str(&format!("mod {};\n", c.path.last().expect("a child module")));
            }
            let mine = exports.get(&m.path).cloned().unwrap_or_default();
            let mut grouped: BTreeMap<(String, &str), Vec<String>> = BTreeMap::new();
            for (child, name, vis) in &mine {
                grouped.entry((child.clone(), vis)).or_default().push(name.clone());
            }
            for ((child, vis), names) in &grouped {
                text.push_str(&format!("{vis} use {child}::{{{}}};\n", names.join(", ")));
            }
            let code = code_of(m);
            let mut imports: Vec<String> = mods
                .iter()
                .filter(|d| d.path != m.path)
                .flat_map(|d| d.names.iter().map(|(n, _)| n.clone()))
                .filter(|n| uses(&code, n) && !mine.iter().any(|(_, x, _)| x == n))
                .collect();
            imports.sort();
            imports.dedup();
            if !imports.is_empty() {
                text.push_str(&format!("use crate::{{{}}};\n", imports.join(", ")));
            }
            text.push('\n');
            text.push_str(&m.code);
            out.push((m.file(), text));
        }
        out
    }
}

/// `last_vote` as `LastVote`.
fn pascal_of(snake_name: &str) -> String {
    snake_name.split('_').map(pascal).collect()
}
