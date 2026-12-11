// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Tests of `to_qmodel`.

/// Names the format takes and refuses.
mod names {
    use crate::utils_tests::charts::nets::shapes;

    use ultrastate_statechart::{to_qmodel, Graph, Outcome};

    /// One state, `s`, entered by the machine's initial transition.
    const ONE: Graph<2> = Graph::<2>::new().top("s", "").place("s", "").checked();

    #[test]
    fn a_raw_machine_name_is_exported_without_its_r_hash() {
        let made = to_qmodel("r#loop", ONE.rows()).unwrap();
        assert!(
            made.contains("<class name=\"loop\" super=\"QHsm\">"),
            "{made}"
        );
        assert!(made.contains("The machine loop,"), "{made}");
        assert!(!made.contains("r#"), "{made}");
    }

    #[test]
    fn a_name_the_format_does_not_take_is_refused() {
        let rows = shapes::GRAPH.rows();
        let said = to_qmodel("A<B> & \"C\" ]]>", rows).unwrap_err();
        assert!(
            said.to_string().contains("is no name of the QModel format"),
            "{said}"
        );
        assert!(to_qmodel("9lives", rows).is_err());
        assert!(to_qmodel("_ok9", rows).is_ok());
        // A signal's name: one the format does not take, and the format's own
        // trigger of any signal, alone or beside another.
        let signalled = |triggers: &'static [&'static str]| {
            let graph = Graph::<3>::new()
                .top("a", "")
                .place("a", "")
                .on(triggers, Outcome::Internal, "", "")
                .checked();
            to_qmodel("M", graph.rows())
        };
        assert_eq!(signalled(&["OK_1"]).map(|_| ()), Ok(()));
        let unicode = signalled(&["ÉTÉ"]).unwrap_err();
        assert!(
            unicode.to_string().contains("`ÉTÉ` is no name"),
            "{unicode}"
        );
        assert!(signalled(&["r#A-B"]).is_err());
        for triggers in [&["CATCH_ALL"][..], &["X", "CATCH_ALL"], &["r#CATCH_ALL"]] {
            let refused = signalled(triggers).unwrap_err();
            assert!(
                refused
                    .to_string()
                    .contains("`CATCH_ALL` is the QModel format's trigger"),
                "{refused}"
            );
        }
    }
}

/// What the format has no like for, in its terms.
mod terms {
    use crate::utils_tests::charts::nets::{shapes, Cx, Ev, Sig};
    use crate::utils_tests::kept;

    use ultrastate_statechart::to_qmodel;

    #[test]
    fn what_the_format_has_no_like_for_is_exported_in_its_terms() {
        let rows = shapes::GRAPH.rows();
        let made = to_qmodel("Shapes", rows).unwrap();
        let path = kept("nets.shapes.qmodel");
        if std::env::var_os("ULTRASTATE_REDRAW").is_some_and(|v| v == "1") {
            std::fs::write(&path, &made).unwrap();
        }
        assert_eq!(std::fs::read_to_string(&path).unwrap(), made);
        // The machine does what the export says: a guard that holds leaves
        // `X` to the parent, and a choice of `[else]` alone is its outcome.
        let mut cx = Cx {
            holds: true,
            ..Cx::default()
        };
        let mut m = shapes::Shapes::start(&mut cx);
        let passed = m.dispatch(&mut cx, &Ev(Sig::X));
        assert_eq!(passed, Some(shapes::GRAPH.find("a", "X", &[])));
        assert_eq!(m.leaf(), shapes::State::b);
        let mut again = shapes::Shapes::start(&mut cx);
        assert!(again.dispatch(&mut cx, &Ev(Sig::W)).is_some());
        assert_eq!(cx.ran, ["first", "second"]);
        // `K` with the guard holding: the choice under it leaves the event to
        // the parent on both branches, and no state above names it.
        let mut third = shapes::Shapes::start(&mut cx);
        assert_eq!(third.dispatch(&mut cx, &Ev(Sig::K)), None);
        cx.holds = false;
        assert!(third.dispatch(&mut cx, &Ev(Sig::K)).is_some());
        assert_eq!(third.leaf(), shapes::State::b);
    }
}

/// The test machines and the paper's, exported and held to their files.
mod exports {

    use crate::utils_tests::charts::{
        every as chart, log as log_chart, pelican as pelican_chart, qhsmtst as qhsmtst_chart,
        toaster as toaster_chart,
    };
    use crate::utils_tests::kept;

    use ultrastate_statechart::to_qmodel;

    /// The export of a machine against the file kept of it.
    fn check_export(name: &str, rows: &[ultrastate_statechart::Row], file: &str) {
        let path = kept(file);
        let made = to_qmodel(name, rows).unwrap();
        if std::env::var_os("ULTRASTATE_REDRAW").is_some_and(|v| v == "1") {
            std::fs::write(&path, &made).unwrap();
        }
        assert_eq!(std::fs::read_to_string(&path).unwrap(), made, "{file}");
    }

    #[test]
    fn a_machine_is_exported_as_a_qmodel_file() {
        check_export("Log", log_chart::GRAPH.rows(), "log.qmodel");
        check_export("Every", chart::GRAPH.rows(), "every.qmodel");
    }

    #[test]
    fn the_papers_machines_are_exported() {
        for (name, rows, file) in [
            ("ToastOven", toaster_chart::GRAPH.rows(), "toaster.qmodel"),
            ("Pelican", pelican_chart::GRAPH.rows(), "pelican.qmodel"),
            ("QHsmTst", qhsmtst_chart::GRAPH.rows(), "qhsmtst.qmodel"),
        ] {
            let path = kept(file);
            let made = to_qmodel(name, rows).unwrap();
            if std::env::var_os("ULTRASTATE_REDRAW").is_some_and(|v| v == "1") {
                std::fs::write(&path, &made).unwrap();
            }
            assert_eq!(std::fs::read_to_string(&path).unwrap(), made, "{file}");
        }
    }
}
