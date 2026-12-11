// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Tests of machines declared with `statechart!`: what they do, by example and against the interpreter of their rows.

/// The lamp: a history's default, and a generic context.
mod lamp {
    use crate::utils_tests::charts::lamp::{Ev, Lamp, Light, Sig, State, GRAPH};

    #[test]
    fn a_history_with_nothing_remembered_takes_its_default() {
        let mut cx: Lamp<Vec<&'static str>> = Lamp::default();
        let mut m = Light::start(&mut cx);
        assert_eq!(m.leaf(), State::off);
        assert!(cx.log.is_empty());
        // Never entered: the history's default, not the initial transition.
        assert!(m.dispatch(&mut cx, &Ev(Sig::Switch)).is_some());
        assert_eq!(cx.log, ["lit", "full"]);
        assert_eq!(m.leaf(), State::bright);
    }

    #[test]
    fn a_history_remembers_across_an_exit() {
        let mut cx: Lamp<Vec<&'static str>> = Lamp::default();
        let mut m = Light::start(&mut cx);
        for sig in [Sig::Switch, Sig::Turn, Sig::Switch] {
            assert!(m.dispatch(&mut cx, &Ev(sig)).is_some());
        }
        assert_eq!(m.leaf(), State::off);
        cx.log.clear();
        assert!(m.dispatch(&mut cx, &Ev(Sig::Switch)).is_some());
        assert_eq!(cx.log, ["lit", "dimmed"]);
        assert_eq!(m.leaf(), State::dim);
        // A signal `off` does not name.
        assert!(m.dispatch(&mut cx, &Ev(Sig::Switch)).is_some());
        assert_eq!(m.dispatch(&mut cx, &Ev(Sig::Turn)), None);
    }

    #[test]
    fn a_row_of_two_signals_is_one_row_taken_by_either() {
        let mut cx: Lamp<Vec<&'static str>> = Lamp::default();
        let mut m = Light::start(&mut cx);
        assert!(m.dispatch(&mut cx, &Ev(Sig::Switch)).is_some());
        assert_eq!(m.leaf(), State::bright);
        let by_tap = m.dispatch(&mut cx, &Ev(Sig::Tap));
        assert_eq!(m.leaf(), State::dim);
        assert_eq!(by_tap, Some(GRAPH.find("bright", "Tap", &[])));
        assert_eq!(by_tap, Some(GRAPH.find("bright", "Turn", &[])));
        let label = GRAPH.label(GRAPH.find("bright", "Tap", &[])).to_string();
        assert_eq!(label, "bright.Turn");
        // `dim` names `Turn` alone.
        assert_eq!(m.dispatch(&mut cx, &Ev(Sig::Tap)), None);
    }
}

/// The contract's example machine.
mod example {
    use crate::utils_tests::charts::log as log_chart;
    use crate::utils_tests::charts::log::{Core, Ev, Log, Sig, State};

    #[test]
    fn the_examples_machine_runs_as_it_is_drawn() {
        let mut cx = Core::default();
        let mut log = Log::start(&mut cx);
        assert_eq!(log.leaf(), State::closed);
        let graph = &log_chart::GRAPH;
        let open = log.dispatch(&mut cx, &Ev(Sig::OPEN, false));
        assert_eq!(open, Some(graph.find("closed", "OPEN", &[])));
        assert_eq!((log.leaf(), cx.opened), (State::scanning, 1));
        let taken = log.dispatch(&mut cx, &Ev(Sig::ENTRY_READ, true));
        assert_eq!(
            taken,
            Some(graph.find("scanning", "ENTRY_READ", &["chain_holds"]))
        );
        assert_eq!((log.leaf(), cx.entries), (State::scanning, 1));
        let done = log.dispatch(&mut cx, &Ev(Sig::ENTRY_READ, false));
        assert_eq!(done, Some(graph.find("scanning", "ENTRY_READ", &["else"])));
        assert_eq!(log.leaf(), State::writing);
        let synced = log.dispatch(&mut cx, &Ev(Sig::SYNCED, false));
        assert_eq!(synced, Some(graph.find("writing", "SYNCED", &[])));
        assert_eq!(cx.flushed, 1);
        // `FAIL` is `open`'s, taken from `writing`.
        let failed = log.dispatch(&mut cx, &Ev(Sig::FAIL, false));
        assert_eq!(failed, Some(graph.find("open", "FAIL", &[])));
        assert_eq!(log.leaf(), State::closed);
        assert_eq!(log.dispatch(&mut cx, &Ev(Sig::CLOSE, false)), None);
    }
}

/// The paper's machines: QHsmTst against QP's log, the toaster, the PELICAN crossing.
mod paper {
    use crate::utils_tests::charts::{
        pelican as pelican_chart, qhsmtst as qhsmtst_chart, toaster as toaster_chart,
    };

    /// What QP's `QHsm` displays for an event, as this crate orders it: QP
    /// runs a transition's action in the source, before any exit, and this crate
    /// runs it between the exits and the entries.
    fn reordered(qp: &str) -> Vec<&str> {
        let mut said: Vec<&str> = qp.split(';').filter(|s| !s.is_empty()).collect();
        let exits = said
            .iter()
            .skip(1)
            .take_while(|s| s.ends_with("-EXIT"))
            .count();
        said[..=exits].rotate_left(1);
        said
    }

    /// The log of QP's `qhsmtst` example, verbatim and in its order: the file
    /// `posix-win32/qhsmtst/log.txt` of
    /// <https://github.com/QuantumLeaps/qpc-examples> (commit `48dcbd5a`,
    /// 2026-12-06), written by QP 8.1.5 for the events its `main.c`
    /// dispatches. Its first line names the version, its second is what
    /// starting displayed, and each line after it is an event's signal and
    /// what dispatching it displayed.
    const QP_LOG: &str = "QHsmTst example, QP 8.1.5
top-INIT;s-ENTRY;s2-ENTRY;s2-INIT;s21-ENTRY;s211-ENTRY;
A:s21-A;s211-EXIT;s21-EXIT;s21-ENTRY;s21-INIT;s211-ENTRY;
B:s21-B;s211-EXIT;s211-ENTRY;
D:s211-D;s211-EXIT;s21-INIT;s211-ENTRY;
E:s-E;s211-EXIT;s21-EXIT;s2-EXIT;s1-ENTRY;s11-ENTRY;
I:s1-I;
F:s1-F;s11-EXIT;s1-EXIT;s2-ENTRY;s21-ENTRY;s211-ENTRY;
I:s2-I;
I:s-I;
F:s2-F;s211-EXIT;s21-EXIT;s2-EXIT;s1-ENTRY;s11-ENTRY;
A:s1-A;s11-EXIT;s1-EXIT;s1-ENTRY;s1-INIT;s11-ENTRY;
B:s1-B;s11-EXIT;s11-ENTRY;
D:s1-D;s11-EXIT;s1-EXIT;s-INIT;s1-ENTRY;s11-ENTRY;
D:s11-D;s11-EXIT;s1-INIT;s11-ENTRY;
E:s-E;s11-EXIT;s1-EXIT;s1-ENTRY;s11-ENTRY;
G:s11-G;s11-EXIT;s1-EXIT;s2-ENTRY;s21-ENTRY;s211-ENTRY;
H:s211-H;s211-EXIT;s21-EXIT;s2-EXIT;s-INIT;s1-ENTRY;s11-ENTRY;
H:s11-H;s11-EXIT;s1-EXIT;s-INIT;s1-ENTRY;s11-ENTRY;
C:s1-C;s11-EXIT;s1-EXIT;s2-ENTRY;s2-INIT;s21-ENTRY;s211-ENTRY;
G:s21-G;s211-EXIT;s21-EXIT;s2-EXIT;s1-ENTRY;s1-INIT;s11-ENTRY;
C:s1-C;s11-EXIT;s1-EXIT;s2-ENTRY;s2-INIT;s21-ENTRY;s211-ENTRY;
C:s2-C;s211-EXIT;s21-EXIT;s2-EXIT;s1-ENTRY;s1-INIT;s11-ENTRY;";

    /// A signal of `qhsmtst` by its letter in QP's log.
    fn signal(letter: &str) -> qhsmtst_chart::Sig {
        use qhsmtst_chart::Sig;
        match letter {
            "A" => Sig::A,
            "B" => Sig::B,
            "C" => Sig::C,
            "D" => Sig::D,
            "E" => Sig::E,
            "F" => Sig::F,
            "G" => Sig::G,
            "H" => Sig::H,
            "I" => Sig::I,
            other => panic!("no signal `{other}` in QP's log"),
        }
    }

    #[test]
    fn qhsmtst_displays_what_qp_displays_but_for_the_actions_place() {
        use qhsmtst_chart::{Ev, QHsmTst, Sig, State, Tst};
        let mut lines = QP_LOG.lines();
        assert_eq!(lines.next(), Some("QHsmTst example, QP 8.1.5"));
        let mut cx = Tst::default();
        let mut m = QHsmTst::start(&mut cx);
        let started = lines.next().unwrap_or_default();
        assert_eq!(cx.out, started.split_terminator(';').collect::<Vec<_>>());
        let mut events = 0;
        for (at, line) in lines.enumerate() {
            let (letter, qp) = line.split_once(':').unwrap();
            let signal = signal(letter);
            cx.out.clear();
            let taken = m.dispatch(&mut cx, &Ev(signal));
            assert!(taken.is_some(), "event {at}, {signal:?}");
            assert_eq!(cx.out, reordered(qp), "event {at}, {signal:?}");
            events += 1;
        }
        assert_eq!(events, 21);
        assert_eq!(m.leaf(), State::s11);
        // After QP's log: `D` in `s11` with `foo` clear is left to `s1`, which
        // takes it to `s` and sets `foo`; with `foo` set, `s11` takes it to
        // `s1` and clears it. `s1` meets `D` only with `foo` clear: its
        // `[else] pass` is never taken.
        assert!(!cx.foo);
        let by_s1 = Some(qhsmtst_chart::GRAPH.find("s1", "D", &["no_foo"]));
        let by_s11 = Some(qhsmtst_chart::GRAPH.find("s11", "D", &["foo"]));
        assert_eq!(m.dispatch(&mut cx, &Ev(Sig::D)), by_s1);
        assert!(cx.foo);
        assert_eq!(m.dispatch(&mut cx, &Ev(Sig::D)), by_s11);
        assert!(!cx.foo);
        assert_eq!(m.dispatch(&mut cx, &Ev(Sig::D)), by_s1);
        assert!(cx.foo);
        cx.foo = true;
        cx.out.clear();
        assert_eq!(
            m.dispatch(&mut cx, &Ev(Sig::D)),
            Some(qhsmtst_chart::GRAPH.find("s11", "D", &["foo"]))
        );
    }

    #[test]
    fn the_toaster_heats_opens_and_closes_into_its_history() {
        use toaster_chart::{Ev, Oven, Sig, State, Toaster};
        let mut cx = Oven::default();
        let mut m = Toaster::start(&mut cx);
        assert_eq!(cx.out, ["door-Closed", "toaster-Off"]);
        let said = |toaster: &mut Toaster, oven: &mut Oven, signal: Sig| {
            oven.out.clear();
            assert!(toaster.dispatch(oven, &Ev(signal)).is_some(), "{signal:?}");
            oven.out.clone()
        };
        assert_eq!(said(&mut m, &mut cx, Sig::TOAST), ["heater-On", "toasting"]);
        assert_eq!(
            said(&mut m, &mut cx, Sig::OPEN),
            ["heater-Off", "door-Open,lamp-On"]
        );
        // Into the history of `doorClosed`: `heating`, and by its initial
        // transition to `toasting`.
        let back = [
            "lamp-Off",
            "door-Closed",
            "heater-On",
            "heating-init",
            "toasting",
        ];
        assert_eq!(said(&mut m, &mut cx, Sig::CLOSE), back);
        assert_eq!(m.leaf(), State::toasting);
        // From `doorClosed` to a state two below it: `heating` is left and
        // entered, `doorClosed` neither.
        assert_eq!(
            said(&mut m, &mut cx, Sig::BAKE),
            ["heater-Off", "heater-On", "baking"]
        );
        assert_eq!(
            said(&mut m, &mut cx, Sig::OFF),
            ["heater-Off", "toaster-Off"]
        );
        assert_eq!(said(&mut m, &mut cx, Sig::OPEN), ["door-Open,lamp-On"]);
        assert_eq!(
            said(&mut m, &mut cx, Sig::CLOSE),
            ["lamp-Off", "door-Closed", "toaster-Off"]
        );
        assert_eq!(m.leaf(), State::off);
        assert_eq!(m.dispatch(&mut cx, &Ev(Sig::CLOSE)), None);
    }

    #[test]
    fn the_pelican_crossing_goes_round_and_comes_back_from_offline_where_it_was() {
        use pelican_chart::{Crossing, Ev, Pelican, Sig, State, GRAPH};
        let mut cx = Crossing::default();
        let mut m = Pelican::start(&mut cx);
        let start = [
            "subscribe",
            "cars RED, peds DONT_WALK",
            "cars GREEN",
            "carsGreenNoPed",
        ];
        assert_eq!(cx.out, start);
        let said = |pelican: &mut Pelican, crossing: &mut Crossing, signal: Sig| {
            crossing.out.clear();
            assert!(
                pelican.dispatch(crossing, &Ev(signal)).is_some(),
                "{signal:?}"
            );
            crossing.out.clone()
        };
        assert_eq!(
            said(&mut m, &mut cx, Sig::PEDS_WAITING),
            ["carsGreenPedWait"]
        );
        assert_eq!(
            said(&mut m, &mut cx, Sig::TIMEOUT),
            ["disarm", "cars YELLOW"]
        );
        assert_eq!(
            said(&mut m, &mut cx, Sig::TIMEOUT),
            ["disarm", "cars RED", "peds WALK"]
        );
        assert_eq!(said(&mut m, &mut cx, Sig::TIMEOUT), ["disarm", "pedsFlash"]);
        // Twice two flashes and one: the light is on for an even count.
        for shown in [
            "peds DONT_WALK",
            "peds BLANK",
            "peds DONT_WALK",
            "peds BLANK",
        ] {
            assert_eq!(said(&mut m, &mut cx, Sig::TIMEOUT), [shown]);
        }
        cx.out.clear();
        let last = m.dispatch(&mut cx, &Ev(Sig::TIMEOUT));
        assert_eq!(
            last,
            Some(GRAPH.find("pedsFlash", "TIMEOUT", &["more", "on"]))
        );
        assert_eq!((cx.flashes, m.leaf()), (0, State::pedsFlash));
        let round = ["disarm", "peds DONT_WALK", "cars GREEN", "carsGreenNoPed"];
        assert_eq!(said(&mut m, &mut cx, Sig::TIMEOUT), round);
        assert_eq!(said(&mut m, &mut cx, Sig::TIMEOUT), ["carsGreenInt"]);
        assert_eq!(
            said(&mut m, &mut cx, Sig::OFF),
            ["disarm", "cars RED", "offline"]
        );
        assert_eq!(
            said(&mut m, &mut cx, Sig::TIMEOUT),
            ["cars BLANK, peds BLANK"]
        );
        // Into the deep history of `operational`: the leaf it was in.
        let back = [
            "disarm",
            "cars RED, peds DONT_WALK",
            "cars GREEN",
            "carsGreenInt",
        ];
        assert_eq!(said(&mut m, &mut cx, Sig::ON), back);
        assert_eq!(m.leaf(), State::carsGreenInt);
    }
}

/// Every test machine against the interpreter of its rows.
mod interpreted {
    use crate::utils_tests::interp::Interp;
    use crate::utils_tests::worlds::{Deep, Every, Lamp, Log, Pelican, QHsmTst, Subject, Toaster};
    use hegel::{generators as gs, TestCase};
    use ultrastate_statechart::Tran;

    /// One run of the machine `S` beside the interpreter.
    fn held<S: Subject>(tc: &TestCase) {
        S::reset();
        let rows = S::rows();
        let (mut real_cx, mut model_cx) = (S::Cx::default(), S::Cx::default());
        let mut real = S::start(&mut real_cx);
        let mut model = Interp::start(rows, &mut model_cx);
        assert_eq!(S::leaf(&real), model.leaf_name());
        assert_eq!(format!("{real_cx:?}"), format!("{model_cx:?}"));
        let steps = tc.draw(gs::integers::<u32>().min_value(0).max_value(60));
        for step in 0..steps {
            let bits = tc.draw(gs::integers::<u8>());
            S::shake(&mut real_cx, bits);
            S::shake(&mut model_cx, bits);
            let signal = tc.draw(
                gs::integers::<usize>()
                    .min_value(0)
                    .max_value(S::signals() - 1),
            );
            let (name, ev) = S::event(signal, tc.draw(gs::booleans()));
            let before = model.leaf_name();
            let took = S::dispatch(&mut real, &mut real_cx, &ev).map(Tran::row);
            let should = model.dispatch(&mut model_cx, name, &ev);
            assert_eq!(took, should, "step {step}: `{name}` in `{before}`");
            assert_eq!(
                S::leaf(&real),
                model.leaf_name(),
                "step {step}: `{name}` in `{before}`"
            );
            assert_eq!(
                format!("{real_cx:?}"),
                format!("{model_cx:?}"),
                "step {step}: `{name}` in `{before}`"
            );
            assert!(model.active_is_the_path_to_the_leaf());
        }
        // Counter by counter.
        let counted = S::counted();
        assert_eq!(counted.rows(), model.counts);
        let pairs: Vec<(&str, &str, u64)> = counted
            .unhandled()
            .iter()
            .map(|u| (u.leaf(), u.signal(), u.count()))
            .collect();
        let mut should: Vec<(usize, &str, u64)> = model
            .unhandled
            .iter()
            .map(|((leaf, signal), count)| (*leaf, signal.as_str(), *count))
            .collect();
        // In model order of the leaf, then by the signal's index.
        should.sort_by_key(|&(leaf, signal, _)| {
            let index = (0..S::signals()).find(|&i| S::event(i, false).0 == signal);
            (leaf, index)
        });
        let named: Vec<(&str, &str, u64)> = should
            .iter()
            .map(|&(leaf, signal, count)| (rows[leaf].name(), signal, count))
            .collect();
        assert_eq!(pairs, named);
    }

    #[hegel::test(derandomize = true, database = None::<String>, test_cases = 600)]
    fn the_machine_of_every_kind_does_what_its_rows_say(tc: TestCase) {
        held::<Every>(&tc);
    }

    #[hegel::test(derandomize = true, database = None::<String>, test_cases = 300)]
    fn the_lamp_does_what_its_rows_say(tc: TestCase) {
        held::<Lamp>(&tc);
    }

    #[hegel::test(derandomize = true, database = None::<String>, test_cases = 300)]
    fn the_log_does_what_its_rows_say(tc: TestCase) {
        held::<Log>(&tc);
    }

    #[hegel::test(derandomize = true, database = None::<String>, test_cases = 300)]
    fn the_toaster_does_what_its_rows_say(tc: TestCase) {
        held::<Toaster>(&tc);
    }

    #[hegel::test(derandomize = true, database = None::<String>, test_cases = 600)]
    fn the_pelican_crossing_does_what_its_rows_say(tc: TestCase) {
        held::<Pelican>(&tc);
    }

    #[hegel::test(derandomize = true, database = None::<String>, test_cases = 600)]
    fn qhsmtst_does_what_its_rows_say(tc: TestCase) {
        held::<QHsmTst>(&tc);
    }

    #[hegel::test(derandomize = true, database = None::<String>, test_cases = 200)]
    fn the_machine_at_the_limits_does_what_its_rows_say(tc: TestCase) {
        held::<Deep>(&tc);
    }
}
