// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::rc::Rc;

use tla_tools_resolve::{DefId, Local};

use super::Value;

/// The values of the parameters and bound variables of the definition being read, and of those
/// around it.
#[derive(Clone, Debug)]
pub(crate) struct Frame(Rc<Inner>);

#[derive(Clone, Debug)]
struct Inner {
    def: DefId,
    slots: Vec<Option<Value>>,
    parent: Option<Frame>,
}

impl Frame {
    /// The frame of `def` with `values` for its parameters.
    pub(crate) fn new(def: DefId, size: usize, values: Vec<Value>, parent: Option<Self>) -> Self {
        let mut slots: Vec<Option<Value>> = values.into_iter().map(Some).collect();
        slots.resize(size.max(slots.len()), None);
        Self(Rc::new(Inner { def, slots, parent }))
    }

    /// The definition whose text is read.
    pub(crate) fn def(&self) -> DefId {
        self.0.def
    }

    /// This frame with `value` in `slot`.
    pub(crate) fn with(&self, slot: usize, value: Value) -> Self {
        let mut inner = (*self.0).clone();
        if slot >= inner.slots.len() {
            inner.slots.resize(slot + 1, None);
        }
        inner.slots[slot] = Some(value);
        Self(Rc::new(inner))
    }

    /// This frame with `value` in `slot` of the frame `hops` frames up.
    pub(crate) fn with_up(&self, hops: usize, slot: usize, value: Value) -> Self {
        if hops == 0 {
            return self.with(slot, value);
        }
        let mut inner = (*self.0).clone();
        inner.parent = inner
            .parent
            .map(|parent| parent.with_up(hops - 1, slot, value));
        Self(Rc::new(inner))
    }

    /// The frame `hops` frames up.
    pub(crate) fn up(&self, hops: usize) -> Option<Self> {
        if hops == 0 {
            return Some(self.clone());
        }
        self.0.parent.as_ref()?.up(hops - 1)
    }

    /// The value of the variable `local`.
    pub(crate) fn get(&self, local: Local) -> Option<Value> {
        self.up(local.hops)?.0.slots.get(local.slot)?.clone()
    }
}
