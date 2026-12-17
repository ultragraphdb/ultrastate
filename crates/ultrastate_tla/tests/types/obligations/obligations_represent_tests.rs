// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The pairs of an arm whose calls the obligations abstract: one representative node for each
//! tuple of the calls' values some node gives, or the joint check's when the abstraction fails.

use std::collections::BTreeSet;
use std::sync::Mutex;

use ultrastate_tla::{ArmPairs, ObligationSettings, Obligations, PairKind};

use crate::utils_tests::process::{fixture_model, in_own_process, synod};
use crate::utils_tests::synod_model;
use crate::utils_tests::synod_values::{field, synod_oracle};

/// StartPolling's pairs of `kind` under `settings`, each as its class: the node's status,
/// `Senders` and `MaxVoteDec` of the node, and the event; and the arm's counts.
fn polling_classes(settings: ObligationSettings, kind: PairKind) -> (Vec<String>, ArmPairs) {
    let obligations = Obligations::new(synod_model(), settings.with_samples(10, 7)).unwrap();
    let seen = Mutex::new(Vec::new());
    let visit = obligations
        .visit_pairs(|pair| {
            if pair.arm() == "StartPolling" && pair.kind() == kind {
                let node = pair.node();
                let apply = |operator| {
                    synod_oracle()
                        .apply(operator, std::slice::from_ref(node))
                        .unwrap()
                };
                let class = format!(
                    "{} {} {} {}",
                    field(node, "status"),
                    apply("Senders"),
                    apply("MaxVoteDec"),
                    pair.event()
                );
                seen.lock().unwrap().push(class);
            }
            None::<()>
        })
        .unwrap();
    let arm = visit.arms().iter().find(|arm| arm.tag() == "StartPolling");
    (seen.into_inner().unwrap(), arm.unwrap().clone())
}

#[test]
fn an_abstracted_arm_admits_one_pair_for_each_class_some_node_realizes() {
    let (joint, exact) = polling_classes(ObligationSettings::new(), PairKind::Exact);
    assert_eq!((exact.exact(), exact.represented()), (48_000, 0));
    let realized: BTreeSet<String> = joint.into_iter().collect();
    let abstracted = ObligationSettings::new().with_abstraction_limit(0);
    let (represented, pairs) = polling_classes(abstracted, PairKind::Represented);
    // status (3) times 8 senders times 3 decrees times 16 events.
    assert_eq!(pairs.abstracted(), 3 * 8 * 3 * 16);
    assert_eq!((pairs.exact(), pairs.sampled()), (0, 20));
    assert_eq!(pairs.represented(), represented.len() as u64);
    let classes: BTreeSet<String> = represented.iter().cloned().collect();
    assert_eq!(
        classes.len(),
        represented.len(),
        "a class represented twice"
    );
    assert_eq!(classes, realized);
    assert!(u128::from(pairs.represented()) < pairs.abstracted());
}

#[test]
fn an_arm_whose_abstraction_fails_is_visited_as_its_joint_check() {
    let _peak_mb = in_own_process(
        module_path!(),
        "an_arm_whose_abstraction_fails_is_visited_as_its_joint_check",
        || {
            let model = fixture_model("ObligationAbstraction");
            let settings = ObligationSettings::new().with_abstraction_limit(0);
            let obligations = Obligations::new(&model, settings.with_samples(5, 3)).unwrap();
            let visit = obligations.visit_pairs(|_| None::<()>).unwrap();
            // Each abstraction fails, on a tuple of results no node gives for Same, and the
            // joint check runs: the visit takes its pairs.
            let joint: Vec<(&str, u64, u64)> = visit
                .arms()
                .iter()
                .filter(|arm| ["Same", "Apart", "Last"].contains(&arm.tag()))
                .map(|arm| (arm.tag(), arm.exact(), arm.represented()))
                .collect();
            assert_eq!(joint, [("Same", 4, 0), ("Apart", 32, 0), ("Last", 16, 0)]);
            assert!(visit.arms().iter().all(|arm| arm.abstracted() == 0));
        },
    );
}

#[test]
pub fn an_arm_that_fits_no_check_fails_the_visit_as_it_fails_the_check() {
    let _peak_mb = in_own_process(
        module_path!(),
        "an_arm_that_fits_no_check_fails_the_visit_as_it_fails_the_check",
        || {
            let model = fixture_model("ObligationAbstraction");
            let limits = [
                ObligationSettings::new().with_budget(2),
                ObligationSettings::new()
                    .with_abstraction_limit(0)
                    .with_budget(3),
                ObligationSettings::new()
                    .with_abstraction_limit(0)
                    .with_result_limit(1)
                    .with_budget(20),
            ];
            for (settings, tag) in limits.into_iter().zip(["Same", "Same", "Apart"]) {
                let obligations = Obligations::new(&model, settings).unwrap();
                let expected = obligations.check_arm(tag).unwrap_err();
                let found = obligations.visit_pairs(|_| None::<()>).unwrap_err();
                assert_eq!(found, expected);
            }
            // Past the result limit within the budget, Apart is visited as its joint check.
            let settings = ObligationSettings::new()
                .with_abstraction_limit(0)
                .with_result_limit(1);
            let obligations = Obligations::new(&model, settings).unwrap();
            let visit = obligations.visit_pairs(|_| None::<()>).unwrap();
            let apart = visit
                .arms()
                .iter()
                .find(|arm| arm.tag() == "Apart")
                .unwrap();
            assert_eq!((apart.exact(), apart.represented()), (32, 0));
        },
    );
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "release only: cargo test --release -p ultrastate_tla"
)]
fn the_synod_priest_at_five_priests_represents_start_polling() {
    let _peak_mb = in_own_process(
        module_path!(),
        "the_synod_priest_at_five_priests_represents_start_polling",
        || {
            let model = synod("five_priests_pairs", &[], 5, 3, 2);
            let obligations = Obligations::new(&model, ObligationSettings::new()).unwrap();
            let visited = std::sync::atomic::AtomicU64::new(0);
            let visit = obligations
                .visit_pairs(|_| {
                    let _: u64 = visited.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    None::<()>
                })
                .unwrap();
            let polling = visit.arms().iter().find(|arm| arm.tag() == "StartPolling");
            let polling = polling.unwrap();
            // status (3) times 32 senders times 4 decrees times 96 events, of which 36,000
            // pairs have a node that gives their tuple.
            assert_eq!(
                (polling.represented(), polling.abstracted()),
                (36_000, 36_864)
            );
            assert_eq!(polling.exact(), 0);
            assert_eq!(visit.admitted(), 735_133);
            assert_eq!(visited.into_inner(), 735_133);
        },
    );
}
