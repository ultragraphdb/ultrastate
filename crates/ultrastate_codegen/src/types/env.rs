// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::HashMap;

use tla_tools_resolve::{Local, ModuleId};

use crate::types::frame::Frame;
use crate::{GenError, RustType};

/// The locals in scope where the printer stands: a chain of frames as the resolved tree counts
/// them, the module whose text the expressions come from, and the locals a `match` has bound to
/// one variant of their union.
pub(crate) struct Env {
    /// The frames, the first the definition's own.
    pub frames: Vec<Frame>,
    /// The current frame.
    pub cur: usize,
    /// The module of the definition being printed.
    pub module: ModuleId,
    /// A local matched as one variant of its union: its name to the union and tag.
    pub variant: HashMap<String, (String, String)>,
}

impl Env {
    /// One empty frame, for a definition of `module`.
    pub(crate) fn new(module: ModuleId) -> Self {
        Self {
            frames: vec![Frame {
                parent: None,
                slots: HashMap::new(),
            }],
            cur: 0,
            module,
            variant: HashMap::new(),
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
        }
    }

    /// Enters a new frame whose parent is `parent`, and returns the frame it left.
    pub(crate) fn push(&mut self, parent: Option<usize>) -> usize {
        let saved = self.cur;
        self.frames.push(Frame {
            parent,
            slots: HashMap::new(),
        });
        self.cur = self.frames.len() - 1;
        saved
    }
}
