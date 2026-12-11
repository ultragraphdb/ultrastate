// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The state of an ordered reliable link.

use crate::{HashableHashMap, Id, OrlStorage, Sequencer};

/// The state of an [`OrlActor`](crate::OrlActor): the next sequence number
/// to send, the messages sent and not acknowledged, the last sequence
/// number delivered from each peer, and the wrapped actor's state and
/// storage.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct OrlState<Msg, State, Storage> {
    pub(crate) next_send_seq: Sequencer,
    pub(crate) msgs_pending_ack: HashableHashMap<Sequencer, (Id, Msg)>,
    pub(crate) last_delivered_seqs: HashableHashMap<Id, Sequencer>,
    pub(crate) wrapped_state: State,
    pub(crate) wrapped_storage: Option<Storage>,
}

impl<Msg: Clone, State, Storage: Clone> OrlState<Msg, State, Storage> {
    /// The wrapped actor's state.
    pub fn wrapped_state(&self) -> &State {
        &self.wrapped_state
    }

    /// The storage that makes the link survive a crash.
    pub(crate) fn storage(&self) -> OrlStorage<Msg, Storage> {
        OrlStorage {
            next_send_seq: self.next_send_seq,
            msgs_pending_ack: self.msgs_pending_ack.clone(),
            last_delivered_seqs: self.last_delivered_seqs.clone(),
            wrapped_storage: self.wrapped_storage.clone(),
        }
    }
}
