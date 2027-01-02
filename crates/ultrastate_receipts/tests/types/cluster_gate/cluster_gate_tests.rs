// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::utils_tests::toy_cluster_gate::{
    ToyClusterGate, NESTED_HISTORY_PRINT_CLUSTER, NO_HISTORY_PRINT_CLUSTER,
    PAXOS_MULTI_PRINT_CLUSTER, VSR_PRINT_CLUSTER,
};

const COVERING_PROVED: &str =
    "crate counter_core\ncluster CounterCluster\nset full\nsearch covering\ncovered FullIsFull\nstill proved\ninstance mkConstants 2 2\n";
const COVERING_COMPUTED: &str =
    "crate counter_core\ncluster CounterCluster\nset full\nsearch covering\ncovered FullIsFull\nstill computed\ninstance mkConstants 2 2\n";
const COVERING_INVARIANT: &str =
    "crate counter_core\ncluster CounterCluster\nset full\nsearch covering\ncovered FullIsFull\nstill invariant CounterInv\ninstance mkConstants 2 2\n";
const COVERING_MISSING_STILL: &str =
    "crate counter_core\ncluster CounterCluster\nset full\nsearch covering\ncovered FullIsFull\ninstance mkConstants 2 2\n";

#[test]
fn covering_gate_proves_still_proved_and_emits_gate_probes() {
    let toy = ToyClusterGate::new(COVERING_PROVED);
    let (proved, log) = toy.verify_covering();
    assert!(proved.is_proved(), "{log}");
    for claim in [
        "Covers",
        "Covers_refl",
        "Covers_trans",
        "Next_covers",
        "Still",
        "FullIsFull_covered",
    ] {
        assert!(proved.outcomes().contains_key(claim), "missing {claim}");
    }
    let still_probe = toy.probe("covering", "Still");
    assert!(still_probe.contains("gate_state_ok_den"), "{still_probe}");
    assert!(still_probe.contains("gate_net_dec_den"), "{still_probe}");
    assert!(
        still_probe.contains("Proof.Still.Still_all"),
        "{still_probe}"
    );
    assert!(!still_probe.contains("Proof.Covers.Still"), "{still_probe}");
    let next_probe = toy.probe("covering", "Next_covers");
    assert!(next_probe.contains("Proof.Covers.Still"), "{next_probe}");
}

#[test]
fn covering_gate_supports_multi_index_set_and_seq_histories() {
    let toy_pm = ToyClusterGate::new(COVERING_PROVED);
    let _p = toy_pm.put("fake/print_cluster.out", PAXOS_MULTI_PRINT_CLUSTER);
    let (proved_pm, log_pm) = toy_pm.verify_covering();
    assert!(proved_pm.is_proved(), "{log_pm}");
    let covers_pm = toy_pm.probe("covering", "Covers");
    assert!(
        covers_pm.contains("forall q0 : Corelib.Numbers.BinNums.Z, UltraState.Majority.Member Proof.Spec.N q0 -> forall q1 : Corelib.Numbers.BinNums.Z,"),
        "{covers_pm}"
    );
    assert!(
        covers_pm.contains("Proof.Spec.votes st2 q0 q1 y <->"),
        "{covers_pm}"
    );

    let toy_vsr = ToyClusterGate::new(COVERING_COMPUTED);
    let _p2 = toy_vsr.put("fake/print_cluster.out", VSR_PRINT_CLUSTER);
    let (proved_vsr, log_vsr) = toy_vsr.verify_covering();
    assert!(proved_vsr.is_proved(), "{log_vsr}");
    let covers_vsr = toy_vsr.probe("covering", "Covers");
    assert!(
        covers_vsr.contains("Proof.Spec.committed st2 = Proof.Spec.committed st"),
        "{covers_vsr}"
    );
    let still_vsr = toy_vsr.probe("covering", "Still");
    assert!(
        still_vsr.contains("Proof.Still.Still_computed"),
        "{still_vsr}"
    );
}

#[test]
fn still_invariant_and_missing_still_refuse_still_while_checking_others() {
    for (core_txt, needle) in [
        (COVERING_INVARIANT, "still invariant CounterInv"),
        (COVERING_MISSING_STILL, "missing `still` line"),
    ] {
        let toy = ToyClusterGate::new(core_txt);
        let (proved, log) = toy.verify_covering();
        assert!(!proved.is_proved(), "{log}");
        let still = proved.outcomes().get("Still").unwrap();
        assert_eq!(still.label(), "refused");
        assert!(still.to_string().contains(needle), "{still}");
        for other in [
            "Covers",
            "Covers_refl",
            "Covers_trans",
            "Next_covers",
            "FullIsFull_covered",
        ] {
            assert!(
                proved.outcomes().get(other).unwrap().holds(),
                "{other} should still run and pass:\n{log}"
            );
        }
    }
}

#[test]
fn covers_failure_short_circuits_and_open_axiom_fails_claim() {
    let toy = ToyClusterGate::new(COVERING_PROVED);
    toy.set_probe_override("Covers", 1, "Error: reflexivity failed\n");
    let (proved, _) = toy.verify_covering();
    assert!(!proved.is_proved());
    assert_eq!(proved.outcomes().get("Covers").unwrap().label(), "refused");
    assert_eq!(
        proved.outcomes().get("Next_covers").unwrap().label(),
        "not tried"
    );

    let toy2 = ToyClusterGate::new(COVERING_PROVED);
    toy2.set_probe_override("FullIsFull_covered", 0, "Axioms:\nbad_ax : Prop\n");
    let (p2, _) = toy2.verify_covering();
    assert!(!p2.is_proved());
    assert_eq!(
        p2.outcomes().get("FullIsFull_covered").unwrap().label(),
        "open"
    );
}

#[test]
fn covering_gate_respects_hand_override_and_refuses_missing_cluster_lib() {
    let toy = ToyClusterGate::new(COVERING_PROVED);
    let _h = toy.put(
        "examples/demo/rocq/cluster/hand/Covered_FullIsFull.v",
        "(* hand proof *)\n",
    );
    toy.reseal_siblings();
    let (proved, log) = toy.verify_covering();
    assert!(proved.is_proved(), "{log}");
    let staged = std::fs::read_to_string(
        toy.build()
            .join("covering/examples/demo/files/Covered_FullIsFull.v"),
    )
    .unwrap();
    assert_eq!(staged, "(* hand proof *)\n");

    let _bad_list = toy.put("files/covering/files.txt", "../Escape.v\n");
    let mut out = Vec::new();
    let err = toy
        .gate()
        .verify_covering(toy.example(), &mut out)
        .unwrap_err();
    assert!(
        err.to_string().contains("invalid covering file name"),
        "{err}"
    );

    let _ok_list = toy.put(
        "files/covering/files.txt",
        "Names.v\nCovers.v\nOrder.v\nNodeEq.v\nTake.v\nNext.v\nStill.v\nCovered_FullIsFull.v\n",
    );
    std::fs::remove_dir_all(toy.root().join("rocq/cluster")).unwrap();
    let mut out2 = Vec::new();
    let err2 = toy
        .gate()
        .verify_covering(toy.example(), &mut out2)
        .unwrap_err();
    assert!(err2.to_string().contains("cluster"), "{err2}");
}

#[test]
fn covering_gate_stages_extra_hand_helper_and_parses_nested_history() {
    let toy = ToyClusterGate::new(COVERING_PROVED);
    let _helper = toy.put(
        "examples/demo/rocq/cluster/hand/Helper.v",
        "(* extra helper *)\n",
    );
    let _nested = toy.put("fake/print_cluster.out", NESTED_HISTORY_PRINT_CLUSTER);
    let _rm = std::fs::remove_file(toy.root().join(ultrastate_receipts::CLUSTER));
    let (proved, log) = toy.verify_covering();
    assert!(proved.is_proved(), "{log}");
    assert!(toy.read("fake/rocq.log").contains("Helper.v"));
    let covers = toy.probe("covering", "Covers");
    assert!(
        covers.contains(
            "forall q0 : Corelib.Numbers.BinNums.Z, UltraState.Majority.Member Proof.Spec.N q0 -> forall q1 : Corelib.Numbers.BinNums.Z, Stdlib.ZArith.BinInt.Z.le Corelib.Numbers.BinNums.Z0 q1 -> forall y, Proof.Spec.votes st2 q0 q1 y <-> Proof.Spec.votes st q0 q1 y"
        ),
        "{covers}"
    );
}

#[test]
fn covering_gate_refuses_full_search_and_zero_history_cluster() {
    let toy_full = ToyClusterGate::new(
        "crate counter_core\ncluster CounterCluster\nset full\nsearch full\ninstance mkConstants 2 2\n",
    );
    let err = toy_full
        .gate()
        .verify_covering(toy_full.example(), &mut Vec::new())
        .unwrap_err();
    assert!(err.to_string().contains("search covering"), "{err}");

    let toy_empty = ToyClusterGate::new(COVERING_PROVED);
    let _p = toy_empty.put("fake/print_cluster.out", NO_HISTORY_PRINT_CLUSTER);
    let err2 = toy_empty
        .gate()
        .verify_covering(toy_empty.example(), &mut Vec::new())
        .unwrap_err();
    assert!(err2.to_string().contains("history field"), "{err2}");
}
