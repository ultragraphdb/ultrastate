// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The comparison and the trial of a single machine.

use std::path::{Path, PathBuf};

use ultrastate_rocq::Translation;

use crate::utils_tests::rocq::{compile, compiled_library, has_rocq};
use crate::utils_tests::{copied_timers, replace_in, replaced, rocq_gen, scratch};

/// `rocq_gen --cases` run on the folder `rocq`: the folder of the cases, and what it printed.
fn cases(scratch: &Path, rocq: &Path) -> (PathBuf, String) {
    let out = scratch.join("cases");
    let output = rocq_gen(&[Path::new("--cases"), &out, rocq]);
    let printed = String::from_utf8_lossy(&output.stdout).into_owned();
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{error}");
    (out, printed)
}

/// `spec`, `exec` and the cases of the folder `cases` in the new folder `at`, and the files to
/// compile in order.
fn folder(at: &Path, texts: &(String, String), cases: &Path) -> (PathBuf, Vec<String>) {
    std::fs::create_dir_all(at).unwrap();
    std::fs::write(at.join("Spec.v"), &texts.0).unwrap();
    std::fs::write(at.join("Exec.v"), &texts.1).unwrap();
    let mut names = Vec::new();
    for entry in std::fs::read_dir(cases).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_str().unwrap().to_owned();
        if name.ends_with(".v") {
            let _bytes = std::fs::copy(&path, at.join(&name)).unwrap();
            names.push(name);
        }
    }
    names.sort();
    let mut files = vec!["Spec.v".to_owned(), "Exec.v".to_owned()];
    files.append(&mut names);
    (at.to_path_buf(), files)
}

fn texts(rocq: &Path) -> (String, String) {
    let translation = Translation::read(rocq).unwrap();
    (translation.spec().unwrap(), translation.exec().unwrap())
}

#[test]
fn test_every_step_of_a_machine_is_compared() {
    let scratch = scratch("machine_cases");
    let (_, printed) = cases(&scratch, &copied_timers(&scratch));
    // 4^2 * 4 * 2 nodes by 11 events, and 3^3 * 3 * 2 by 11.
    for part in [
        "Two.cfg: InitNode 1, ",
        "Step 1408, ",
        "Step 1782, ",
        "undefined 0",
    ] {
        assert!(printed.contains(part), "{part}: {printed}");
    }
}

#[test]
fn test_the_trial_names_the_event_that_breaks_a_conjunct() {
    let rocq = copied_timers(&scratch("machine_trial"));
    replace_in(
        &rocq.join("TimersInvariant.tla"),
        "       /\\ NoneEarlier\n",
        "       /\\ NoneEarlier\n       /\\ table.first > 0\n",
    );
    let output = rocq_gen(&[&rocq]);
    let refusal = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(!output.status.success());
    assert!(
        refusal.contains("broken by Arm from the state"),
        "{refusal}"
    );
    assert!(refusal.contains("table.first > 0"), "{refusal}");
}

/// The table of timers with two more events, one without fields and one of the tag of a message,
/// in the folder `scratch`; returns its `rocq` folder.
fn with_more_events(scratch: &Path) -> PathBuf {
    let wider = copied_timers(scratch);
    let spec = wider.join("../spec/Timers.tla");
    let expire = "    \\cup [tag : {\"Expire\"}, now : Time]\n";
    let events = format!(
        "{expire}    \\cup [tag : {{\"Reset\"}}]\n    \\cup [tag : {{\"Expired\"}}, slot : Slot]\n"
    );
    replace_in(&spec, expire, &events);
    let arm = "    [] e.tag = \"Expire\" -> AtTime(s, e.now)\n";
    let arms = format!(
        "{arm}    [] e.tag = \"Reset\" -> Quiet(InitNode)\n    [] e.tag = \"Expired\" -> Disarmed(s, e.slot)\n"
    );
    replace_in(&spec, arm, &arms);
    wider
}

/// `plain` with an error planted: a reversed test in `Step`, another `InitNode`, an event missing
/// from `Spec.v`, and a number in place of a constant.
fn planted_errors(plain: &(String, String)) -> [(String, String); 4] {
    let step = (
        replaced(&plain.0, "if t <? first s then t", "if first s <? t then t"),
        plain.1.clone(),
    );
    let initial = (
        replaced(
            &plain.0,
            "(fun _ => Never) Never true",
            "(fun _ => Never) Never false",
        ),
        plain.1.clone(),
    );
    let event = (
        replaced(
            &plain.0,
            "  | Disarm a1 => Slot a1\n",
            "  | Disarm a1 => False\n",
        ),
        plain.1.clone(),
    );
    let bound = (
        replaced(
            &plain.0,
            "  | Expire a1 => 0 <= a1 <= MaxTime\n",
            "  | Expire a1 => 0 <= a1 <= 1\n",
        ),
        replaced(
            &plain.1,
            "[Expire a1]) (zr 0 MaxTime)",
            "[Expire a1]) (zr 0 1)",
        ),
    );
    [step, initial, event, bound]
}

#[test]
fn rocq_accepts_a_machine_and_refuses_its_planted_errors() {
    if !has_rocq("rocq_accepts_a_machine_and_refuses_its_planted_errors") {
        return;
    }
    let scratch = scratch("machine_planted");
    let lib = compiled_library(&scratch);
    let rocq = copied_timers(&scratch.join("plain"));
    let plain = texts(&rocq);
    let (of_plain, _) = cases(&scratch.join("plain"), &rocq);
    let wider = with_more_events(&scratch.join("wider"));
    let (of_wider, _) = cases(&scratch.join("wider"), &wider);

    let [step, initial, event, bound] = planted_errors(&plain);
    let planted = [
        ("none", &plain, &of_plain, None),
        ("wider", &texts(&wider), &of_wider, None),
        ("a reversed test in Step", &step, &of_plain, Some("Three_")),
        ("another InitNode", &initial, &of_plain, Some("Three_start")),
        (
            "an event missing from Spec.v",
            &event,
            &of_plain,
            Some("Exec.v"),
        ),
        (
            "a number in place of a constant",
            &bound,
            &of_plain,
            Some("Two_states"),
        ),
    ];
    let folders = planted.iter().map(|(name, texts, cases, _)| {
        let (at, files) = folder(&scratch.join(name.replace(' ', "_")), texts, cases);
        ((*name).to_owned(), at, files)
    });
    let compiled = compile(&lib, folders.collect());
    for (name, _, _, refuser) in &planted {
        let refused = compiled[*name].refused.as_deref();
        let output = &compiled[*name].output;
        match refuser {
            None => assert_eq!(refused, None, "{name}: {output}"),
            Some(file) => assert!(
                refused.is_some_and(|refused| refused.starts_with(file)),
                "{name}: refused by {refused:?}\n{output}"
            ),
        }
    }
}
