// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The action indices of the path to a state on the frontier, kept as a
//! chain shared with the paths it extends.

use std::sync::Arc;

/// The action indices of a path: the index of the initial state, then of
/// each action. Each extension shares the path it extends, so a frontier of
/// `n` states holds `O(n)` indices, not `O(n × depth)`.
#[derive(Clone)]
pub(crate) struct Trail(Arc<Link>);

struct Link {
    index: usize,
    len: usize,
    parent: Option<Arc<Link>>,
}

impl Trail {
    /// The path of the initial state `index`.
    pub(crate) fn root(index: usize) -> Self {
        Self(Arc::new(Link {
            index,
            len: 1,
            parent: None,
        }))
    }

    /// This path extended by the action `index`.
    pub(crate) fn child(&self, index: usize) -> Self {
        Self(Arc::new(Link {
            index,
            len: self.0.len + 1,
            parent: Some(Arc::clone(&self.0)),
        }))
    }

    /// The indices, the initial state's first.
    pub(crate) fn indices(&self) -> Vec<usize> {
        let mut indices = vec![0; self.0.len];
        let mut link = Some(&self.0);
        let mut at = self.0.len;
        while let Some(current) = link {
            at -= 1;
            indices[at] = current.index;
            link = current.parent.as_ref();
        }
        indices
    }
}

impl Drop for Link {
    /// Unlinks the chain one link at a time: dropping a long chain
    /// recursively would overflow the stack.
    fn drop(&mut self) {
        let mut next = self.parent.take();
        while let Some(link) = next {
            match Arc::try_unwrap(link) {
                Ok(mut owned) => next = owned.parent.take(),
                Err(_) => break,
            }
        }
    }
}
