// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The single-copy register example: linearizable with one server, not
//! with two; a server that reads stale found; and its command line.

#[path = "../../examples/single-copy-register.rs"]
#[expect(dead_code, reason = "the example's entry point runs as a binary")]
mod single_copy_register;

use single_copy_register::SingleCopyModelCfg;
use ultrastate_sweep::{
    ActorModelAction::Deliver, DiscoveryClassification, Id, Model, Network, RegisterMsg::*,
    SweepError,
};

#[test]
fn one_server_is_linearizable() {
    // Depth first.
    let checker = SingleCopyModelCfg {
        client_count: 2,
        server_count: 1,
        network: Network::new_unordered_nonduplicating([]),
        reads_stale: false,
    }
    .into_model()
    .checker()
    .spawn_dfs()
    .join();
    let receipt = checker.assert_properties().unwrap();
    checker
        .assert_discovery(
            "value chosen",
            &[
                Deliver {
                    src: Id::from(2),
                    dst: Id::from(0),
                    msg: Put(2, 'B'),
                },
                Deliver {
                    src: Id::from(0),
                    dst: Id::from(2),
                    msg: PutOk(2),
                },
                Deliver {
                    src: Id::from(2),
                    dst: Id::from(0),
                    msg: Get(4),
                },
            ],
        )
        .unwrap();
    assert_eq!(receipt.states(), 93);
}

#[test]
fn two_servers_are_not_linearizable() {
    // Breadth first.
    let two_servers = SingleCopyModelCfg {
        client_count: 2,
        server_count: 2,
        network: Network::new_unordered_nonduplicating([]),
        reads_stale: false,
    }
    .into_model()
    .checker()
    .spawn_bfs()
    .join();
    two_servers
        .assert_discovery(
            "linearizable",
            &[
                Deliver {
                    src: Id::from(3),
                    dst: Id::from(1),
                    msg: Put(3, 'B'),
                },
                Deliver {
                    src: Id::from(1),
                    dst: Id::from(3),
                    msg: PutOk(3),
                },
                Deliver {
                    src: Id::from(3),
                    dst: Id::from(0),
                    msg: Get(6),
                },
                Deliver {
                    src: Id::from(0),
                    dst: Id::from(3),
                    msg: GetOk(6, '\u{0}'),
                },
            ],
        )
        .unwrap();
    two_servers
        .assert_discovery(
            "value chosen",
            &[
                Deliver {
                    src: Id::from(3),
                    dst: Id::from(1),
                    msg: Put(3, 'B'),
                },
                Deliver {
                    src: Id::from(1),
                    dst: Id::from(3),
                    msg: PutOk(3),
                },
                Deliver {
                    src: Id::from(2),
                    dst: Id::from(0),
                    msg: Put(2, 'A'),
                },
                Deliver {
                    src: Id::from(3),
                    dst: Id::from(0),
                    msg: Get(6),
                },
            ],
        )
        .unwrap();
    // Stateright ended this run at 54 states, once both properties had a
    // discovery; the run visits every state.
    assert_eq!(two_servers.outcome().unwrap().states(), 62);
}

#[test]
fn a_server_that_reads_stale_is_found_not_linearizable() {
    let checker = SingleCopyModelCfg {
        client_count: 2,
        server_count: 1,
        network: Network::new_unordered_nonduplicating([]),
        reads_stale: true,
    }
    .into_model()
    .checker()
    .spawn_bfs()
    .join();
    assert!(matches!(
        checker.assert_properties(),
        Err(SweepError::Discovered {
            property: "linearizable",
            classification: DiscoveryClassification::Counterexample,
            ..
        })
    ));
    // The shortest: a write acknowledged, then a read answered with the
    // initial value.
    let shortest = [
        Deliver {
            src: Id::from(1),
            dst: Id::from(0),
            msg: Put(1, 'A'),
        },
        Deliver {
            src: Id::from(0),
            dst: Id::from(1),
            msg: PutOk(1),
        },
        Deliver {
            src: Id::from(1),
            dst: Id::from(0),
            msg: Get(2),
        },
        Deliver {
            src: Id::from(0),
            dst: Id::from(1),
            msg: GetOk(2, '\u{0}'),
        },
    ];
    let found = checker.discovery("linearizable").unwrap().into_actions();
    assert_eq!(found, shortest);
    checker.assert_discovery("linearizable", &shortest).unwrap();
}

#[test]
fn runs_from_the_command_line() {
    single_copy_register::run(&["check".to_owned(), "1".to_owned(), "ordered".to_owned()]);
    single_copy_register::run(&[]);
}
