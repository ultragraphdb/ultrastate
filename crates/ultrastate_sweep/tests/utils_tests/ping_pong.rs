// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! Two actors that play ping-pong.

use std::borrow::Cow;
use ultrastate_sweep::{Actor, ActorModel, Expectation, Id, Out};

/// An actor that counts the pings and pongs it handled, and answers the
/// one that matches its count.
pub struct PingPongActor {
    pub serve_to: Option<Id>,
}

#[derive(Eq, Ord, PartialEq, PartialOrd, Clone, Debug, Hash)]
pub enum PingPongMsg {
    Ping(u32),
    Pong(u32),
}

impl Actor for PingPongActor {
    type Msg = PingPongMsg;
    type State = u32;
    type Timer = ();
    type Random = ();
    type Storage = ();

    fn on_start(
        &self,
        _id: Id,
        _storage: &Option<Self::Storage>,
        o: &mut Out<Self>,
    ) -> Self::State {
        if let Some(id) = self.serve_to {
            o.send(id, PingPongMsg::Ping(0));
        }
        0
    }

    fn on_msg(
        &self,
        _id: Id,
        state: &mut Cow<'_, Self::State>,
        src: Id,
        msg: Self::Msg,
        o: &mut Out<Self>,
    ) {
        match msg {
            PingPongMsg::Pong(value) if **state == value => {
                o.send(src, PingPongMsg::Ping(value + 1));
                *state.to_mut() += 1;
            }
            PingPongMsg::Ping(value) if **state == value => {
                o.send(src, PingPongMsg::Pong(value));
                *state.to_mut() += 1;
            }
            PingPongMsg::Ping(_) | PingPongMsg::Pong(_) => {}
        }
    }
}

pub struct PingPongCfg {
    pub maintains_history: bool,
    pub max_nat: u32,
}

/// The messages received and sent.
pub type PingPongHistory = (u32, u32);

impl PingPongCfg {
    pub fn into_model(self) -> ActorModel<PingPongActor, PingPongCfg, PingPongHistory> {
        ActorModel::new(self, (0, 0))
            .actor(PingPongActor {
                serve_to: Some(1.into()),
            })
            .actor(PingPongActor { serve_to: None })
            .record_msg_in(|cfg, history, _| {
                let (msg_in_count, msg_out_count) = *history;
                cfg.maintains_history
                    .then_some((msg_in_count + 1, msg_out_count))
            })
            .record_msg_out(|cfg, history, _| {
                let (msg_in_count, msg_out_count) = *history;
                cfg.maintains_history
                    .then_some((msg_in_count, msg_out_count + 1))
            })
            .within_boundary(|cfg, state| {
                state
                    .actor_states()
                    .iter()
                    .all(|count| **count <= cfg.max_nat)
            })
            .property(Expectation::Always, "delta within 1", |_, state| {
                let max = state.actor_states().iter().max().unwrap();
                let min = state.actor_states().iter().min().unwrap();
                **max - **min <= 1
            })
            .property(Expectation::Sometimes, "can reach max", |model, state| {
                state
                    .actor_states()
                    .iter()
                    .any(|count| **count == model.cfg().max_nat)
            })
            .property(Expectation::Eventually, "must reach max", |model, state| {
                state
                    .actor_states()
                    .iter()
                    .any(|count| **count == model.cfg().max_nat)
            })
            .property(
                Expectation::Eventually,
                "must exceed max",
                |model, state| {
                    // Falsifiable: the boundary stops the counts at the max.
                    state
                        .actor_states()
                        .iter()
                        .any(|count| **count == model.cfg().max_nat + 1)
                },
            )
            .property(Expectation::Always, "#in <= #out", |_, state| {
                let (msg_in_count, msg_out_count) = *state.history();
                msg_in_count <= msg_out_count
            })
            .property(Expectation::Eventually, "#out <= #in + 1", |_, state| {
                let (msg_in_count, msg_out_count) = *state.history();
                msg_out_count <= msg_in_count + 1
            })
    }
}
