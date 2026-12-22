// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_rocq::Translation;

use crate::utils_tests::{definition, timers_rocq};

#[test]
fn test_the_successors_of_a_machine_are_one_for_each_event() {
    let text = Translation::read(&timers_rocq()).unwrap().exec().unwrap();
    let events = definition(&text, "EventX");
    for event in ["Arm a1 a2", "Disarm a1", "Expire a1"] {
        assert!(events.contains(event), "{events}");
    }
    assert!(definition(&text, "nextX").ends_with("map (fun e => takeX e sx) EventX."));
    for theorem in ["EventX_ok", "init_ok", "next_sound", "next_complete"] {
        assert!(text.contains(&format!(" {theorem} : ")), "{theorem}");
    }
}
