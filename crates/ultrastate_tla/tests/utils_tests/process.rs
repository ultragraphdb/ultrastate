// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Runs a case in a child process of this test binary, filtered to that case, for a case that
//! holds a model of its own; and the models such cases load.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use ultrastate_tla::{ObligationError, ObligationFailure, SpecPaths, TlaModel};

/// The variable that names the case a child process runs.
const CASE: &str = "ULTRASTATE_OBLIGATION_CASE";

/// A child that runs longer than this is killed and its case fails.
const DEADLINE: Duration = Duration::from_secs(300);

/// A child whose resident memory passes this, in KB, is killed and its case fails.
const MEMORY_KB: u64 = 4 << 20;

/// Runs `body` if this process is the child for the test `name` of `module`, as `module_path!`
/// gives it; otherwise runs the child, requires it to pass its one test within [`DEADLINE`] and
/// [`MEMORY_KB`], and returns its peak resident memory in MB, sampled by `ps`.
pub fn in_own_process(module: &str, name: &str, body: impl FnOnce()) -> u64 {
    let module = module.split_once("::").map_or("", |(_, inner)| inner);
    if std::env::var(CASE).as_deref() == Ok(name) {
        body();
        return 0;
    }
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([&format!("{module}::{name}"), "--exact", "--include-ignored"])
        .args(["--nocapture", "--test-threads=1"])
        .env(CASE, name)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut out_pipe = child.stdout.take().unwrap();
    let mut err_pipe = child.stderr.take().unwrap();
    let out = std::thread::spawn(move || read_all(&mut out_pipe));
    let err = std::thread::spawn(move || read_all(&mut err_pipe));
    let mut peak_kb = 0;
    let started = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if started.elapsed() > DEADLINE {
            child.kill().unwrap();
            panic!("{name} ran past {DEADLINE:?}");
        }
        peak_kb = peak_kb.max(resident_kb(child.id()));
        if peak_kb > MEMORY_KB {
            child.kill().unwrap();
            panic!("{name} passed {} MB", MEMORY_KB >> 10);
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let (stdout, stderr) = (out.join().unwrap(), err.join().unwrap());
    assert!(status.success(), "{name}:\n{stdout}\n{stderr}");
    assert!(stdout.contains("1 passed"), "{name} did not run:\n{stdout}");
    peak_kb / 1024
}

fn read_all(pipe: &mut impl Read) -> String {
    let mut text = String::new();
    let _bytes = pipe.read_to_string(&mut text).unwrap();
    text
}

/// The resident memory of process `pid` in KB, as `ps` reports it; 0 once it has exited.
fn resident_kb(pid: u32) -> u64 {
    let output = Command::new("ps")
        .args(["-o", "rss=", "-p", &pid.to_string()])
        .output()
        .unwrap();
    String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse()
        .unwrap_or(0)
}

/// The model of the obligations fixture `name`, from `name.cfg`.
pub fn fixture_model(name: &str) -> TlaModel {
    let config = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/obligations")
        .join(format!("{name}.cfg"));
    TlaModel::load(&config).unwrap()
}

/// Writes `text` to `file` by renaming a whole file into its place: a case that runs twice at
/// once writes the same text, and neither run reads a part of it.
pub fn write_whole(file: &Path, text: impl AsRef<[u8]>) {
    static WRITTEN: AtomicU32 = AtomicU32::new(0);
    let written = WRITTEN.fetch_add(1, Ordering::Relaxed);
    let part = file.with_extension(format!("{}_{written}", std::process::id()));
    std::fs::write(&part, text).unwrap();
    std::fs::rename(&part, file).unwrap();
}

/// The Synod priest at `n` priests, ballots `0..=ballot` and decrees `0..=decree`, with each
/// text of `edits` replaced once, in a folder of its own for `case`.
pub fn synod(case: &str, edits: &[(&str, &str)], n: u32, ballot: u32, decree: u32) -> TlaModel {
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/paxos/paxos_single");
    let paths = SpecPaths::read(&example).unwrap();
    let mut text = std::fs::read_to_string(paths.spec().join("SynodPriest.tla")).unwrap();
    for (from, to) in edits {
        assert_eq!(text.matches(from).count(), 1, "{from}");
        text = text.replace(from, to);
    }
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("obligations")
        .join(case);
    std::fs::create_dir_all(&folder).unwrap();
    write_whole(&folder.join("SynodPriest.tla"), text);
    let root = "---- MODULE SynodModel ----\nEXTENDS SynodPriest\n====\n";
    write_whole(&folder.join("SynodModel.tla"), root);
    let config = format!(
        "CONSTANTS\n  N = {n}\n  MaxBallot = {ballot}\n  MaxDecree = {decree}\n  Buggy = FALSE\n"
    );
    write_whole(&folder.join("SynodModel.cfg"), config);
    TlaModel::load(&folder.join("SynodModel.cfg")).unwrap()
}

/// The failure inside `result`.
pub fn failure<T: std::fmt::Debug>(result: Result<T, ObligationError>) -> ObligationFailure {
    match result {
        Err(ObligationError::Failed(failure)) => *failure,
        other => panic!("no failure: {other:?}"),
    }
}
