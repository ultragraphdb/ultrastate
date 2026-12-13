// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::HashMap;

use tla_tools_resolve::{Def, DefBody, DefId, ModuleId, Spec};

use crate::utils::trivia::{keyword_at, skip_trivia};

/// The definitions of each `LET`, by where its `IN` body starts.
///
/// The resolved tree has no `LET` node: `LET q == e IN body` is `body`, and `q` a definition of
/// its own. The `IN` body of a `LET` is the expression that starts after the `IN` that follows
/// its last definition, past white space, comments and opening parentheses; an `IN` body that is
/// itself a `LET` starts where that `LET`'s `IN` body starts. The definitions of one `LET` are
/// separated by white space, comments and the closing parentheses of their bodies alone.
pub(crate) struct LetGroups {
    /// The definitions of each `LET`, in the order written.
    groups: Vec<Vec<DefId>>,
    /// The `LET`s whose `IN` body may start at a byte offset of a module, outermost first.
    starts: HashMap<(ModuleId, u32), Vec<usize>>,
}

impl LetGroups {
    /// The `LET`s of `spec`.
    pub(crate) fn new(spec: &Spec) -> Self {
        // Each LET definition by the offset of the token after its body.
        let mut follows: HashMap<(ModuleId, usize), DefId> = HashMap::new();
        let mut lets = Vec::new();
        for (id, def) in (0_u32..).map(DefId).zip(&spec.defs) {
            if is_let(def) {
                let after = skip_trivia(source(spec, def.module), end(def), b")");
                let _previous = follows.insert((def.module, after), id);
                lets.push((id, after));
            }
        }
        let mut groups = Vec::new();
        // Per LET: its module, the offset of its first definition, and the offset after `IN`.
        let mut spots = Vec::new();
        for (id, after) in lets {
            let module = spec.def(id).module;
            if !keyword_at(source(spec, module), after, "IN") {
                continue;
            }
            let mut group = vec![id];
            let mut first = start(spec.def(id));
            while let Some(previous) = follows.get(&(module, first)) {
                group.push(*previous);
                first = start(spec.def(*previous));
            }
            group.reverse();
            groups.push(group);
            spots.push((module, first, after + "IN".len()));
        }
        let by_first: HashMap<(ModuleId, usize), usize> = spots
            .iter()
            .zip(0..)
            .map(|((module, first, _), g)| ((*module, *first), g))
            .collect();
        let mut starts: HashMap<(ModuleId, u32), Vec<usize>> = HashMap::new();
        for ((module, _, after_in), g) in spots.iter().zip(0..) {
            let inner = |first: usize| {
                let found = by_first.get(&(*module, first))?;
                spots.get(*found).map(|(_, _, body)| *body)
            };
            for at in body_starts(source(spec, *module), *after_in, inner) {
                starts.entry((*module, at)).or_default().push(g);
            }
        }
        for list in starts.values_mut() {
            list.sort_by_key(|g| spots.get(*g).map(|(_, first, _)| *first));
        }
        Self { groups, starts }
    }

    /// The `LET`s whose `IN` body may start at byte `offset` of `module`, outermost first.
    pub(crate) fn at(&self, module: ModuleId, offset: u32) -> &[usize] {
        self.starts
            .get(&(module, offset))
            .map_or(&[], |list| list.as_slice())
    }

    /// The definitions of the `LET` `group`, in the order written.
    pub(crate) fn group(&self, group: usize) -> &[DefId] {
        self.groups.get(group).map_or(&[], |defs| defs.as_slice())
    }
}

/// Whether `def` is a definition of a `LET`: nested, and neither a `LAMBDA` nor part of an
/// `INSTANCE`.
fn is_let(def: &Def) -> bool {
    def.depth > 0 && !def.is_instantiated && !def.is_part && def.name.as_str() != "LAMBDA"
}

/// The text of `module`.
fn source(spec: &Spec, module: ModuleId) -> &str {
    spec.modules
        .get(module.index())
        .map(|m| &*m.source)
        .unwrap_or_default()
}

/// The offset of `def`'s name.
fn start(def: &Def) -> usize {
    usize::try_from(def.span.start).unwrap_or(usize::MAX)
}

/// The offset after `def`'s body.
fn end(def: &Def) -> usize {
    let span = match &def.body {
        DefBody::Expr(body) | DefBody::Function { body, .. } => body.span,
    };
    usize::try_from(span.end).unwrap_or(usize::MAX)
}

/// The offsets in `source` where the `IN` body that follows offset `at` may start: past white
/// space and comments, and past each opening parenthesis in turn. A `LET` there, whose first
/// definition starts at an offset `inner` maps to the offset after its own `IN`, starts no
/// expression: its `IN` body does.
fn body_starts(source: &str, at: usize, inner: impl Fn(usize) -> Option<usize>) -> Vec<u32> {
    let mut out = Vec::new();
    let mut p = at;
    loop {
        p = skip_trivia(source, p, b"");
        if keyword_at(source, p, "LET") {
            match inner(skip_trivia(source, p + "LET".len(), b"")) {
                Some(body) => {
                    p = body;
                    continue;
                }
                None => break,
            }
        }
        out.push(u32::try_from(p).unwrap_or(u32::MAX));
        if source.as_bytes().get(p) != Some(&b'(') {
            break;
        }
        p += 1;
    }
    out
}

#[cfg(test)]
#[path = "../../../tests/types/let_groups/let_groups_tests.rs"]
mod let_groups_tests;
