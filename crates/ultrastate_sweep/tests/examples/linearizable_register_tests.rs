// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The ABD linearizable register example: linearizable, a value chosen,
//! the same states breadth and depth first; a read of the server's own
//! copy found; and its command line.

#[path = "../../examples/linearizable-register.rs"]
#[expect(dead_code, reason = "the example's entry point runs as a binary")]
mod linearizable_register;

use linearizable_register::{AbdModelCfg, AbdMsg, AbdMsg::*};
use ultrastate_sweep::{
    ActorModelAction, ActorModelAction::Deliver, DiscoveryClassification, Id, Model, Network,
    RegisterMsg, RegisterMsg::*, SweepError,
};

/// An action of the example's model.
type Action = ActorModelAction<RegisterMsg<u64, char, AbdMsg>, (), ()>;

fn value_chosen() -> Vec<Action> {
    let id = Id::from;
    vec![
        Deliver {
            src: id(3),
            dst: id(1),
            msg: Put(3, 'B'),
        },
        Deliver {
            src: id(1),
            dst: id(0),
            msg: Internal(Query(3)),
        },
        Deliver {
            src: id(0),
            dst: id(1),
            msg: Internal(AckQuery(3, (0, id(0)), '\u{0}')),
        },
        Deliver {
            src: id(1),
            dst: id(0),
            msg: Internal(Record(3, (1, id(1)), 'B')),
        },
        Deliver {
            src: id(0),
            dst: id(1),
            msg: Internal(AckRecord(3)),
        },
        Deliver {
            src: id(1),
            dst: id(3),
            msg: PutOk(3),
        },
        Deliver {
            src: id(3),
            dst: id(0),
            msg: Get(6),
        },
        Deliver {
            src: id(0),
            dst: id(1),
            msg: Internal(Query(6)),
        },
        Deliver {
            src: id(1),
            dst: id(0),
            msg: Internal(AckQuery(6, (1, id(1)), 'B')),
        },
        Deliver {
            src: id(0),
            dst: id(1),
            msg: Internal(Record(6, (1, id(1)), 'B')),
        },
        Deliver {
            src: id(1),
            dst: id(0),
            msg: Internal(AckRecord(6)),
        },
    ]
}

/// The shortest path to a stale read when a read returns the copy of the
/// server asked: a write recorded at a quorum that leaves that server out,
/// and a read through it.
fn stale_read() -> Vec<Action> {
    let id = Id::from;
    let deliver = |src: usize, dst: usize, msg| Deliver {
        src: id(src),
        dst: id(dst),
        msg,
    };
    let (initial, put) = ((0, id(1)), (1, id(0)));
    vec![
        deliver(3, 0, Put(3, 'A')),
        deliver(0, 1, Internal(Query(3))),
        deliver(1, 0, Internal(AckQuery(3, initial, '\u{0}'))),
        deliver(0, 2, Internal(Record(3, put, 'A'))),
        deliver(2, 0, Internal(AckRecord(3))),
        deliver(0, 3, PutOk(3)),
        deliver(3, 1, Get(6)),
        deliver(1, 0, Internal(Query(6))),
        deliver(0, 1, Internal(AckQuery(6, put, 'A'))),
        deliver(1, 0, Internal(Record(6, put, '\u{0}'))),
        deliver(0, 1, Internal(AckRecord(6))),
        deliver(1, 3, GetOk(6, '\u{0}')),
    ]
}

fn model() -> linearizable_register::AbdModel {
    AbdModelCfg {
        client_count: 2,
        server_count: 2,
        network: Network::new_unordered_nonduplicating([]),
        reads_own_copy: false,
    }
    .into_model()
}

#[test]
fn can_model_linearizable_register() {
    for checker in [
        model().checker().spawn_bfs().join(),
        model().checker().spawn_dfs().join(),
    ] {
        assert_eq!(checker.assert_properties().unwrap().states(), 544);
        checker
            .assert_discovery("value chosen", &value_chosen())
            .unwrap();
    }
}

#[test]
fn a_read_of_the_servers_own_copy_is_found_not_linearizable() {
    // Three servers, so that a write reaches a quorum without the server a
    // later read asks.
    let checker = AbdModelCfg {
        client_count: 1,
        server_count: 3,
        network: Network::new_unordered_nonduplicating([]),
        reads_own_copy: true,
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
    let found = checker.discovery("linearizable").unwrap().into_actions();
    assert_eq!(found, stale_read());
    checker.assert_discovery("linearizable", &found).unwrap();
}

#[test]
fn runs_from_the_command_line() {
    linearizable_register::run(&["check".to_owned(), "1".to_owned()]);
    linearizable_register::run(&[]);
}
