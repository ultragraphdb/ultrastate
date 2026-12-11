// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Tests of the drawing's plan: nets and their lanes.

use crate::utils_tests::charts::nets::{above, hidden, inner, ties, touching, Cx, Ev, Sig};
use crate::utils_tests::kept;
use ultrastate_statechart::{check_drawing, View};

#[test]
fn two_nets_that_meet_on_a_rail_take_two_lanes() {
    let rows = touching::GRAPH.rows();
    assert_eq!(
        check_drawing(rows, &View::new(), &kept("nets.touching.txt")),
        Ok(())
    );
    let mut cx = Cx::default();
    let mut m = touching::Touching::start(&mut cx);
    assert!(m.dispatch(&mut cx, &Ev(Sig::X)).is_some());
    assert_eq!(m.leaf(), touching::State::q);
}

#[test]
fn nets_of_one_length_take_their_lanes_in_the_order_of_their_first_rows() {
    let rows = ties::GRAPH.rows();
    assert_eq!(
        check_drawing(rows, &View::new(), &kept("nets.ties.txt")),
        Ok(())
    );
    // A folded state with no row to hide is marked as any other.
    let folded = View::new().fold(&["q"]);
    assert_eq!(
        check_drawing(rows, &folded, &kept("nets.ties.q.txt")),
        Ok(())
    );
    let mut cx = Cx::default();
    let mut m = ties::Ties::start(&mut cx);
    assert!(m.dispatch(&mut cx, &Ev(Sig::Z)).is_some());
    assert_eq!(m.leaf(), ties::State::y);
}

#[test]
fn a_transition_into_the_history_of_a_hidden_state_joins_the_folded_states_net() {
    let rows = hidden::GRAPH.rows();
    let folded = View::new().fold(&["a"]);
    assert_eq!(
        check_drawing(rows, &folded, &kept("nets.hidden.txt")),
        Ok(())
    );
    let mut cx = Cx::default();
    let mut m = hidden::Hidden::start(&mut cx);
    assert!(m.dispatch(&mut cx, &Ev(Sig::X)).is_some());
    assert!(m.dispatch(&mut cx, &Ev(Sig::B)).is_some());
    assert_eq!(m.leaf(), hidden::State::c);
}

#[test]
fn a_net_takes_the_innermost_lane_free_over_its_range() {
    // The net into `c` (rows 5 to 10) fits in lane 1, beside the net into
    // `a`, and in lane 0, below the net into `b`: it takes lane 0.
    let rows = inner::GRAPH.rows();
    assert_eq!(
        check_drawing(rows, &View::new(), &kept("nets.inner.txt")),
        Ok(())
    );
    let mut cx = Cx::default();
    let mut m = inner::Inner::start(&mut cx);
    assert!(m.dispatch(&mut cx, &Ev(Sig::X)).is_some());
    assert!(m.dispatch(&mut cx, &Ev(Sig::Z)).is_some());
    assert_eq!(m.leaf(), inner::State::c);
}

#[test]
fn a_net_into_a_history_bears_an_h_from_above_and_from_below() {
    let rows = above::GRAPH.rows();
    assert_eq!(
        check_drawing(rows, &View::new(), &kept("nets.above.txt")),
        Ok(())
    );
    let folded = View::new().fold(&["p"]);
    assert_eq!(
        check_drawing(rows, &folded, &kept("nets.above.p.txt")),
        Ok(())
    );
    let mut cx = Cx::default();
    let mut m = above::Above::start(&mut cx);
    assert!(m.dispatch(&mut cx, &Ev(Sig::X)).is_some());
    assert_eq!(m.leaf(), above::State::q);
}
