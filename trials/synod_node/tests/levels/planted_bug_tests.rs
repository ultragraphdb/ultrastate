// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The planted bugs: each is compiled in on request, and the exploration has to find it under its
//! rule. `scripts/trial-planted.sh` runs this test once for each.

use crate::utils_tests::{
    identity, settle, Allowed, At, Crash, Exploration, Root, Rule, SimNodeIo,
};
use paxos_single::LocalEvent;
use std::time::Duration;
use synod_node::{Status, SynodProgram};

struct Planted {
    name: &'static str,
    here: bool,
    rule: Rule,
    /// Whether it shows only once a call to the system has failed.
    needs_failure: bool,
}

macro_rules! planted {
    ($($name:literal, $rule:ident, $needs_failure:literal;)*) => {
        &[$(Planted {
            name: $name,
            here: cfg!(ultrastate_mutant = $name),
            rule: Rule::$rule,
            needs_failure: $needs_failure,
        }),*]
    };
}

const ALL: &[Planted] = planted! {
    "node_made_early", FirstStored, false;
    "node_drops_node", OnlyStep, false;
    "node_no_checksum", OnlyOurMessages, false;
    "node_old_group", OnlyOurMessages, false;
    "node_wrong_address", OnlyOurMessages, false;
    "node_sends_early", StoredFirst, false;
    "node_tells_early", StoredFirst, false;
    "node_no_sync", StoredFirst, false;
    "node_directory_unsynced", StoredFirst, false;
    "node_two_writes", StoredFirst, false;
    "node_trusts_read", StoredFirst, false;
    "node_only_syncs", StoredFirst, true;
    "node_after_failed_sync", StoredFirst, true;
    "node_starts_anew", FromLastStored, false;
};

/// A machine whose program waits after its first step. Some bugs break rules 1 and 4: from here, only
/// the latter is left.
fn resting(may_fail: bool) -> Root {
    let mut io = SimNodeIo::new(0);
    let mut program = SynodProgram::create(identity(0), &mut io);
    assert_eq!(settle(&mut program, &mut io), Status::Made);
    io.crash(Crash::Process);
    program = SynodProgram::start(identity(0), &mut io);
    assert_eq!(settle(&mut program, &mut io), Status::Ready);
    let event = LocalEvent::try_new_ballot(0).unwrap();
    program.local(event, &mut io).unwrap();
    assert_eq!(settle(&mut program, &mut io), Status::Ready);
    Root {
        at: At::Resting(program, io.observe()),
        may_fail,
    }
}

fn explore(planted: &Planted, may_fail: bool) -> Result<(), String> {
    let first = if matches!(planted.rule, Rule::FirstStored | Rule::FromLastStored) {
        Root::new_machine(may_fail)
    } else {
        resting(may_fail)
    };
    let allowed = Allowed {
        events: 1,
        exits: 1,
        time: Duration::from_secs(300),
    };
    Exploration::of(0, first, allowed).map(|_| ())
}

#[test]
fn the_planted_bug_breaks_its_rule() {
    let Some(planted) = ALL.iter().find(|planted| planted.here) else {
        return;
    };
    if planted.needs_failure {
        assert_eq!(explore(planted, false), Ok(()), "it needs a failure");
    }
    let found = explore(planted, planted.needs_failure).unwrap_err();
    println!("{found}");
    let rule = Rule::TEXTS[planted.rule.index()];
    assert!(found.starts_with(&format!("\"{rule}\" broken")), "{rule}");
    println!("found: {} breaks {rule}", planted.name);
}
