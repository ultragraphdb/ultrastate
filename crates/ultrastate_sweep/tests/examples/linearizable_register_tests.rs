// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The ABD linearizable register example: linearizable, a value chosen,
//! the same states breadth and depth first; and its command line.

#[path = "../../examples/linearizable-register.rs"]
#[expect(dead_code, reason = "the example's entry point runs as a binary")]
mod linearizable_register;

use linearizable_register::{AbdModelCfg, AbdMsg, AbdMsg::*};
use ultrastate_sweep::{
    ActorModelAction, ActorModelAction::Deliver, Id, Model, Network, RegisterMsg, RegisterMsg::*,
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

fn model() -> linearizable_register::AbdModel {
    AbdModelCfg {
        client_count: 2,
        server_count: 2,
        network: Network::new_unordered_nonduplicating([]),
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
fn runs_from_the_command_line() {
    linearizable_register::run(&["check".to_owned(), "1".to_owned()]);
    linearizable_register::run(&[]);
}
