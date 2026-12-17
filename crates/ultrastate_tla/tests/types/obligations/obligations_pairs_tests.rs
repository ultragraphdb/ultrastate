// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The pairs of node and event the obligations evaluate the arms of `Step` on, passed to a
//! visitor.

use std::collections::BTreeMap;
use std::sync::Mutex;

use ultrastate_tla::{ObligationSettings, Obligations, PairKind, Value};

use crate::utils_tests::process::{fixture_model, in_own_process};
use crate::utils_tests::synod_model;
use crate::utils_tests::synod_values::{field, synod_oracle};

/// The default settings with 100 samples per arm.
fn settings() -> ObligationSettings {
    ObligationSettings::new().with_samples(100, 7)
}

#[test]
fn the_synod_priest_admits_each_pair_of_its_joint_checks_and_two_per_sample() {
    let obligations = Obligations::new(synod_model(), settings()).unwrap();
    let seen: Mutex<BTreeMap<(String, PairKind), u64>> = Mutex::default();
    let visit = obligations
        .visit_pairs(|pair| {
            let key = (pair.arm().to_owned(), pair.kind());
            *seen.lock().unwrap().entry(key).or_default() += 1;
            // Each node lies in Node and each event in Event, and Step evaluates on them.
            synod_oracle().step(pair.node(), pair.event()).err()
        })
        .unwrap();
    assert!(visit.failure().is_none(), "{:?}", visit.failure());
    let report = obligations.check().unwrap();
    assert_eq!(visit.arms().len(), 14);
    for (pairs, arm) in visit.arms().iter().zip(report.arms()) {
        assert_eq!(pairs.tag(), arm.tag());
        assert_eq!(u128::from(pairs.exact()), arm.joint());
        assert_eq!(pairs.refilled(), pairs.exact());
        assert_eq!(
            (pairs.represented(), pairs.abstracted(), pairs.sampled()),
            (0, 0, 200)
        );
    }
    assert_eq!(visit.admitted(), 2 * 53_419 + 14 * 200);
    let seen = seen.into_inner().unwrap();
    for pairs in visit.arms() {
        let count = |kind| seen.get(&(pairs.tag().to_owned(), kind)).copied();
        assert_eq!(count(PairKind::Exact), Some(pairs.exact()));
        assert_eq!(count(PairKind::Refilled), Some(pairs.refilled()));
        assert_eq!(count(PairKind::Sampled), Some(200));
        assert_eq!(count(PairKind::Represented), None);
    }
}

#[test]
fn the_sampled_pairs_are_the_read_checks_nodes_and_their_copies() {
    let obligations = Obligations::new(synod_model(), settings().with_threads(1)).unwrap();
    let sampled: Mutex<Vec<(Value, Value)>> = Mutex::default();
    let _visit = obligations
        .visit_pairs(|pair| {
            if pair.arm() == "StartPolling" && pair.kind() == PairKind::Sampled {
                let taken = (pair.node().clone(), pair.event().clone());
                sampled.lock().unwrap().push(taken);
            }
            None::<()>
        })
        .unwrap();
    let sampled = sampled.into_inner().unwrap();
    assert_eq!(sampled.len(), 200);
    let mut unread_changed = 0;
    for pair in sampled.chunks(2) {
        let [(node, event), (copy, copy_event)] = pair else {
            panic!("an odd number of sampled pairs")
        };
        assert_eq!(event.to_string(), copy_event.to_string());
        assert_eq!(field(event, "tag").to_string(), "\"StartPolling\"");
        for read in ["status", "prevVotes"] {
            assert_eq!(field(node, read).to_string(), field(copy, read).to_string());
        }
        if field(node, "voters").to_string() != field(copy, "voters").to_string() {
            unread_changed += 1;
        }
    }
    // The copies draw the fields the arm does not read again.
    assert!(unread_changed > 50, "{unread_changed}");
}

#[test]
pub fn the_first_failure_is_the_least_pair_whatever_the_threads() {
    let failures = [1, 8].map(|threads| {
        let obligations =
            Obligations::new(synod_model(), settings().with_threads(threads)).unwrap();
        let visit = obligations
            .visit_pairs(|pair| {
                let polling = field(pair.node(), "status").to_string() == "\"polling\"";
                let decree =
                    pair.arm() == "StartPolling" && field(pair.event(), "d").to_string() == "1";
                (polling && decree).then(|| format!("{} {}", pair.node(), pair.event()))
            })
            .unwrap();
        assert_eq!(visit.arms().last().unwrap().tag(), "StartPolling");
        visit.into_failure().unwrap()
    });
    assert_eq!(failures[0], failures[1]);
    assert!(
        failures[0].contains("status |-> \"polling\""),
        "{}",
        failures[0]
    );
}

#[test]
pub fn a_failure_among_the_samples_ends_the_visit_at_its_arm() {
    let obligations = Obligations::new(synod_model(), settings()).unwrap();
    let first = obligations.arms()[0].tag().to_owned();
    let visit = obligations
        .visit_pairs(|pair| (pair.kind() == PairKind::Sampled).then(|| pair.arm().to_owned()))
        .unwrap();
    assert_eq!(visit.arms().len(), 1);
    assert_eq!(visit.failure(), Some(&first));
    assert_eq!(visit.admitted(), 2 * visit.arms()[0].exact() + 200);
}

#[test]
fn an_arm_whose_tag_has_no_event_admits_no_pair() {
    let _peak_mb = in_own_process(
        module_path!(),
        "an_arm_whose_tag_has_no_event_admits_no_pair",
        || {
            let model = fixture_model("EmptyEvent");
            let obligations = Obligations::new(&model, ObligationSettings::new()).unwrap();
            let visit = obligations.visit_pairs(|_| None::<()>).unwrap();
            let go = &visit.arms()[0];
            assert_eq!((go.tag(), go.admitted()), ("Go", 0));
            let stop = &visit.arms()[1];
            assert_eq!((stop.exact(), stop.sampled()), (1, 40_000));
        },
    );
}

/// A thread passes a node's pairs in a row with one value for the node, and every node the same
/// values of the arm's events: a worker that remembers both by address sees each once.
#[test]
fn a_worker_sees_each_node_once_and_each_event_of_an_arm_once() {
    let address = |value: &Value| {
        let Value::Func(record) = value else {
            panic!("{value} is not a record")
        };
        std::sync::Arc::as_ptr(record).addr()
    };
    let obligations = Obligations::new(synod_model(), settings().with_threads(3)).unwrap();
    let events: Mutex<BTreeMap<String, BTreeMap<String, Value>>> = Mutex::default();
    let nodes = Mutex::new(0_u64);
    let visit = obligations
        .visit_pairs_by(
            || None::<Value>,
            |last, pair| {
                if pair.kind() == PairKind::Sampled {
                    return None;
                }
                if last.as_ref().map(address) != Some(address(pair.node())) {
                    *last = Some(pair.node().clone());
                    *nodes.lock().unwrap() += 1;
                }
                let key = format!("{} {:?}", pair.arm(), pair.kind());
                let mut seen = events.lock().unwrap();
                let known = seen.entry(key).or_default();
                let event = known
                    .entry(pair.event().to_string())
                    .or_insert_with(|| pair.event().clone());
                (address(event) != address(pair.event())).then(|| pair.event().to_string())
            },
        )
        .unwrap();
    assert_eq!(visit.failure(), None);
    let events = events.into_inner().unwrap();
    let expected: u64 = (visit.arms().iter())
        .flat_map(|arm| [("Exact", arm.exact()), ("Refilled", arm.refilled())].map(|k| (arm, k)))
        .map(|(arm, (kind, pairs))| {
            let per_node = events[&format!("{} {kind}", arm.tag())].len();
            pairs / u64::try_from(per_node).unwrap()
        })
        .sum();
    assert_eq!(nodes.into_inner().unwrap(), expected);
}
