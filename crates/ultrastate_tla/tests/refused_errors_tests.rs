// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The errors that the checks of a specification must refuse, held to the crate's lines of
//! `conformance/refused/checks.txt`. A test that holds a model of its own runs in a child process
//! here too.

use crate::types::admission::admission_records_tests as admission;
use crate::types::model_check::{
    model_check_observed_tests as search, model_check_tests as model_check,
};
use crate::types::node_steps::node_steps_tests as node_steps;
use crate::types::obligations::{
    obligations_abstract_tests as abstraction, obligations_arms_tests as arms,
    obligations_check_tests as check, obligations_classes_tests as classes,
    obligations_joint_tests as joint, obligations_operator_tests as operator,
    obligations_pairs_tests as pairs, obligations_reads_tests as sampled_reads,
    obligations_represent_tests as represent, obligations_verdict_tests as verdict,
};
use crate::types::oracle::{
    oracle_compare_tests as compare, oracle_next_tests as next, oracle_step_tests as step,
    oracle_tests as oracle, oracle_values_tests as values,
};
use crate::types::read_analyzer::{
    read_analyzer_except_tests as read_updates, read_analyzer_tests as read_calls,
    read_analyzer_values_tests as read_values,
};
use crate::types::read_set::read_set_tests as read_set;
use crate::types::subset_check::subset_check_walk_tests as constructs;
use crate::types::tla_model::tla_model_tests as model;
use crate::types::value_key::value_key_eq_tests as keys;
use crate::utils::{
    bounded_seq_tests as bounded_seq, except_guard_tests as except_guard,
    step_capacity_tests as step_capacity,
};
use crate::utils_tests::refused_errors::{Planted, assert_listed_and_refused};

/// Each error a check must refuse, with the test that plants it.
const PLANTED: &[Planted] = &[
    (
        "loading the model",
        "a second model in a process that holds one",
        model::another_configuration_is_refused_once_a_model_is_held,
    ),
    (
        "loading the model",
        "a model whose files changed since the process first loaded it",
        model::a_model_whose_files_changed_is_refused_once_it_is_held,
    ),
    (
        "the constructs of the specification",
        "an operator whose value its arguments do not decide, such as RandomElement",
        constructs::impure_and_unbounded_standard_operators_are_refused_by_name,
    ),
    (
        "the constructs of the specification",
        "a BSeq defined otherwise than in the library's module",
        bounded_seq::any_other_definition_of_bseq_is_refused,
    ),
    (
        "the constructs of the specification",
        "a BSeq that the configuration replaces",
        step_capacity::a_replaced_bseq_is_refused_where_a_type_applies_it,
    ),
    (
        "the obligations",
        "a tag of Event that no arm tests",
        arms::a_tag_without_an_arm_is_named_where_event_declares_it,
    ),
    (
        "the obligations",
        "a tag that two arms test",
        arms::a_tag_two_arms_test_is_named_at_the_second,
    ),
    (
        "the obligations",
        "an arm for a tag that Event does not hold",
        arms::a_tag_outside_event_is_named_at_its_arm,
    ),
    (
        "the obligations",
        "an arm that tests no tag",
        arms::an_arm_that_tests_no_literal_tag_is_named_with_its_place,
    ),
    (
        "the obligations",
        "an OTHER arm",
        arms::an_other_arm_counts_as_an_arm_without_a_tag,
    ),
    (
        "the obligations",
        "an arm that gives a node outside Node",
        verdict::a_node_outside_node_names_why,
    ),
    (
        "the obligations",
        "an arm that gives a record with a field too many, or close to a sentinel and unlike it",
        admission::records_functions_and_sentinels_are_admitted_exactly,
    ),
    (
        "the obligations",
        "an arm that gives a sequence past its capacity, or with an item outside its set",
        verdict::a_sequence_field_past_its_capacity_or_its_items_fails,
    ),
    (
        "the obligations",
        "an arm that sends more messages than the outbox holds",
        verdict::more_messages_than_the_outbox_holds_fail,
    ),
    (
        "the obligations",
        "an arm that sends more messages than NodeOut holds before the configuration replaces it",
        verdict::the_outbox_is_checked_against_node_out_as_the_specification_writes_it,
    ),
    (
        "the obligations",
        "an arm that sends a message outside Message",
        verdict::a_message_outside_message_is_named,
    ),
    (
        "the obligations",
        "an arm whose value is not a record of a node and messages",
        verdict::a_value_that_is_no_step_result_fails,
    ),
    (
        "the obligations",
        "an arm whose value holds another field beside the node and the messages",
        verdict::a_step_result_with_more_fields_than_node_and_out_is_refused,
    ),
    (
        "the obligations",
        "an arm that updates a function or a sequence at a key outside its domain",
        except_guard::an_except_outside_the_domain_fails_the_arm,
    ),
    (
        "the obligations",
        "the Synod without a guard, which fails only on nodes that no run reaches",
        joint::a_missing_guard_fails_on_a_node_the_cluster_never_reaches,
    ),
    (
        "the obligations",
        "the Synod whose greatest vote is not defined where no vote was reported",
        operator::max_vote_dec_without_its_no_ballot_case_fails_in_start_polling,
    ),
    (
        "the obligations",
        "the Synod with a decree past the greatest vote, its calls abstracted",
        abstraction::a_decree_past_max_vote_dec_fails_and_the_abstraction_confirms_it,
    ),
    (
        "the obligations",
        "an arm that fails on the last combination of its calls' results alone",
        abstraction::the_last_combination_of_results_is_checked,
    ),
    (
        "the obligations",
        "a failure with the calls abstracted that the budget leaves unconfirmed",
        abstraction::an_abstracted_failure_is_reported_only_once_the_joint_check_reproduces_it,
    ),
    (
        "the obligations",
        "an operator that does not evaluate, called by an arm past the budget",
        operator::an_operator_failure_past_the_budget_is_confirmed_on_its_node_or_left_unconfirmed,
    ),
    (
        "the obligations",
        "an arm with more pairs than the budget",
        check::an_arm_that_fits_no_check_names_its_products,
    ),
    (
        "the obligations",
        "an operator with more results than the limit, called by an arm past the budget",
        check::an_operator_past_the_result_limit_is_not_abstracted,
    ),
    (
        "the fields an arm of Step reads",
        "a field that an arm reads and its read set leaves out",
        sampled_reads::a_read_removed_by_hand_is_detected,
    ),
    (
        "the fields an arm of Step reads",
        "an arm whose result the fields it reads do not decide",
        check::an_arm_whose_reads_do_not_decide_its_result_fails_the_check,
    ),
    (
        "the fields an arm of Step reads",
        "an operator whose value the fields it reads do not decide",
        sampled_reads::an_operator_whose_reads_do_not_decide_its_value_fails_the_check,
    ),
    (
        "the fields an arm of Step reads",
        "an operator that reads the event or a bound variable, taken to read the node alone",
        operator::an_operator_that_reads_more_of_steps_frame_than_s_is_not_abstracted,
    ),
    (
        "the fields an arm of Step reads",
        "a field read by the operator that the configuration puts in place of another",
        read_set::an_operator_the_configuration_replaces_is_read_through_its_replacement,
    ),
    (
        "the fields an arm of Step reads",
        "a field read in a function that a LET defines",
        read_calls::calls_are_followed_into_operators_and_function_definitions,
    ),
    (
        "the fields an arm of Step reads",
        "a field updated from its old value, or copied into another",
        read_updates::a_field_updated_in_part_is_read_unless_its_type_admits_it_part_by_part,
    ),
    (
        "the fields an arm of Step reads",
        "a field updated in a part whose other parts decide whether the node stays in Node",
        read_set::a_field_updated_in_part_below_a_sentinel_record_is_read,
    ),
    (
        "the fields an arm of Step reads",
        "the whole node placed in a field, a record or a tuple",
        read_values::s_placed_in_a_value_the_arm_reads_is_read_whole,
    ),
    (
        "the pairs of node and event",
        "a pair on which the comparison fails",
        pairs::the_first_failure_is_the_least_pair_whatever_the_threads,
    ),
    (
        "the pairs of node and event",
        "a random pair on which the comparison fails",
        pairs::a_failure_among_the_samples_ends_the_visit_at_its_arm,
    ),
    (
        "the pairs of node and event",
        "a node of an abstracted arm on which the comparison fails",
        classes::the_failure_is_at_the_least_node_whatever_the_threads,
    ),
    (
        "the pairs of node and event",
        "an arm past the budget, whose pairs cannot all be visited",
        represent::an_arm_that_fits_no_check_fails_the_visit_as_it_fails_the_check,
    ),
    (
        "the pairs of node and event",
        "an abstracted arm that keeps a part of a field alone",
        classes::an_arm_that_keeps_a_part_of_a_field_has_no_classes,
    ),
    (
        "the model check",
        "an invariant that a reachable state violates",
        search::a_violated_invariant_fails_the_observed_check,
    ),
    (
        "the model check",
        "a property []P whose P a reachable state violates",
        search::a_violated_property_of_every_state_fails_the_observed_check,
    ),
    (
        "the model check",
        "a property whose state predicate an initial state violates",
        search::a_violated_property_of_the_initial_states_fails_the_observed_check,
    ),
    (
        "the model check",
        "a property whose action a step violates",
        search::a_violated_action_property_fails_the_observed_check,
    ),
    (
        "the model check",
        "a property whose temporal part a behaviour violates",
        search::a_violated_temporal_property_fails_the_observed_check,
    ),
    (
        "the model check",
        "a deadlock, where the model checks for it",
        search::a_deadlock_fails_the_observed_check,
    ),
    (
        "the model check",
        "a step that does not evaluate in a reachable state",
        search::a_step_that_does_not_evaluate_fails_the_observed_check_as_the_plain_one,
    ),
    (
        "the model check",
        "a search whose steps are not those of Next",
        model_check::a_specification_other_than_init_and_next_is_named_and_flagged,
    ),
    (
        "the model check",
        "a search whose initial states are not those of Init alone",
        model_check::an_initial_predicate_other_than_init_is_flagged,
    ),
    (
        "the model check",
        "a search that merges states by a view",
        model_check::a_search_that_merges_states_by_a_view_is_flagged,
    ),
    (
        "the model check",
        "a search that merges states by a symmetry",
        model_check::a_search_that_merges_states_by_a_symmetry_is_flagged,
    ),
    (
        "the model check",
        "a property with a part of the model's own, taken for the refinement of another module",
        model_check::a_property_of_an_instances_definitions_names_the_module_it_refines,
    ),
    (
        "the oracle",
        "a successor that Next does not give, in place of one it gives",
        compare::a_different_successor_of_the_same_count_disagrees_and_names_both_sides,
    ),
    (
        "the oracle",
        "a missing successor",
        compare::a_missing_successor_is_named_on_the_spec_side_only,
    ),
    (
        "the oracle",
        "an initial state that Init does not give",
        compare::the_initial_state_agrees_and_another_does_not,
    ),
    (
        "the oracle",
        "a state without one of the variables",
        compare::a_state_of_the_wrong_width_is_refused,
    ),
    (
        "the oracle",
        "a node outside Node",
        step::a_node_outside_node_is_refused,
    ),
    (
        "the oracle",
        "an event outside Event",
        step::an_event_outside_event_is_refused,
    ),
    (
        "the oracle",
        "a node or an event outside its set, where one node takes several events",
        node_steps::a_node_or_event_outside_its_set_is_an_error,
    ),
    (
        "the oracle",
        "a state on which Next does not evaluate",
        next::a_malformed_state_names_next_and_the_state,
    ),
    (
        "the oracle",
        "an Init or an InitNode that does not evaluate",
        oracle::a_counter_steps_and_fails_where_its_spec_fails,
    ),
    (
        "the oracle",
        "a definition that the configuration replaces, applied as it is written",
        oracle::definitions_that_cannot_be_applied_are_refused,
    ),
    (
        "the oracle",
        "two values of kinds that cannot be compared, taken as equal",
        values::values_tla_rs_cannot_compare_are_unequal,
    ),
    (
        "the oracle",
        "two unequal values with one key",
        keys::keys_are_equal_exactly_when_values_are,
    ),
];

#[test]
fn every_listed_error_is_planted_and_refused() {
    assert_listed_and_refused(PLANTED);
}
