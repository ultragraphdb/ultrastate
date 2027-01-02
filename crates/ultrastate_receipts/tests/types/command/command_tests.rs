// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::{Path, PathBuf};

use ultrastate_receipts::{Command, Kind, Source, Targets, USAGE};

use crate::utils_tests::ToyCheckout;

fn args(text: &str) -> Vec<String> {
    text.split(' ')
        .filter(|arg| !arg.is_empty())
        .map(str::to_owned)
        .collect()
}

fn parse(text: &str, cwd: &Path) -> Command {
    Command::parse(&args(text), cwd).unwrap()
}

fn refused(text: &str) -> String {
    Command::parse(&args(text), Path::new("/"))
        .unwrap_err()
        .to_string()
}

#[test]
fn the_root_is_given_anywhere_or_found_above() {
    let checkout = ToyCheckout::new();
    let root = checkout.root().to_path_buf();
    let below = root.join("examples/toy");
    assert_eq!(
        parse("check", &below),
        Command::Check {
            root: root.clone(),
            library: None
        }
    );
    assert_eq!(
        parse("--root ../.. check", &below),
        Command::Check {
            root: below.join("../.."),
            library: None
        }
    );
    assert_eq!(
        parse("check --root /r", &below),
        Command::Check {
            root: PathBuf::from("/r"),
            library: None
        }
    );
    let error = Command::parse(&args("check"), Path::new("/"))
        .unwrap_err()
        .to_string();
    assert_eq!(
        error,
        "no --root, and no folder `conformance` at or above this one"
    );
}

#[test]
fn each_command_with_its_paths_taken_from_the_folder_it_runs_in() {
    let cwd = Path::new("/c");
    assert_eq!(
        parse("--root r stale", cwd),
        Command::Stale {
            root: cwd.join("r"),
            targets: Targets::Stale,
            library: None
        }
    );
    assert_eq!(
        parse("--root r stale --targets proofs", cwd),
        Command::Stale {
            root: cwd.join("r"),
            targets: Targets::Proofs,
            library: None
        }
    );
    assert_eq!(
        parse("--root /r adopt kept", cwd),
        Command::Adopt {
            root: PathBuf::from("/r"),
            folder: cwd.join("kept")
        }
    );
    assert_eq!(
        parse("--root /r status /a/b.md", cwd),
        Command::Status {
            root: PathBuf::from("/r"),
            file: PathBuf::from("/a/b.md"),
            library: None
        }
    );
    let proof = Command::WriteProof {
        root: PathBuf::from("/r"),
        example: cwd.join("e"),
        modules: vec!["A".to_owned(), "B".to_owned()],
        print: true,
    };
    assert_eq!(
        parse("--root /r write proof e --module A --print --module B", cwd),
        proof
    );
    let bare = Command::WriteProof {
        root: PathBuf::from("/r"),
        example: cwd.join("e"),
        modules: Vec::new(),
        print: false,
    };
    assert_eq!(parse("--root /r write proof e", cwd), bare);
}

#[test]
fn the_sources_of_a_named_record_in_order() {
    let cwd = Path::new("/c");
    let text = "--root /r write named o.md --file Module:A.tla=s/A.tla --core c=out/c --value Version:v=1=2 \
                --text Row:R=a:b --pin tlapm";
    let sources = vec![
        Source::File(Kind::Module, "A.tla".to_owned(), cwd.join("s/A.tla")),
        Source::Core("c".to_owned(), cwd.join("out/c")),
        Source::Value(Kind::Version, "v".to_owned(), "1=2".to_owned()),
        Source::Text(Kind::Row, "R".to_owned(), "a:b".to_owned()),
        Source::Pin("tlapm".to_owned()),
    ];
    assert_eq!(
        parse(text, cwd),
        Command::WriteNamed {
            root: PathBuf::from("/r"),
            file: Some(cwd.join("o.md")),
            sources
        }
    );
    let printed = Command::WriteNamed {
        root: PathBuf::from("/r"),
        file: None,
        sources: Vec::new(),
    };
    assert_eq!(parse("--root /r write named -", cwd), printed);
    let spaced: Vec<String> = [
        "--root",
        "/r",
        "write",
        "named",
        "-",
        "--value",
        "Refused errors:x=1",
    ]
    .map(str::to_owned)
    .to_vec();
    let one = vec![Source::Value(
        Kind::RefusedErrors,
        "x".to_owned(),
        "1".to_owned(),
    )];
    assert_eq!(
        Command::parse(&spaced, cwd).unwrap(),
        Command::WriteNamed {
            root: PathBuf::from("/r"),
            file: None,
            sources: one
        }
    );
}

#[test]
fn a_command_line_it_does_not_take() {
    for text in [
        "--root /r unknown",
        "--root /r",
        "--root /r check more",
        "--root /r adopt",
        "--root /r write proof",
        "--root /r write other x",
        "--root /r status a b",
    ] {
        assert_eq!(refused(text), USAGE, "{text}");
    }
    assert_eq!(refused("check --root"), "--root needs a value");
    assert_eq!(
        refused("--root /r stale --targets"),
        "--targets needs a value"
    );
    assert_eq!(
        refused("--root /r stale --targets some"),
        "--targets takes stale, all, proofs, rocq, cores or clusters, not `some`"
    );
    assert_eq!(
        refused("--root /r stale more"),
        format!("unknown argument `more`\n{USAGE}")
    );
    assert_eq!(
        refused("--root /r write proof e --module"),
        "--module needs a value"
    );
    assert_eq!(
        refused("--root /r write proof e x"),
        format!("unknown argument `x`\n{USAGE}")
    );
}

#[test]
fn a_source_it_does_not_take() {
    let cases = [
        ("--file", "--file needs a value"),
        ("--file A.tla", "`A.tla` is not KIND:NAME=VALUE"),
        ("--file Crate:A=b", "`Crate` is no kind"),
        ("--file Module:A", "`Module:A` has no `=`"),
        ("--core c", "`c` has no `=`"),
        ("--value Version:v", "`Version:v` has no `=`"),
        ("--text Row", "`Row` is not KIND:NAME=VALUE"),
        ("--other x", &format!("unknown argument `--other`\n{USAGE}")),
    ];
    for (sources, error) in cases {
        assert_eq!(
            refused(&format!("--root /r write named - {sources}")),
            error,
            "{sources}"
        );
    }
}

#[test]
fn the_command_that_prints_the_pins() {
    let (cwd, root) = (Path::new("/c"), PathBuf::from("/r"));
    assert_eq!(
        parse("pins --root /r", cwd),
        Command::Pins {
            root: root.clone(),
            tools: Vec::new()
        }
    );
    assert_eq!(
        parse("pins tlapm --root /r", cwd),
        Command::Pins {
            root,
            tools: vec!["tlapm".to_owned()]
        }
    );
}

#[test]
fn the_shared_library_of_the_commands_that_compare() {
    let (cwd, root) = (Path::new("/c"), PathBuf::from("/r"));
    let library = Some(cwd.join("lib"));
    assert_eq!(
        parse("--root /r check --library lib", cwd),
        Command::Check {
            root: root.clone(),
            library: library.clone()
        }
    );
    assert_eq!(
        parse("--root /r --library lib stale --targets rocq", cwd),
        Command::Stale {
            root: root.clone(),
            targets: Targets::Rocq,
            library: library.clone()
        }
    );
    assert_eq!(
        parse("--root /r status --library lib a.md", cwd),
        Command::Status {
            root,
            file: cwd.join("a.md"),
            library
        }
    );
    for text in ["adopt kept", "stale --rows", "pins", ""] {
        assert_eq!(
            refused(&format!("--root /r --library lib {text}")),
            "--library goes with check, stale, status, gate and names rocq",
            "{text}"
        );
    }
    assert_eq!(
        refused("--root /r check --library"),
        "--library needs a value"
    );
}

#[test]
fn the_commands_that_seal_and_name() {
    let (cwd, root) = (Path::new("/c"), PathBuf::from("/r"));
    assert_eq!(
        parse("--root /r stale --rows", cwd),
        Command::StaleRows { root: root.clone() }
    );
    assert_eq!(
        parse("--root /r seal -", cwd),
        Command::Seal {
            root: root.clone(),
            file: None
        }
    );
    assert_eq!(
        parse("--root /r seal out/a.md", cwd),
        Command::Seal {
            root: root.clone(),
            file: Some(cwd.join("out/a.md"))
        }
    );
    assert_eq!(
        parse("--root /r names scheduled", cwd),
        Command::NamesScheduled { root: root.clone() }
    );
    assert_eq!(
        parse("--root /r names model e M.cfg", cwd),
        Command::NamesModel {
            root: root.clone(),
            example: cwd.join("e"),
            configuration: "M.cfg".to_owned(),
            core: None,
            covering: false,
        }
    );
    assert_eq!(
        parse("--root /r names model e M.cfg --core m=e/.receipt/m", cwd),
        Command::NamesModel {
            root: root.clone(),
            example: cwd.join("e"),
            configuration: "M.cfg".to_owned(),
            core: Some(("m".to_owned(), cwd.join("e/.receipt/m"))),
            covering: false,
        }
    );
    for text in [
        "--root /r seal",
        "--root /r seal a b",
        "--root /r names model e",
        "--root /r names",
    ] {
        assert_eq!(refused(text), USAGE, "{text}");
    }
    assert_eq!(
        refused("--root /r names model e M.cfg --core m"),
        "`m` has no `=`"
    );
    assert_eq!(
        refused("--root /r names model e M.cfg --core"),
        "--core needs a value"
    );
    assert_eq!(
        refused("--root /r names model e M.cfg x"),
        format!("unknown argument `x`\n{USAGE}")
    );
    assert_eq!(
        refused("--root /r stale --rows x"),
        format!("unknown argument `--rows`\n{USAGE}")
    );
}

#[test]
fn names_model_with_covering_flag() {
    let cwd = Path::new("/w");
    let root = PathBuf::from("/r");
    assert_eq!(
        parse("--root /r names model e M.cfg --covering", cwd),
        Command::NamesModel {
            root,
            example: cwd.join("e"),
            configuration: "M.cfg".to_owned(),
            core: None,
            covering: true,
        }
    );
}

#[test]
fn gate_core_cli_grammar_and_refusals() {
    let cwd = Path::new("/c");
    let self_test = parse("--root /r gate --core --self-test", cwd);
    assert!(matches!(self_test, Command::GateCoreSelfTest { .. }));

    let valid = parse(
        "--root /r gate --core lease --files fdir --rustc /bin/rustc --build bdir --rocq rocq --jobs 2 --memory-mb 512 --seconds 30",
        cwd,
    );
    assert!(matches!(
        valid,
        Command::GateCore { ref folder, .. } if folder == &cwd.join("lease")
    ));

    let refused_cases = [
        (
            "--root /r gate --core lease",
            "gate --core requires --files DIR",
        ),
        (
            "--root /r gate --core a b --files fdir",
            "gate --core takes one folder",
        ),
        (
            "--root /r gate --core --self-test lease",
            "gate --core --self-test takes no folder and no --files",
        ),
        (
            "--root /r gate --core --self-test --files fdir",
            "gate --core --self-test takes no folder and no --files",
        ),
        (
            "--root /r gate --core lease --files fdir --only L",
            "gate --core does not take --only",
        ),
        (
            "--root /r gate --core lease --files fdir --cases cdir",
            "gate --core does not take --cases",
        ),
        (
            "--root /r gate lease --files fdir",
            "--files goes with --core, --covering, --states, or --cluster",
        ),
        ("--root /r gate lease --rustc r", "--rustc goes with --core"),
    ];
    for (cmd, expected) in refused_cases {
        assert_eq!(refused(cmd), expected, "{cmd}");
    }
}
