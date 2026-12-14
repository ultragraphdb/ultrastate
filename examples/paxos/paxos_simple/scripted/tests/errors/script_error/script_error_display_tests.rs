// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use paxos_single::Event;
use paxos_single_scripted::ScriptError;
use ultrastate_tla::{LoadError, OracleError};

/// Each message names what failed: the error underneath, or the node, the event and the values.
#[test]
fn each_message_names_what_failed() {
    let event = Event::send_voted();
    let cases = [
        (
            ScriptError::Load(LoadError::Load("no such file".to_owned())),
            "the model does not load: ",
        ),
        (
            ScriptError::Oracle(OracleError::Missing("Step".to_owned())),
            "the oracle failed: ",
        ),
        (
            ScriptError::NotAnAction { node: 4, event },
            "node 4 taking SendVoted is no action of the state",
        ),
        (
            ScriptError::Unchanged { node: 1, event },
            "node 1 taking SendVoted changes nothing",
        ),
        (
            ScriptError::StepDisagrees {
                node: 2,
                event,
                generated: "g".to_owned(),
                spec: "s".to_owned(),
            },
            "step and Step disagree on node 2 taking SendVoted\ngenerated: g\ntla-rs: s",
        ),
        (
            ScriptError::NotASuccessor {
                node: 0,
                event,
                state: "<<x>>".to_owned(),
            },
            "node 0 taking SendVoted reaches <<x>>, which is no successor under Next",
        ),
    ];
    for (error, expected) in cases {
        let message = error.to_string();
        assert!(message.starts_with(expected), "{message}");
    }
    let load = ScriptError::Load(LoadError::Load("no such file".to_owned())).to_string();
    assert!(load.contains("no such file"), "{load}");
    let oracle = ScriptError::Oracle(OracleError::Missing("Step".to_owned())).to_string();
    assert!(oracle.contains("Step"), "{oracle}");
}
