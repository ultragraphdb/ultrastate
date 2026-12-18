// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The merge audit, and a world that does not run as it ran before: a
//! digest that collides, a field left out of it, steps that depend on
//! something outside the world, a world built wrong.

use crate::utils_tests::bits_world::{Bits, Odd, Rebuilt};
use crate::utils_tests::graph_world::{Graph, Node};
use crate::utils_tests::toy_world::{Compared, Toy};
use ultrastate_sweep::{
    explore, explore_cloned, explore_replayed, replay, Bounds, Chooser, ExploreError, Scenario,
    Script, Stepped, PANICKED,
};

#[test]
fn a_digest_that_collides_is_caught_by_the_audit() {
    let toy = Toy {
        collide: true,
        ..Toy::new(30)
    };
    for found in [explore(&toy), explore_cloned(&toy)] {
        let Err(ExploreError::Collision {
            digest,
            first,
            second,
        }) = found
        else {
            panic!("no collision: {found:?}");
        };
        assert_ne!(digest, 0);
        // Each step answers one pick: the two lists lead to counts whose
        // halves agree, and which differ.
        let (a, b) = (count_after(&toy, &first), count_after(&toy, &second));
        assert_eq!(a / 2, b / 2, "{first:?} and {second:?}");
        assert_ne!(a, b, "{first:?} and {second:?}");
    }
}

/// The count of a toy's world after one step for each of `answers`.
fn count_after(toy: &Toy, answers: &[u16]) -> u32 {
    let mut world = toy.build(Chooser::scripted(Script::new(answers, 0)));
    for _ in answers {
        let _: Stepped = toy.step(&mut world);
    }
    world.value
}

#[test]
fn a_field_left_out_of_the_digest_is_caught_by_the_audit() {
    let toy = Toy {
        hidden: true,
        ..Toy::new(30)
    };
    let error = explore(&toy).unwrap_err();
    assert!(matches!(error, ExploreError::Collision { .. }), "{error}");
    assert!(error.to_string().contains("their worlds differ"), "{error}");
}

#[test]
fn a_field_left_out_of_the_digest_is_caught_by_behaviour() {
    let toy = Toy {
        hidden: true,
        compared: Compared::ByBehaviour,
        ..Toy::new(30)
    };
    for found in [explore(&toy), explore_cloned(&toy), explore_replayed(&toy)] {
        let Err(ExploreError::Diverged {
            digest, seed, at, ..
        }) = found
        else {
            panic!("not diverged: {found:?}");
        };
        assert_ne!(digest, 0);
        // Answering 0 adds one, and one more where the hidden parity is
        // odd: the first run, which answers 0 throughout, tells the lists
        // apart.
        assert_eq!((seed, at), (None, 0));
    }
    let error = explore(&toy).unwrap_err().to_string();
    assert!(error.contains("every answer 0"), "{error}");
    assert!(
        error.contains("leaves out what tells them apart"),
        "{error}"
    );
}

#[test]
fn a_field_that_answers_0_never_show_is_caught_by_a_seeded_run() {
    let toy = Toy {
        shy: true,
        compared: Compared::ByBehaviour,
        ..Toy::new(30)
    };
    let Err(ExploreError::Diverged { seed, at, .. }) = explore(&toy) else {
        panic!("not diverged");
    };
    // The lists part at the first quiet point past the merge.
    assert!(seed.is_some());
    assert_eq!(at, 0);
    let one_run = Toy {
        bounds: toy.bounds.audit(1, 32),
        ..toy
    };
    assert!(explore(&one_run).is_ok());
}

#[test]
fn lists_that_panic_alike_past_a_merge_pass_the_audit() {
    // The answer 0 at node 0 comes back to it, the answer 1 panics: the
    // merge of the start with [0] is audited before the walk answers 1,
    // and its seeded runs reach the panic.
    static NODES: [Node; 3] = [Node::Ask(&[1, 2]), Node::Then(0), Node::Panics];
    let graph = Graph {
        by_behaviour: true,
        bounds: Bounds::new().repeats_allowed(),
        ..Graph::new(&NODES)
    };
    let found = explore(&graph);
    let Err(ExploreError::Broken { property, answers }) = found else {
        panic!("{found:?}");
    };
    assert_eq!((property, answers), (PANICKED, vec![1]));
}

#[test]
fn a_field_left_out_of_the_digest_passes_worlds_said_to_be_the_same() {
    let toy = Toy {
        hidden: true,
        compared: Compared::Blindly,
        ..Toy::new(30)
    };
    assert!(explore(&toy).is_ok());
}

#[test]
fn worlds_that_behave_alike_pass_the_audit_by_behaviour() {
    let toy = Toy {
        compared: Compared::ByBehaviour,
        ..Toy::new(30)
    };
    let (whole, by_behaviour) = (explore(&Toy::new(30)), explore(&toy));
    let (whole, by_behaviour) = (whole.unwrap(), by_behaviour.unwrap());
    assert_eq!(whole.states(), by_behaviour.states());
    // Compared by behaviour, lists that merge where their runs end have
    // nothing left to do, and are not audited.
    assert!(
        0 < by_behaviour.audits() && by_behaviour.audits() < whole.audits(),
        "{whole}; {by_behaviour}"
    );
}

#[test]
fn no_audit_run_passes_any_merge() {
    let toy = Toy {
        hidden: true,
        compared: Compared::ByBehaviour,
        bounds: Toy::new(30).bounds.audit(0, 32),
        ..Toy::new(30)
    };
    assert!(explore(&toy).is_ok());
}

#[test]
fn steps_that_depend_on_something_outside_the_world_are_caught() {
    let bits = Bits {
        flaky: true,
        merging: true,
        ..Bits::new(4)
    };
    let error = explore_cloned(&bits).unwrap_err();
    assert!(
        matches!(error, ExploreError::Nondeterministic { .. }),
        "{error}"
    );
    assert!(
        error.to_string().contains("did not run as before"),
        "{error}"
    );
}

/// Explore by replay `bits`, whose worlds built again on this thread differ
/// as `rebuilt` says, and expect the exploration to fail for `why`. Without
/// merges there is no audit: the first world built again puts back the
/// start. Each case runs on a thread of its own, whose first world is the
/// walk's.
fn put_back_fails(rebuilt: Rebuilt, why: &str) {
    let bits = Bits {
        rebuilt,
        ..Bits::new(3)
    };
    let Err(ExploreError::Nondeterministic { reason, .. }) = explore_replayed(&bits) else {
        panic!("{rebuilt:?}: not refused");
    };
    assert!(reason.contains(why), "{rebuilt:?}: {reason}");
}

#[test]
fn a_world_replayed_to_another_digest_when_put_back_fails_the_exploration() {
    put_back_fails(Rebuilt::Offset, "it reached the digest");
}

#[test]
fn a_world_built_again_otherwise_when_put_back_fails_the_exploration() {
    put_back_fails(
        Rebuilt::AsksInBuild,
        "its build asked the chooser a decision",
    );
}

#[test]
fn a_build_that_asks_a_decision_is_refused() {
    let bits = Bits {
        asks_in_build: true,
        ..Bits::new(2)
    };
    assert_eq!(
        explore(&bits).unwrap_err(),
        ExploreError::Misbuilt {
            reason: "its build asked the chooser a decision"
        }
    );
    assert!(replay(&bits, &[]).mismatch().is_some());
}

#[test]
fn a_world_that_ignores_its_chooser_is_refused() {
    let bits = Bits {
        seeded: true,
        ..Bits::new(2)
    };
    assert_eq!(
        explore_cloned(&bits).unwrap_err(),
        ExploreError::Misbuilt {
            reason: "its chooser is not the scripted one it was built with"
        }
    );
}

#[test]
fn a_world_that_swaps_its_chooser_does_not_run_as_before() {
    let bits = Bits {
        swaps: true,
        ..Bits::new(3)
    };
    let Err(ExploreError::Nondeterministic { reason, .. }) = explore(&bits) else {
        panic!("not refused");
    };
    assert_eq!(reason, "its chooser is no longer scripted");
    assert_eq!(
        replay(&bits, &[0]).mismatch(),
        Some("its chooser is no longer scripted")
    );
}

#[test]
fn a_first_list_that_replays_otherwise_fails_its_audit() {
    // The first merge audited is of the sum 1 after three rounds, first
    // reached by [0, 0, 1]; a world built again for its replay differs.
    let cases = [
        (Rebuilt::Offset, "it reached the digest"),
        (Rebuilt::Ends, "the run ended after 1 of 3 steps"),
        (
            Rebuilt::Panics,
            "step 1 panicked: a world built again panics",
        ),
        (Rebuilt::AsksMore, "step 2 asked other decisions"),
        (Rebuilt::AsksNothing, "it used 0 of its 3 answers"),
        (
            Rebuilt::AsksInBuild,
            "its build asked the chooser a decision",
        ),
    ];
    for (rebuilt, why) in cases {
        let bits = Bits {
            merging: true,
            rebuilt,
            ..Bits::new(3)
        };
        // Each case on a thread of its own, whose first build is the walk's.
        let found = std::thread::scope(|s| s.spawn(|| explore(&bits)).join().unwrap());
        let Err(ExploreError::Nondeterministic {
            answers,
            steps,
            reason,
        }) = found
        else {
            panic!("{rebuilt:?} not caught: {found:?}");
        };
        assert_eq!((answers, steps), (vec![0, 0, 1], 3), "{rebuilt:?}");
        assert!(reason.starts_with(why), "{rebuilt:?}: {reason}");
    }
}

#[test]
fn a_step_whose_chooser_to_answer_is_another_is_refused() {
    let bits = Bits {
        spare: true,
        ..Bits::new(2)
    };
    let Err(ExploreError::Nondeterministic { reason, steps, .. }) = explore(&bits) else {
        panic!("not refused");
    };
    assert_eq!(
        (reason.as_str(), steps),
        ("its chooser is no longer scripted", 1)
    );
}

#[test]
fn a_step_run_again_that_asks_another_decision_is_refused() {
    let bits = Bits {
        flaky_asks: true,
        ..Bits::new(1)
    };
    let Err(ExploreError::Nondeterministic {
        answers, reason, ..
    }) = explore_cloned(&bits)
    else {
        panic!("not refused");
    };
    assert_eq!(answers, [1]);
    assert_eq!(
        reason,
        "a step given the answers it was given before asked other decisions"
    );
}

#[test]
fn a_step_run_again_that_runs_otherwise_is_refused() {
    // Three rounds: the walk takes steps 1 to 3 to its first end, then
    // brings back the quiet point after the first round by running step 4
    // from the start again. Run otherwise, it is refused, whether it
    // panics, asks one decision fewer or reaches another digest.
    for odd in [Odd::Panics, Odd::AsksNothing, Odd::AddsOne] {
        let bits = Bits {
            odd_step: Some((4, odd)),
            ..Bits::new(3)
        };
        for found in [explore(&bits), explore_cloned(&bits)] {
            let Err(ExploreError::Nondeterministic {
                answers,
                steps,
                reason,
            }) = found
            else {
                panic!("{odd:?}: {found:?}");
            };
            assert_eq!(
                (answers.as_slice(), steps, reason.as_str()),
                (
                    &[0][..],
                    1,
                    "the steps to a quiet point, run again, did not reach it"
                ),
                "{odd:?}"
            );
        }
    }
}
