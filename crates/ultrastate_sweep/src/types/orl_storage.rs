// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! What an ordered reliable link saves to survive a crash.

use crate::{HashableHashMap, Id, Sequencer};

/// What an [`OrlActor`](crate::OrlActor) saves: its sequence numbers, the
/// messages not acknowledged, and the wrapped actor's storage.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct OrlStorage<Msg, Storage> {
    pub(crate) next_send_seq: Sequencer,
    pub(crate) msgs_pending_ack: HashableHashMap<Sequencer, (Id, Msg)>,
    pub(crate) last_delivered_seqs: HashableHashMap<Id, Sequencer>,
    pub(crate) wrapped_storage: Option<Storage>,
}

impl<Msg, Storage> OrlStorage<Msg, Storage> {
    /// The wrapped actor's storage, if saved.
    pub fn wrapped_storage(&self) -> Option<&Storage> {
        self.wrapped_storage.as_ref()
    }
}
