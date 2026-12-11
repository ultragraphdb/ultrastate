// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Tests of `draw` and `check_drawing`.

/// Drawings of the test machines, held to their snapshots.
mod snapshots {

    use crate::utils_tests::charts::{every as chart, log as log_chart};
    use crate::utils_tests::kept;

    use ultrastate_statechart::{check_drawing, draw, Counts, Unhandled, View};

    #[test]
    fn the_contracts_example_is_drawn_as_the_contract_has_it() {
        let rows = log_chart::GRAPH.rows();
        assert_eq!(check_drawing(rows, &View::new(), &kept("log.txt")), Ok(()));
    }

    #[test]
    fn a_machine_of_every_kind_of_row_is_drawn() {
        let rows = chart::GRAPH.rows();
        assert_eq!(
            check_drawing(rows, &View::new(), &kept("every.txt")),
            Ok(())
        );
    }

    #[test]
    fn folded_states_hide_their_rows_and_take_the_lines_into_them() {
        let rows = chart::GRAPH.rows();
        let named = View::new().fold(&["s1"]);
        assert_eq!(check_drawing(rows, &named, &kept("every.s1.txt")), Ok(()));
        let top = View::new().level(1);
        assert_eq!(check_drawing(rows, &top, &kept("every.level1.txt")), Ok(()));
        let below = View::new().level(2);
        assert_eq!(
            check_drawing(rows, &below, &kept("every.level2.txt")),
            Ok(())
        );
        // A folded state without a row to hide is marked as any other.
        let leaves = View::new().fold(&["s21", "t"]).level(3);
        assert_eq!(
            check_drawing(rows, &leaves, &kept("every.leaves.txt")),
            Ok(())
        );
    }

    #[test]
    fn briefs_are_left_out_on_request() {
        let rows = log_chart::GRAPH.rows();
        let bare = View::new().briefs(false);
        assert_eq!(check_drawing(rows, &bare, &kept("log.bare.txt")), Ok(()));
    }

    #[test]
    fn counts_stand_after_the_lanes_and_unhandled_pairs_after_the_drawing() {
        let rows = log_chart::GRAPH.rows();
        // Row by row: the count is the row's index, but for the state
        // `scanning` and its choice's `[else]`, which were never taken; and
        // one large enough to pass its eight columns.
        let mut taken: Vec<u64> = (1..=rows.len() as u64).collect();
        taken[7] = 0;
        taken[10] = 0;
        taken[13] = 1_234_567_890;
        let pairs = vec![
            Unhandled::new("closed", "CLOSE", (0, 4), 3),
            Unhandled::new("writing", "OPEN", (3, 0), 1),
        ];
        let counts = Counts::new(taken, pairs);
        let counted = View::new().counts(&counts);
        assert_eq!(
            check_drawing(rows, &counted, &kept("log.counts.txt")),
            Ok(())
        );
    }

    #[test]
    fn a_drawing_is_lines_without_trailing_blanks_each_ended_by_a_line_feed() {
        for view in [View::new(), View::new().level(2), View::new().briefs(false)] {
            let drawn = draw(chart::GRAPH.rows(), &view);
            assert!(drawn.ends_with('\n'));
            assert!(drawn.lines().all(|line| line == line.trim_end()), "{drawn}");
            assert_eq!(drawn, draw(chart::GRAPH.rows(), &view));
        }
    }

    #[test]
    fn a_drawing_that_differs_from_its_file_is_refused_with_the_line() {
        // With the snapshots being written there is nothing to refuse.
        if std::env::var_os("ULTRASTATE_REDRAW").is_some_and(|v| v == "1") {
            return;
        }
        let rows = log_chart::GRAPH.rows();
        let other = check_drawing(rows, &View::new(), &kept("log.bare.txt"));
        let said = other.unwrap_err();
        // The lanes stand further right with the briefs: the first line.
        assert!(said.to_string().contains("its line 1 differs"), "{said}");
        assert!(said.to_string().contains("drawn: Some(\"●"), "{said}");
        assert!(said.to_string().contains("kept:  Some(\"●"), "{said}");
        let none = check_drawing(rows, &View::new(), &kept("no-such.txt"));
        assert!(none
            .unwrap_err()
            .to_string()
            .contains("ULTRASTATE_REDRAW=1"));
    }
}

/// The paper's machines, drawn.
mod paper {
    use crate::utils_tests::charts::{
        pelican as pelican_chart, qhsmtst as qhsmtst_chart, toaster as toaster_chart,
    };
    use crate::utils_tests::kept;

    use ultrastate_statechart::{check_drawing, View};

    #[test]
    fn the_papers_machines_are_drawn() {
        let all = View::new();
        let toaster = toaster_chart::GRAPH.rows();
        assert_eq!(check_drawing(toaster, &all, &kept("toaster.txt")), Ok(()));
        let pelican = pelican_chart::GRAPH.rows();
        assert_eq!(check_drawing(pelican, &all, &kept("pelican.txt")), Ok(()));
        let qhsmtst = qhsmtst_chart::GRAPH.rows();
        assert_eq!(check_drawing(qhsmtst, &all, &kept("qhsmtst.txt")), Ok(()));
    }

    #[test]
    fn the_pelican_crossing_is_drawn_as_the_papers_figure_4_folds_it() {
        // Fig. 4 has `carsEnabled` and `pedsWalk` folded: three lanes pass
        // the rail of `pedsEnabled`, and none ends on it.
        let folded = View::new().fold(&["carsEnabled", "pedsWalk"]);
        let rows = pelican_chart::GRAPH.rows();
        assert_eq!(
            check_drawing(rows, &folded, &kept("pelican.fig4.txt")),
            Ok(())
        );
    }
}

/// A snapshot that differs is refused, naming the line.
mod refused {
    use crate::utils_tests::charts::nets::ties;

    use std::path::PathBuf;
    use ultrastate_statechart::{check_drawing, draw, View};

    #[test]
    fn a_file_longer_shorter_or_ended_otherwise_is_refused_with_the_line() {
        // With the snapshots being written there is nothing to refuse.
        if std::env::var_os("ULTRASTATE_REDRAW").is_some_and(|v| v == "1") {
            return;
        }
        let rows = ties::GRAPH.rows();
        let drawn = draw(rows, &View::new());
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("chart_files");
        std::fs::create_dir_all(&dir).unwrap();
        let refused = |name: &str, text: String| {
            let path = dir.join(name);
            std::fs::write(&path, text).unwrap();
            check_drawing(rows, &View::new(), &path).unwrap_err()
        };
        let lines = drawn.lines().count();
        let longer = refused("longer.txt", format!("{drawn}one more line\n"));
        assert!(
            longer
                .to_string()
                .contains(&format!("its line {} differs", lines + 1)),
            "{longer}"
        );
        assert!(longer.to_string().contains("drawn: None"), "{longer}");
        assert!(
            longer
                .to_string()
                .contains("kept:  Some(\"one more line\\n\")"),
            "{longer}"
        );
        let shorter = refused(
            "shorter.txt",
            drawn.lines().take(2).map(|l| format!("{l}\n")).collect(),
        );
        assert!(
            shorter.to_string().contains("its line 3 differs"),
            "{shorter}"
        );
        assert!(shorter.to_string().contains("kept:  None"), "{shorter}");
        let open = refused("open.txt", drawn.trim_end().to_owned());
        assert!(
            open.to_string()
                .contains(&format!("its line {lines} differs")),
            "{open}"
        );
        let empty = refused("empty.txt", String::new());
        assert!(empty.to_string().contains("its line 1 differs"), "{empty}");
        assert!(empty.to_string().contains("kept:  None"), "{empty}");
    }
}

/// The drawing of any random graph keeps the notation's rules.
mod random {
    use crate::utils_tests::random::{coin, graph, NAMES, ROWS};
    use hegel::{generators as gs, TestCase};
    use ultrastate_statechart::{draw, to_qmodel, Counts, Kind, Outcome, View};

    /// One net's stretch of a lane, from the cell at `from`, read downward:
    /// it begins where a line turns down into the lane or on its rail, has
    /// one end on a rail, and ends where a line turns up or on the rail.
    /// Nets may follow one another in a lane without a cell between. The
    /// cell after it.
    fn net_ends(cells: &[char], from: usize) -> Option<usize> {
        let goes_on = |at: usize| matches!(cells.get(at), Some('│' | '┤' | '┘'));
        let mut rails = usize::from(matches!(cells[from], '▲' | 'H'));
        if !matches!(cells[from], '┐' | '▲' | 'H') || (rails == 1 && !goes_on(from + 1)) {
            return None;
        }
        let mut at = from + 1;
        loop {
            match cells.get(at)? {
                '│' | '┤' => {}
                // From above and from below: it goes on.
                '◆' if goes_on(at + 1) => rails += 1,
                // Into a history: from above, or from both.
                'H' if goes_on(at + 1) => rails += 1,
                'H' | '▼' => return (rails == 0).then_some(at + 1),
                '┘' => return (rails == 1).then_some(at + 1),
                _ => return None,
            }
            at += 1;
        }
    }

    /// The lane glyphs of a drawing hold together, column by column, and a
    /// line turns into a lane from its left: each net's stretch, as its lane
    /// and its first and last line.
    fn stretches(drawn: &str) -> Vec<(usize, usize, usize)> {
        let lines: Vec<Vec<char>> = drawn.lines().map(|l| l.chars().collect()).collect();
        let first = lines[0].iter().position(|&c| c == '─').unwrap() + 1;
        let widest = lines.iter().map(Vec::len).max().unwrap();
        let mut found = Vec::new();
        for column in (first..widest).step_by(2) {
            let cells: Vec<char> = lines
                .iter()
                .map(|l| l.get(column).copied().unwrap_or(' '))
                .collect();
            let mut at = 0;
            while at < cells.len() {
                if matches!(cells[at], ' ' | '═' | '─') {
                    at += 1;
                    continue;
                }
                let Some(next) = net_ends(&cells, at) else {
                    panic!("column {column}, from line {at}: {cells:?}\n{drawn}");
                };
                found.push(((column - first) / 2, at, next - 1));
                at = next;
            }
            for line in &lines {
                if matches!(line.get(column), Some('┐' | '┘' | '┤')) {
                    assert_eq!(line[column - 1], '─', "column {column}\n{drawn}");
                }
            }
        }
        found
    }

    /// Nets are placed shortest first, ties by their first line, each in the
    /// innermost lane free over its whole range: so a net in lane `k` meets,
    /// in every lane inside it, a net over its range placed before it.
    fn lanes_are_innermost(drawn: &str) {
        let found = stretches(drawn);
        let before = |(_, a, b): (usize, usize, usize), (_, c, d): (usize, usize, usize)| {
            (b - a, a) < (d - c, c)
        };
        for &net in &found {
            let (lane, first, last) = net;
            for inner in 0..lane {
                let met = found.iter().any(|&other| {
                    other.0 == inner && !(last < other.1 || first > other.2) && before(other, net)
                });
                assert!(
                    met,
                    "lane {inner} is free over lines {first} to {last}\n{drawn}"
                );
            }
        }
    }

    #[hegel::test(derandomize = true, database = None::<String>, test_cases = 400)]
    fn the_drawing_of_any_graph_holds_together_whole_and_folded(tc: TestCase) {
        let (made, states) = graph(&tc);
        let rows = made.rows();
        let whole = draw(rows, &View::new());
        // One line a row, and one turn into a lane for each row that leads
        // to a state.
        assert_eq!(whole.lines().count(), ROWS);
        let leading = rows
            .iter()
            .filter(|r| matches!(r.outcome(), Outcome::Target | Outcome::History))
            .count();
        let turns = whole
            .chars()
            .filter(|c| matches!(c, '┐' | '┘' | '┤'))
            .count();
        assert_eq!(turns, leading, "{whole}");
        // A state's rail bears an arrowhead if a transition leads to it, and
        // an `H` if one enters its history: two nets, and never one lane.
        let lanes_from = whole.lines().next().unwrap().chars().position(|c| c == '─');
        for (line, (at, row)) in whole.lines().zip(rows.iter().enumerate()) {
            if row.kind() != Kind::State {
                continue;
            }
            let into = |how: Outcome| {
                rows.iter()
                    .any(|r| r.outcome() == how && r.to() as usize == at)
            };
            let lanes: String = line.chars().skip(lanes_from.unwrap()).collect();
            let arrow = lanes.contains(['▼', '▲', '◆']);
            assert_eq!(arrow, into(Outcome::Target), "`{}`\n{whole}", row.name());
            let history = lanes.contains('H');
            assert_eq!(history, into(Outcome::History), "`{}`\n{whole}", row.name());
        }
        let folded: Vec<&str> = NAMES[..states]
            .iter()
            .copied()
            .filter(|_| coin(&tc))
            .collect();
        let counts = Counts::new((0..ROWS as u64).map(|i| i % 3).collect(), Vec::new());
        let level = 1 + tc.draw(gs::integers::<u8>().min_value(0).max_value(3));
        let views = [
            View::new(),
            View::new().briefs(false),
            View::new().fold(&folded),
            View::new().level(level),
            View::new().fold(&folded).counts(&counts),
        ];
        for (at, view) in views.iter().enumerate() {
            let drawn = draw(rows, view);
            assert_eq!(drawn, draw(rows, view), "the same bytes again");
            assert!(drawn.ends_with('\n'));
            assert!(
                drawn.lines().all(|l| !l.is_empty() && l == l.trim_end()),
                "{drawn}"
            );
            // Counts stand to the right of the lanes; the lanes are judged
            // without them.
            if at < 4 {
                lanes_are_innermost(&drawn);
            }
            let rails = drawn.lines().filter(|l| l.contains('═')).count();
            let shown = drawn.lines().count();
            assert!(rails >= 1 && rails <= states && shown <= ROWS, "{drawn}");
        }
        // The export names every state once, and a state without a row is one
        // element, closed where it opens.
        let exported = to_qmodel("Any", rows).unwrap();
        assert_eq!(exported.matches("<state name=").count(), states);
        let alone = exported
            .lines()
            .filter(|l| l.starts_with("<state ") && l.ends_with("/>"))
            .count();
        assert_eq!(exported.matches("</state>").count() + alone, states);
    }
}
