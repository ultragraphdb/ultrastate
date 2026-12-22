// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::PathBuf;

use ultrastate_tla::{MachineShape, Oracle, OracleError, Refusal, TlaModel, TlaModule, Value};

use crate::utils_tests::fixture;
use crate::utils_tests::process::in_own_process;

/// The behaviour of the machine fixture `Counter.tla`.
const BEHAVIOUR: &str = "VARIABLE held
TypeOK == held \\in Node
Init == held = InitNode
Next == \\E e \\in Event : held' = Step(held, e).node
";

/// The module `Counting`, which extends the machine `Counter` with `text`, in the folder `case`.
fn counting(case: &str, text: &str) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("machine_shape")
        .join(case);
    std::fs::create_dir_all(&folder).unwrap();
    let machine = fixture("machine/Counter.tla");
    let _bytes = std::fs::copy(machine, folder.join("Counter.tla")).unwrap();
    let text = format!("---- MODULE Counting ----\nEXTENDS Counter\n{text}====\n");
    std::fs::write(folder.join("Counting.tla"), text).unwrap();
    std::fs::write(
        folder.join("Counting.cfg"),
        "CONSTANT Max = 4\nINIT Init\nNEXT Next\n",
    )
    .unwrap();
    folder.join("Counting.tla")
}

fn read(case: &str, text: &str) -> TlaModule {
    TlaModule::read(&counting(case, text)).unwrap()
}

#[test]
fn reads_a_machine_that_states_its_behaviour() {
    let module = read("whole", BEHAVIOUR);
    assert!(MachineShape::is_in(&module));
    let shape = MachineShape::read(&module).unwrap();
    let name = |def| module.definition_name(def).to_owned();
    assert_eq!(name(shape.init()), "Init");
    assert_eq!(name(shape.next()), "Next");
    assert_eq!(name(shape.events()), "Event");
    assert_eq!(shape.node().index(), 0);
    let init = module.spec().def(shape.init()).module;
    assert_eq!(module.text_of(init, shape.initial()), Some("InitNode"));
}

#[test]
fn a_cluster_is_no_machine() {
    let cluster = TlaModule::read(&fixture("cluster_shape/ShapeCluster.tla")).unwrap();
    assert!(!MachineShape::is_in(&cluster));
    let counter = TlaModule::read(&fixture("Counter.tla")).unwrap();
    assert!(!MachineShape::is_in(&counter), "no InitNode");
}

/// What `BEHAVIOUR` with `from` replaced by `to` is refused for, and the line it names.
fn refused(case: &str, from: &str, to: &str) -> (Refusal, Option<usize>) {
    assert_eq!(BEHAVIOUR.matches(from).count(), 1, "{from}");
    let module = read(case, &BEHAVIOUR.replace(from, to));
    let error = MachineShape::read(&module).unwrap_err();
    let line = error.location().map(|location| location.line());
    (error.refusal().clone(), line)
}

#[test]
fn refuses_another_init_or_next() {
    let step = "\\E e \\in Event : held' = Step(held, e).node";
    let cases = [
        ("init_value", "held = InitNode", "held = [n |-> 1]", 5),
        ("init_form", "held = InitNode", "held \\in {InitNode}", 5),
        ("next_or", step, "\\/ UNCHANGED held", 6),
        ("next_out", "(held, e).node", "(held, e).out", 6),
        ("next_state", "Step(held, e)", "Step(InitNode, e)", 6),
        (
            "next_event",
            "Step(held, e)",
            "Step(held, [tag |-> \"Add\"])",
            6,
        ),
        ("next_events", "\\in Event", "\\in {[tag |-> \"Add\"]}", 6),
        ("next_prime", "held' =", "held =", 6),
        (
            "next_bound",
            step,
            "\\A e \\in Event : held' = Step(held, e).node",
            6,
        ),
        ("next_call", "Step(held, e).node", "InitNode", 6),
    ];
    for (case, from, to, line) in cases {
        let (refusal, at) = refused(case, from, to);
        let Refusal::MachineShape(what) = refusal else {
            panic!("{case}: {refusal}");
        };
        let named = if line == 5 {
            "Init, other"
        } else {
            "Next, other"
        };
        assert!(what.starts_with(named), "{case}: {what}");
        assert_eq!(at, Some(line), "{case}");
    }
}

#[test]
fn refuses_a_second_variable_and_a_missing_definition() {
    let (refusal, _) = refused("variables", "VARIABLE held", "VARIABLES held, more");
    let what = "another number of variables than one".to_owned();
    assert_eq!(refusal, Refusal::MachineShape(what));
    let (missing, line) = refused("no_next", "Next ==", "Other ==");
    assert_eq!(missing, Refusal::MissingDefinition("Next".to_owned()));
    assert_eq!(line, None);
}

#[test]
fn an_oracle_of_a_machine_steps_its_one_node() {
    let case = || {
        let root = counting("oracle", BEHAVIOUR);
        let model = TlaModel::load(&root.with_extension("cfg")).unwrap();
        let Err(error) = Oracle::new(&model) else {
            panic!("an InitNode without a parameter as a cluster's")
        };
        assert!(matches!(error, OracleError::Arity { definition, .. } if definition == "InitNode"));
        let oracle = Oracle::of_machine(&model).unwrap();
        let init = oracle.init_node(&Value::Int(7)).unwrap();
        assert_eq!(init.to_string(), "[n |-> 0]");
        let states = oracle.init_states().unwrap();
        assert_eq!(states.len(), 1);
        assert_eq!(oracle.successors(&states[0]).unwrap().len(), 2);
    };
    let name = "an_oracle_of_a_machine_steps_its_one_node";
    let _peak = in_own_process(module_path!(), name, case);
}
