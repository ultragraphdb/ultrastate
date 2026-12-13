// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod read_set_kinds;

use std::collections::{BTreeSet, HashMap};

use tla_tools_resolve::{DefBody, DefId, Expr, Pattern, Scope, Spec};
use tla_tools_value::Symbol;

/// Calls deeper than this are not followed: their arguments count as read whole.
const MAX_DEPTH: usize = 64;

/// What an expression's value is, as far as the reads of `Step`'s `s` go.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Src {
    /// `s`, whole or with some fields replaced by `EXCEPT`.
    S,
    /// A field of `s`.
    Field(Symbol),
    /// Anything else.
    Other,
}

/// The sources of one frame's slots; a slot not listed holds [`Src::Other`].
type Frame = HashMap<usize, Src>;

/// The fields of `Step`'s `s` an expression of `Step` reads.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ReadSet {
    /// The fields read, by name.
    pub fields: BTreeSet<String>,
    /// Whether `s` is read whole, so that every field counts as read.
    pub whole: bool,
    /// Whether the expression's value is `s` itself, passed through.
    pub passes: bool,
}

impl ReadSet {
    /// The fields of `s` that `expr`, written in the body of `Step(s, e)`, reads, following
    /// operator calls into their bodies. `s` passed whole to an operator, kept by `EXCEPT` or
    /// placed in the result is no read.
    pub(crate) fn of(spec: &Spec, expr: &Expr) -> Self {
        let mut analyzer = Analyzer {
            spec,
            reads: Self::default(),
            depth: 0,
        };
        let mut ctx = vec![Frame::from([(0, Src::S)])];
        let src = analyzer.value(expr, &mut ctx);
        analyzer.reads.passes = src == Src::S;
        analyzer.reads
    }

    /// The positions among `names`, a record's field names in order, of the fields read: every
    /// position when `s` is read whole.
    pub(crate) fn support<'n>(&self, names: impl Iterator<Item = &'n str>) -> Vec<usize> {
        names
            .enumerate()
            .filter(|(_, name)| self.whole || self.fields.contains(*name))
            .map(|(position, _)| position)
            .collect()
    }

    /// The union of `self` and `other`, which pass through only if both do.
    pub(crate) fn union(mut self, other: Self) -> Self {
        self.fields.extend(other.fields);
        self.whole |= other.whole;
        self.passes &= other.passes;
        self
    }
}

/// A walk of `Step`'s tree that collects the reads of `s`.
struct Analyzer<'s> {
    spec: &'s Spec,
    reads: ReadSet,
    depth: usize,
}

impl Analyzer<'_> {
    /// The source in slot `slot` of the frame `hops` frames up.
    fn lookup(ctx: &[Frame], hops: usize, slot: usize) -> Src {
        ctx.len()
            .checked_sub(hops + 1)
            .and_then(|index| ctx.get(index))
            .and_then(|frame| frame.get(&slot).copied())
            .unwrap_or(Src::Other)
    }

    /// Records `src` as read whole.
    fn used(&mut self, src: Src) {
        match src {
            Src::S => self.reads.whole = true,
            Src::Field(field) => {
                let _new = self.reads.fields.insert(field.as_str().to_owned());
            }
            Src::Other => {}
        }
    }

    /// Records the value of `expr` as read whole.
    fn read(&mut self, expr: &Expr, ctx: &mut Vec<Frame>) {
        let src = self.value(expr, ctx);
        self.used(src);
    }

    fn read_all(&mut self, exprs: &[Expr], ctx: &mut Vec<Frame>) {
        for expr in exprs {
            self.read(expr, ctx);
        }
    }

    /// Binds the slots of `pattern` in the innermost frame to values that are not `s`.
    fn bind(ctx: &mut [Frame], pattern: &Pattern) {
        let slots = match pattern {
            Pattern::Names(slots) | Pattern::Tuple(slots) => slots,
        };
        Self::bind_slots(ctx, slots);
    }

    fn bind_slots(ctx: &mut [Frame], slots: &[usize]) {
        if let Some(frame) = ctx.last_mut() {
            for slot in slots {
                let _previous = frame.insert(*slot, Src::Other);
            }
        }
    }

    /// The source of the call of `def` with `args` in `scope`: the source of its body, with its
    /// parameters bound to the sources of the arguments. A standard operator, a function
    /// definition, a call through an instance and a call nested too deep read their arguments
    /// whole.
    fn call(&mut self, def: DefId, scope: &Scope, args: &[Expr], ctx: &mut Vec<Frame>) -> Src {
        let sources: Vec<Src> = args.iter().map(|arg| self.value(arg, ctx)).collect();
        let info = self.spec.def(def);
        let body = match &info.body {
            DefBody::Expr(body) if !is_standard(self.spec, def) && self.depth < MAX_DEPTH => body,
            DefBody::Expr(_) | DefBody::Function { .. } => {
                sources.into_iter().for_each(|src| self.used(src));
                return Src::Other;
            }
        };
        let mut callee: Vec<Frame> = match scope {
            Scope::Global => Vec::new(),
            Scope::Up(hops) => ctx[..ctx.len().saturating_sub(*hops)].to_vec(),
            Scope::Instance { .. } => {
                sources.into_iter().for_each(|src| self.used(src));
                self.reads.whole = true;
                return Src::Other;
            }
        };
        callee.push(sources.into_iter().enumerate().collect());
        self.depth += 1;
        let src = self.value(body, &mut callee);
        self.depth -= 1;
        src
    }

    /// The source of a value that is `left` or `right`: their common source, or neither, both
    /// then read whole.
    fn merge(&mut self, left: Src, right: Src) -> Src {
        if left == right {
            return left;
        }
        self.used(left);
        self.used(right);
        Src::Other
    }
}

/// Whether `def` is a definition of one of `tla-rs`'s standard modules.
pub(crate) fn is_standard(spec: &Spec, def: DefId) -> bool {
    spec.modules
        .get(spec.def(def).module.index())
        .is_some_and(|module| module.is_standard)
}
