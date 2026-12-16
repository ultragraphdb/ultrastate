// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::HashMap;

use tla_tools_resolve::{DefId, Local, ModuleId};

use crate::types::frame::Frame;
use crate::types::let_closure::LetClosure;
use crate::{GenError, IntRange, RustType};

/// The locals in scope where the printer stands: a chain of frames as the resolved tree counts
/// them, the module whose text the expressions come from, the locals a `match` has bound to
/// one variant of their union with the locals bound to their fields, the `LET` definitions
/// bound to a local or a closure, and the state variables an expression of a cluster reads.
pub(crate) struct Env {
    /// The frames, the first the definition's own.
    pub frames: Vec<Frame>,
    /// The current frame.
    pub cur: usize,
    /// The module of the definition being printed.
    pub module: ModuleId,
    /// A local matched as one variant of its union: its name to the union and tag.
    pub variant: HashMap<String, (String, String)>,
    /// A field of a local matched as one variant: the local and field to the local the `match`
    /// binds the field to.
    pub fields: HashMap<(String, String), String>,
    /// A `LET` definition computed once: the frame it was defined in, the local and its type.
    pub lets: HashMap<DefId, (usize, String, RustType)>,
    /// A `LET` definition with parameters printed as a closure.
    pub closures: HashMap<DefId, LetClosure>,
    /// A state variable, by its index: the code that reads it and its type.
    pub vars: HashMap<usize, (String, RustType)>,
}

impl Env {
    /// One empty frame, for a definition of `module`.
    pub(crate) fn new(module: ModuleId) -> Self {
        Self {
            frames: vec![Frame {
                parent: None,
                slots: HashMap::new(),
                tuples: HashMap::new(),
            }],
            cur: 0,
            module,
            variant: HashMap::new(),
            fields: HashMap::new(),
            lets: HashMap::new(),
            closures: HashMap::new(),
            vars: HashMap::new(),
        }
    }

    /// The frame `hops` frames up from the current one.
    pub(crate) fn ancestor(&self, hops: usize) -> Result<usize, GenError> {
        let mut at = self.cur;
        for _ in 0..hops {
            at = self
                .frames
                .get(at)
                .and_then(|frame| frame.parent)
                .ok_or_else(|| GenError::Internal(format!("no frame {hops} up")))?;
        }
        Ok(at)
    }

    /// The Rust name and type of `local`.
    pub(crate) fn local(&self, local: &Local) -> Result<(String, RustType), GenError> {
        let frame = self.ancestor(local.hops)?;
        self.frames
            .get(frame)
            .and_then(|f| f.slots.get(&local.slot))
            .cloned()
            .ok_or_else(|| GenError::Internal(format!("the unbound local {local:?}")))
    }

    /// Binds slot `slot` of the current frame to `name` of type `ty`.
    pub(crate) fn bind(&mut self, slot: usize, name: String, ty: RustType) {
        if let Some(frame) = self.frames.get_mut(self.cur) {
            let _previous = frame.slots.insert(slot, (name, ty));
            let _tuple = frame.tuples.remove(&slot);
        }
    }

    /// Binds slot `slot` of the current frame to `name`, a tuple whose items lie in `ranges`.
    pub(crate) fn bind_tuple(&mut self, slot: usize, name: String, ranges: Vec<IntRange>) {
        if let Some(frame) = self.frames.get_mut(self.cur) {
            let _previous = frame.tuples.insert(slot, (name, ranges));
            let _single = frame.slots.remove(&slot);
        }
    }

    /// The Rust name of `local` and the ranges of its items, when it is bound to a tuple.
    pub(crate) fn tuple(&self, local: &Local) -> Option<&(String, Vec<IntRange>)> {
        let frame = self.ancestor(local.hops).ok()?;
        self.frames.get(frame)?.tuples.get(&local.slot)
    }

    /// Binds the `LET` definition `def` of frame `frame` to the local `name` of type `ty`.
    pub(crate) fn bind_let(&mut self, (def, frame): (DefId, usize), name: String, ty: RustType) {
        let _previous = self.lets.insert(def, (frame, name, ty));
    }

    /// The `LET` definitions a local or a closure holds.
    pub(crate) fn held(&self) -> Vec<DefId> {
        self.lets
            .keys()
            .chain(self.closures.keys())
            .copied()
            .collect()
    }

    /// The local and type bound to the `LET` definition `def` of frame `frame`.
    pub(crate) fn bound_let(&self, def: DefId, frame: usize) -> Option<(String, RustType)> {
        self.lets
            .get(&def)
            .filter(|(at, _, _)| *at == frame)
            .map(|(_, name, ty)| (name.clone(), ty.clone()))
    }

    /// Binds the `LET` definition `def` to `closure`.
    pub(crate) fn bind_closure(&mut self, def: DefId, closure: LetClosure) {
        let _previous = self.closures.insert(def, closure);
    }

    /// The closure of the `LET` definition `def` of frame `frame`.
    pub(crate) fn closure(&self, def: DefId, frame: usize) -> Option<LetClosure> {
        self.closures
            .get(&def)
            .filter(|c| c.frame == frame)
            .cloned()
    }

    /// Enters a new frame whose parent is `parent`, and returns the frame it left.
    pub(crate) fn push(&mut self, parent: Option<usize>) -> usize {
        let saved = self.cur;
        self.frames.push(Frame {
            parent,
            slots: HashMap::new(),
            tuples: HashMap::new(),
        });
        self.cur = self.frames.len() - 1;
        saved
    }
}
