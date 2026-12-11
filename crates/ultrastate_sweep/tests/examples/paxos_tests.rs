// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The Single Decree Paxos example: linearizable, a value chosen, the same
//! states breadth and depth first; and its command line.

#[path = "../../examples/paxos.rs"]
#[expect(dead_code, reason = "the example's entry point runs as a binary")]
mod paxos;

use paxos::{PaxosModelCfg, PaxosMsg::*};
use ultrastate_sweep::{ActorModelAction::Deliver, Model, Network, RegisterMsg::*};

fn model() -> paxos::PaxosModel {
    PaxosModelCfg {
        client_count: 2,
        server_count: 3,
        network: Network::new_unordered_nonduplicating([]),
    }
    .into_model()
}

#[test]
fn can_model_paxos() {
    for checker in [
        model().checker().spawn_bfs().join(),
        model().checker().spawn_dfs().join(),
    ] {
        assert_eq!(checker.assert_properties().unwrap().states(), 16_668);
        checker
            .assert_discovery(
                "value chosen",
                &[
                    Deliver {
                        src: 4.into(),
                        dst: 1.into(),
                        msg: Put(4, 'B'),
                    },
                    Deliver {
                        src: 1.into(),
                        dst: 0.into(),
                        msg: Internal(Prepare {
                            ballot: (1, 1.into()),
                        }),
                    },
                    Deliver {
                        src: 0.into(),
                        dst: 1.into(),
                        msg: Internal(Prepared {
                            ballot: (1, 1.into()),
                            last_accepted: None,
                        }),
                    },
                    Deliver {
                        src: 1.into(),
                        dst: 2.into(),
                        msg: Internal(Accept {
                            ballot: (1, 1.into()),
                            proposal: (4, 4.into(), 'B'),
                        }),
                    },
                    Deliver {
                        src: 2.into(),
                        dst: 1.into(),
                        msg: Internal(Accepted {
                            ballot: (1, 1.into()),
                        }),
                    },
                    Deliver {
                        src: 1.into(),
                        dst: 4.into(),
                        msg: PutOk(4),
                    },
                    Deliver {
                        src: 1.into(),
                        dst: 2.into(),
                        msg: Internal(Decided {
                            ballot: (1, 1.into()),
                            proposal: (4, 4.into(), 'B'),
                        }),
                    },
                    Deliver {
                        src: 4.into(),
                        dst: 2.into(),
                        msg: Get(8),
                    },
                ],
            )
            .unwrap();
    }
}

#[test]
fn several_threads_visit_the_same_states() {
    let checker = model().checker().threads(4).spawn_bfs().join();
    assert_eq!(checker.assert_properties().unwrap().states(), 16_668);
}

#[test]
fn runs_from_the_command_line() {
    paxos::run(&["check-dfs".to_owned(), "1".to_owned()]);
    paxos::run(&["check".to_owned(), "1".to_owned(), "ordered".to_owned()]);
    paxos::run(&[]);
}
