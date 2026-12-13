// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod read_analyzer_except;
mod read_analyzer_values;

use std::collections::HashMap;

use tla_tools_eval::ConstBinding;
use tla_tools_resolve::{DefBody, DefId, Expr, Pattern, Scope, Spec};

use crate::types::read_set::ReadSet;
use crate::types::read_source::ReadSource;
use crate::{RecordType, TlaModel};

/// Calls nested deeper than this are not followed: `s` counts as read whole.
const MAX_DEPTH: usize = 64;

/// Past this many expressions visited, the walk stops and `s` counts as read whole.
const MAX_VISITS: usize = 1_000_000;

/// The sources of one frame's slots; a slot not listed holds [`ReadSource::Other`].
type Frame = HashMap<usize, ReadSource>;

/// A walk of an expression of `Step(s, e)` that collects the reads of `s`.
pub(crate) struct ReadAnalyzer<'a> {
    spec: &'a Spec,
    model: &'a TlaModel,
    node: &'a RecordType,
    reads: ReadSet,
    depth: usize,
    visits: usize,
}

impl<'a> ReadAnalyzer<'a> {
    /// The walk of expressions of `spec`'s `Step`, whose `s` is a record of `node`, with the
    /// definitions `model`'s configuration replaces.
    pub(crate) fn new(spec: &'a Spec, model: &'a TlaModel, node: &'a RecordType) -> Self {
        Self {
            spec,
            model,
            node,
            reads: ReadSet::default(),
            depth: 0,
            visits: 0,
        }
    }

    /// The source of `expr`, written in `Step`'s own frame, whose slot 0 is `s`. A field of `s`
    /// the value is counts as read.
    pub(crate) fn top(&mut self, expr: &Expr) -> ReadSource {
        let mut ctx = vec![Frame::from([(0, ReadSource::Node)])];
        let src = self.value(expr, &mut ctx);
        if let ReadSource::Field(_) = src {
            self.used(src);
        }
        src
    }

    /// The reads collected.
    pub(crate) fn into_reads(self) -> ReadSet {
        self.reads
    }

    /// The source in slot `slot` of the frame `hops` frames up; `s` whole is read when no such
    /// frame is known.
    fn lookup(&mut self, ctx: &[Frame], hops: usize, slot: usize) -> ReadSource {
        match ctx
            .len()
            .checked_sub(hops + 1)
            .and_then(|index| ctx.get(index))
        {
            Some(frame) => frame.get(&slot).copied().unwrap_or(ReadSource::Other),
            None => self.whole(),
        }
    }

    /// Records `s` as read whole.
    fn whole(&mut self) -> ReadSource {
        self.reads.whole = true;
        ReadSource::Other
    }

    /// Records the value of source `src` as read whole.
    fn used(&mut self, src: ReadSource) {
        match src {
            ReadSource::Node | ReadSource::Holds => self.reads.whole = true,
            ReadSource::Field(field) => {
                let _new = self.reads.fields.insert(field.as_str().to_owned());
            }
            ReadSource::Other => {}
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

    /// Binds the slots of `pattern` in the innermost frame to values of a set read whole.
    fn bind(ctx: &mut [Frame], pattern: &Pattern) {
        let slots = match pattern {
            Pattern::Names(slots) | Pattern::Tuple(slots) => slots,
        };
        Self::bind_slots(ctx, slots);
    }

    fn bind_slots(ctx: &mut [Frame], slots: &[usize]) {
        if let Some(frame) = ctx.last_mut() {
            for slot in slots {
                let _previous = frame.insert(*slot, ReadSource::Other);
            }
        }
    }

    /// The source of the call of `def` with `args` in `scope`, or of the definition or value
    /// the configuration replaces `def` with.
    fn call(
        &mut self,
        def: DefId,
        scope: &Scope,
        args: &[Expr],
        ctx: &mut Vec<Frame>,
    ) -> ReadSource {
        let sources: Vec<ReadSource> = args.iter().map(|arg| self.value(arg, ctx)).collect();
        match self.model.override_of(def) {
            None => self.enter(def, scope, sources, ctx),
            Some(ConstBinding::Def(other)) => self.enter(*other, &Scope::Global, sources, ctx),
            Some(ConstBinding::Value(_)) => ReadSource::Other,
            Some(ConstBinding::Table(_)) => self.consumed(sources),
        }
    }

    /// The source of the body of `def` with its parameters bound to `sources`, in the frames
    /// `scope` names. A standard definition reads its arguments whole; a call through an
    /// instance, or nested past [`MAX_DEPTH`], reads `s` whole.
    fn enter(
        &mut self,
        def: DefId,
        scope: &Scope,
        sources: Vec<ReadSource>,
        ctx: &[Frame],
    ) -> ReadSource {
        if self.model.module().is_standard(def) {
            return self.consumed(sources);
        }
        let mut callee: Vec<Frame> = match scope {
            Scope::Global => Vec::new(),
            Scope::Up(hops) if *hops < ctx.len() => ctx[..ctx.len() - hops].to_vec(),
            Scope::Up(_) | Scope::Instance { .. } => return self.whole(),
        };
        if self.depth >= MAX_DEPTH {
            return self.whole();
        }
        self.depth += 1;
        let src = match &self.spec.def(def).body {
            DefBody::Expr(body) => {
                callee.push(sources.into_iter().enumerate().collect());
                self.value(body, &mut callee)
            }
            DefBody::Function { bounds, body } => {
                sources.into_iter().for_each(|src| self.used(src));
                callee.push(Frame::new());
                self.bounds(bounds, body, &mut callee)
            }
        };
        self.depth -= 1;
        src
    }

    /// Reads `sources` whole; the value carries nothing more of `s`.
    fn consumed(&mut self, sources: Vec<ReadSource>) -> ReadSource {
        sources.into_iter().for_each(|src| self.used(src));
        ReadSource::Other
    }

    /// The source of a value that is `left` or `right`: their common source, or else neither,
    /// both then read whole.
    fn merge(&mut self, left: ReadSource, right: ReadSource) -> ReadSource {
        if left == right {
            return left;
        }
        self.used(left);
        self.used(right);
        ReadSource::Other
    }
}
