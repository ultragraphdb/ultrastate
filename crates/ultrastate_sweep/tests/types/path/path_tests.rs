// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A path's states and actions.

use ultrastate_sweep::Path;

fn path() -> Path<u8, char> {
    Path::new(vec![(0, 'a'), (1, 'b')], 2)
}

#[test]
fn holds_its_states_and_actions() {
    assert_eq!(path().len(), 2);
    assert!(!path().is_empty());
    assert!(Path::<u8, char>::new(vec![], 0).is_empty());
    assert_eq!(path().last_state(), &2);
    assert_eq!(path().steps(), &[(0, 'a'), (1, 'b')]);
    assert_eq!(path().into_states(), vec![0, 1, 2]);
    assert_eq!(path().into_actions(), vec!['a', 'b']);
    assert_eq!(
        path().into_vec(),
        vec![(0, Some('a')), (1, Some('b')), (2, None)]
    );
}

#[test]
fn displays_its_actions() {
    assert_eq!(path().to_string(), "Path[2]:\n- 'a'\n- 'b'\n");
}

#[test]
fn names_the_state_its_loop_returns_to() {
    assert_eq!(path().loop_start(), None);
    let lasso = Path::new(vec![(0, 'a'), (1, 'b'), (2, 'c')], 1).with_loop_start(1);
    assert_eq!(lasso.loop_start(), Some(1));
    assert_eq!(lasso.clone().into_states(), vec![0, 1, 2, 1]);
    assert_ne!(lasso, Path::new(vec![(0, 'a'), (1, 'b'), (2, 'c')], 1));
}

#[test]
fn displays_the_actions_of_its_loop_after_a_line_loop() {
    let lasso = Path::new(vec![(0, 'a'), (1, 'b'), (2, 'c')], 1).with_loop_start(1);
    assert_eq!(lasso.to_string(), "Path[3]:\n- 'a'\nLoop:\n- 'b'\n- 'c'\n");
    let from_start = Path::new(vec![(0, 'a')], 0).with_loop_start(0);
    assert_eq!(from_start.to_string(), "Path[1]:\nLoop:\n- 'a'\n");
}
