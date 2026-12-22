// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_rocq::Translation;

use crate::utils_tests::{definition, timers_rocq};

#[test]
fn test_a_step_of_a_machine_is_one_by_any_event() {
    let text = Translation::read(&timers_rocq()).unwrap().spec().unwrap();
    assert!(text.contains("Record State := mkState { table : Node }."));
    assert_eq!(
        definition(&text, "Init"),
        "Definition Init (st : State) : Prop := table st = InitNode."
    );
    assert_eq!(
        definition(&text, "Take"),
        "Definition Take (e : Event) (st st' : State) : Prop := table st' = node (Step (table st) e)."
    );
    assert_eq!(
        definition(&text, "Next"),
        "Definition Next (st st' : State) : Prop := exists e, EventOK e /\\ Take e st st'."
    );
    for of_cluster in ["LocalEventOK", "of_message", "to_of", "net"] {
        assert!(!text.contains(of_cluster), "{of_cluster}: {text}");
    }
}
