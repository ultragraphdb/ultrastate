// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The errors that the reading of a core's source must refuse, held to the crate's lines of
//! `conformance/refused/checks.txt`. An arm's read is refused when the walk reports it, or counts
//! the whole node as read: the check crates compare the reads with those of the specification.

use crate::types::arm_walk::{
    arm_walk_calls_tests as calls, arm_walk_places_tests as places, arm_walk_values_tests as values,
};
use crate::types::core_source::{
    core_source_guard_tests as guard, core_source_shapes_tests as shapes, core_source_tests as core,
};
use crate::utils_tests::refused_errors::{assert_listed_and_refused, Planted};

/// Each error a check must refuse, with the test that plants it.
const PLANTED: &[Planted] = &[
    (
        "the core's source",
        "a file that does not parse",
        core::a_file_that_does_not_parse_is_named,
    ),
    (
        "the core's source",
        "a static, in a module or in a function",
        guard::a_static_is_refused_in_a_module_and_in_a_function,
    ),
    (
        "the core's source",
        "a foreign function",
        guard::a_foreign_function_is_refused,
    ),
    (
        "the core's source",
        "an item that a macro gives, or a file that one includes",
        guard::an_item_a_macro_gives_is_refused,
    ),
    (
        "the core's source",
        "a trait, an extern crate or a union",
        guard::a_trait_an_extern_crate_and_a_union_are_refused,
    ),
    (
        "the core's source",
        "an attribute the generator does not print, such as cfg or path",
        guard::an_attribute_is_known,
    ),
    (
        "the core's source",
        "an import that renames an item or takes every name",
        guard::an_import_names_an_item_of_the_core,
    ),
    (
        "the core's source",
        "an import from the standard library",
        guard::an_import_from_the_standard_library_is_refused,
    ),
    (
        "the core's source",
        "an equality written by hand in place of the derived one",
        guard::equality_is_the_derived_one,
    ),
    (
        "the core's source",
        "a conversion into a type other than Event",
        guard::a_conversion_is_one_into_event,
    ),
    (
        "the core's source",
        "unsafe code",
        guard::unsafe_code_is_refused,
    ),
    (
        "the core's source",
        "a macro other than an assertion in an expression",
        guard::a_macro_is_an_assertion,
    ),
    (
        "the core's source",
        "a module whose file is not among those read",
        guard::a_module_has_its_file_among_those_given,
    ),
    (
        "the core's source",
        "a core that links the standard library",
        guard::the_root_file_is_without_the_standard_library,
    ),
    (
        "the core's source",
        "two types of one name",
        shapes::two_types_of_one_name_are_refused,
    ),
    (
        "the core's source",
        "a core without one Node of named fields",
        core::the_core_has_one_node_with_named_fields,
    ),
    (
        "the core's source",
        "a method with the name of a field that gives another value",
        shapes::a_method_with_the_name_of_a_field_gives_the_field,
    ),
    (
        "the core's source",
        "an event whose case is not the variant it holds",
        shapes::the_case_of_an_event_is_the_one_it_holds,
    ),
    (
        "the core's source",
        "a conversion into Event that changes the variant or a field",
        shapes::a_conversion_keeps_the_variant_and_every_field,
    ),
    (
        "the core's source",
        "a getter that reads two fields, takes an argument or runs several statements",
        core::a_getter_is_a_method_of_node_with_one_expression,
    ),
    (
        "the core's source",
        "a core without a step, or with two",
        core::the_core_has_one_step,
    ),
    (
        "the core's source",
        "a step that is not one match of its event",
        core::step_is_one_match_of_its_event,
    ),
    (
        "the core's source",
        "an arm of step with a guard",
        core::an_arm_of_step_has_no_guard,
    ),
    (
        "the core's source",
        "an arm of step that names no variant",
        core::an_arm_of_step_names_its_variant,
    ),
    (
        "the fields an arm of the Rust step reads",
        "a field read in a condition, a match or a guard",
        values::a_condition_reads_the_fields_it_tests,
    ),
    (
        "the fields an arm of the Rust step reads",
        "a field read in a message",
        values::a_message_reads_the_fields_it_holds,
    ),
    (
        "the fields an arm of the Rust step reads",
        "a field copied into another, or taken apart",
        values::a_field_copied_into_another_or_taken_apart_is_read,
    ),
    (
        "the fields an arm of the Rust step reads",
        "a field given in place of the step's result",
        values::an_arm_that_gives_a_field_reads_it,
    ),
    (
        "the fields an arm of the Rust step reads",
        "a field read after a block that uses the node's name for another value",
        values::an_inner_variable_hides_an_outer_one_only_in_its_block,
    ),
    (
        "the fields an arm of the Rust step reads",
        "a field read by a function the arm calls",
        calls::a_function_of_the_core_reads_what_its_body_reads,
    ),
    (
        "the fields an arm of the Rust step reads",
        "a field read in an argument of a constructor or in a closure",
        calls::a_constructor_and_an_associated_function_read_their_arguments,
    ),
    (
        "the fields an arm of the Rust step reads",
        "a field read in an assertion",
        calls::an_assertion_reads_its_condition,
    ),
    (
        "the fields an arm of the Rust step reads",
        "a field read for the key or the value of an item written, or the item itself",
        places::the_index_the_value_and_the_item_are_read_where_used,
    ),
    (
        "the fields an arm of the Rust step reads",
        "a copy of a field written in part",
        places::a_copy_of_a_field_is_read_when_written_in_part,
    ),
    (
        "the fields an arm of the Rust step reads",
        "the whole node compared, sent or passed to a method",
        values::the_whole_node_used_is_read_whole,
    ),
    (
        "the fields an arm of the Rust step reads",
        "a call of a function that the core does not define exactly once",
        calls::a_call_of_a_function_not_defined_once_reads_the_whole_node,
    ),
    (
        "the fields an arm of the Rust step reads",
        "a function that calls itself",
        calls::a_recursive_call_reads_the_whole_node,
    ),
    (
        "the fields an arm of the Rust step reads",
        "a call whose arguments do not each have a named parameter",
        calls::a_call_whose_arguments_have_no_parameters_reads_the_whole_node,
    ),
    (
        "the fields an arm of the Rust step reads",
        "a call of a closure or a variable",
        calls::a_call_of_a_value_reads_the_whole_node,
    ),
    (
        "the fields an arm of the Rust step reads",
        "an assertion whose message formats the node",
        calls::an_assertion_that_formats_a_value_reads_the_whole_node,
    ),
    (
        "the fields an arm of the Rust step reads",
        "a construct the analysis does not follow, such as a loop, a return or a struct update",
        values::a_construct_not_followed_reads_the_whole_node,
    ),
    (
        "the fields an arm of the Rust step reads",
        "a write to anything but a field of the node or an item of one",
        places::a_write_that_is_not_to_a_place_reads_the_whole_node,
    ),
    (
        "the fields an arm of the Rust step reads",
        "an item written through any function but the one known",
        places::only_the_one_function_known_gives_a_place,
    ),
    (
        "the fields an arm of the Rust step reads",
        "an item written that is not one of a field of the node",
        places::a_place_is_bound_by_some_of_a_field_of_the_node,
    ),
];

#[test]
fn every_listed_error_is_planted_and_refused() {
    assert_listed_and_refused(PLANTED);
}
