// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::{HashMap, HashSet};

use tla_tools_resolve::DefId;

use super::{Checkpoint, Printer};
use crate::RustType;
use crate::types::env::Env;
use crate::types::let_closure::LetClosure;
use crate::types::top_case::TopCase;

/// The scope state of an [`Env`]: the current frame, the matched variants and their fields, and
/// the `LET` definitions bound to a local and to a closure.
type EnvState = (
    usize,
    HashMap<String, (String, String)>,
    HashMap<(String, String), String>,
    HashMap<DefId, (usize, String, RustType)>,
    HashMap<DefId, LetClosure>,
);

/// What an attempt that is abandoned restores: the printed items, the names taken, the
/// top-level `CASE`, and the scope state.
pub(crate) type Snapshot = (Checkpoint, HashSet<String>, Option<TopCase>, EnvState);

impl Printer<'_> {
    /// The state [`Printer::restore`] returns to.
    pub(crate) fn snapshot(&self, env: &Env) -> Snapshot {
        (
            self.checkpoint(),
            self.used.clone(),
            self.top.clone(),
            (
                env.cur,
                env.variant.clone(),
                env.fields.clone(),
                env.lets.clone(),
                env.closures.clone(),
            ),
        )
    }

    /// Drops what was printed and the names taken since `saved`, and restores its scope.
    pub(crate) fn restore(&mut self, saved: &Snapshot, env: &mut Env) {
        let (checkpoint, used, top, (cur, variant, fields, lets, closures)) = saved.clone();
        self.rollback(checkpoint);
        (self.used, self.top) = (used, top);
        (env.cur, env.variant, env.fields) = (cur, variant, fields);
        (env.lets, env.closures) = (lets, closures);
    }
}
