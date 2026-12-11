// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! Actors that ping their peers on timers: an even timer pings the peers
//! of even index, an odd timer those of odd index, and a third timer does
//! nothing but set itself again. Each ping is answered by a pong.
//!
//! The counts of pings sent and pongs received grow without end, so a check
//! ends at its depth bound, and says so.

use std::borrow::Cow;
use ultrastate_sweep::{
    model_peers, model_timeout, Actor, ActorModel, Expectation, Id, Model, Network, Out,
    WriteReporter,
};

/// The threads to check on: as many as the machine runs at once.
fn thread_count() -> usize {
    std::thread::available_parallelism().map_or(1, std::num::NonZero::get)
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, PartialOrd, Ord)]
pub(crate) enum PingerMsg {
    Ping,
    Pong,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, PartialOrd, Ord)]
pub(crate) enum PingerTimer {
    Even,
    Odd,
    NoOp,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(crate) struct PingerState {
    pub(crate) sent: usize,
    pub(crate) received: usize,
}

#[derive(Clone)]
pub(crate) struct PingerActor {
    peer_ids: Vec<Id>,
    /// The deliberate bug of [`PingerModelCfg::forgets_the_no_op`].
    forgets_the_no_op: bool,
}

impl PingerActor {
    /// Pings each peer whose index has the parity `even`.
    fn ping(&self, even: bool, state: &mut Cow<'_, PingerState>, o: &mut Out<Self>) {
        for &dst in &self.peer_ids {
            if (usize::from(dst) % 2 == 0) == even {
                state.to_mut().sent += 1;
                o.send(dst, PingerMsg::Ping);
            }
        }
    }
}

impl Actor for PingerActor {
    type Msg = PingerMsg;
    type State = PingerState;
    type Timer = PingerTimer;
    type Random = ();
    type Storage = ();

    fn on_start(
        &self,
        _id: Id,
        _storage: &Option<Self::Storage>,
        o: &mut Out<Self>,
    ) -> Self::State {
        o.set_timer(PingerTimer::Even, model_timeout());
        o.set_timer(PingerTimer::Odd, model_timeout());
        o.set_timer(PingerTimer::NoOp, model_timeout());
        PingerState {
            sent: 0,
            received: 0,
        }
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
            PingerMsg::Ping => o.send(src, PingerMsg::Pong),
            PingerMsg::Pong => state.to_mut().received += 1,
        }
    }

    fn on_timeout(
        &self,
        _id: Id,
        state: &mut Cow<'_, Self::State>,
        timer: &Self::Timer,
        o: &mut Out<Self>,
    ) {
        if !(self.forgets_the_no_op && *timer == PingerTimer::NoOp) {
            o.set_timer(timer.clone(), model_timeout());
        }
        match timer {
            PingerTimer::Even => self.ping(true, state, o),
            PingerTimer::Odd => self.ping(false, state, o),
            PingerTimer::NoOp => {}
        }
    }
}

#[derive(Clone)]
pub(crate) struct PingerModelCfg {
    pub(crate) server_count: usize,
    pub(crate) network: Network<PingerMsg>,
    /// A deliberate bug, which the tests switch on for the checker to find:
    /// the no-op timer, once it fires, is not set again.
    pub(crate) forgets_the_no_op: bool,
}

impl PingerModelCfg {
    pub(crate) fn into_model(self) -> ActorModel<PingerActor, Self, ()> {
        ActorModel::new(self.clone(), ())
            .actors((0..self.server_count).map(|i| PingerActor {
                peer_ids: model_peers(i, self.server_count),
                forgets_the_no_op: self.forgets_the_no_op,
            }))
            .init_network(self.network)
            .property(Expectation::Always, "true", |_, _| true)
            .property(Expectation::Always, "every timer stays set", |_, state| {
                state
                    .timers_set()
                    .iter()
                    .all(|timers| timers.iter().count() == 3)
            })
    }
}

/// Runs the subcommand of `args`: `check [DEPTH] [NETWORK]`.
pub(crate) fn run(args: &[String]) {
    let depth = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(8);
    let network = args
        .get(2)
        .and_then(|a| a.parse().ok())
        .unwrap_or_else(|| Network::new_unordered_nonduplicating([]));
    match args.first().map(String::as_str) {
        Some("check") => {
            println!("Model checking Pingers to depth {depth}.");
            let _checker = PingerModelCfg {
                server_count: 3,
                network,
                forgets_the_no_op: false,
            }
            .into_model()
            .checker()
            .threads(thread_count())
            .max_depth(depth)
            .spawn_dfs()
            .report(&mut WriteReporter::new(&mut std::io::stdout()));
        }
        _ => {
            println!("USAGE:");
            println!("  ./timers check [DEPTH] [NETWORK]");
            println!("NETWORK: {}", Network::<PingerMsg>::names().join(" | "));
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    run(&args);
}
