// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Fake `rocq` and `rustc` harness for pure-Rust `CoreGate` unit tests.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use ultrastate_receipts::{Caps, CoreGate, CoreProved, RocqGate, RocqProof, ROCQ, RUST};

use super::Scratch;

/// Default `Print Proof.Spec.*` output mimicking a single-machine `lease`-shaped spec.
pub const LEASE_PRINT_SPEC: &str = "\
Record Node : Set := mkNode { now : Corelib.Numbers.BinNums.Z;  holder : Corelib.Numbers.BinNums.Z;  deadline : Corelib.Numbers.BinNums.Z }.

Arguments Proof.Spec.mkNode (now holder deadline)%_Z_scope
Inductive Event : Set :=  Tick : Corelib.Numbers.BinNums.Z -> Proof.Spec.Event | Acquire : Corelib.Numbers.BinNums.Z -> Proof.Spec.Event | Release : Corelib.Numbers.BinNums.Z -> Proof.Spec.Event.

Record NodeOut : Set := mkOut { node : Proof.Spec.Node;  out : Corelib.Init.Datatypes.list Proof.Spec.Grant }.

Assumptions =
  fun C : Proof.Spec.Constants =>
  0 < Proof.Spec.Clients C /\\ 0 < Proof.Spec.Duration C.

Proof.Spec.InitNode
     : Proof.Spec.Node
Module Proof.Spec := Struct Record Constants : Set := mkConstants { Clients : Corelib.Numbers.BinNums.Z;  Duration : Corelib.Numbers.BinNums.Z;  Drift : Corelib.Numbers.BinNums.Z;  MaxTime : Corelib.Numbers.BinNums.Z }. Definition Clients : Proof.Spec.Constants -> Corelib.Numbers.BinNums.Z. Definition NodeOK : Proof.Spec.Constants -> Proof.Spec.Node -> Prop. Definition GrantOK : Proof.Spec.Constants -> Proof.Spec.Grant -> Prop. Definition EventOK : Proof.Spec.Constants -> Proof.Spec.Event -> Prop. Definition InitNode : Proof.Spec.Node. Definition Step : Proof.Spec.Constants -> Proof.Spec.Node -> Proof.Spec.Event -> Proof.Spec.NodeOut. Definition Assumptions : Proof.Spec.Constants -> Prop. End
";

/// Minimal valid standalone `Cargo.toml` for `lease_core`.
pub const CLEAN_MANIFEST: &str = "\
[workspace]

[package]
name = \"lease_core\"
edition = \"2021\"
version = \"0.1.0\"
";

/// Minimal valid `src/lib.rs` with `#![no_std]` and `#![forbid(unsafe_code)]`.
pub const CLEAN_LIB_RS: &str = "\
#![no_std]
#![forbid(unsafe_code)]

mod step;

pub struct Node {
    pub(crate) now: i8,
    pub(crate) holder: i8,
    pub(crate) deadline: i8,
}

pub enum Event {
    Tick { time: i8 },
    Acquire { client: i8 },
    Release { client: i8 },
}

pub struct NodeOut {
    pub(crate) node: Node,
    pub(crate) out: Option<i8>,
}

pub use step::step;
";

/// Minimal valid `src/step.rs` matching `lease` read sets.
pub const CLEAN_STEP_RS: &str = "\
use crate::{Event, Node, NodeOut};

pub fn step(s: Node, e: Event) -> NodeOut {
    match e {
        Event::Tick { time } => {
            if s.now < time {
                let mut r = s;
                r.now = time;
                NodeOut { node: r, out: None }
            } else {
                NodeOut { node: s, out: None }
            }
        }
        Event::Acquire { client } => {
            let _ = (s.now, s.holder, s.deadline, client);
            NodeOut { node: s, out: None }
        }
        Event::Release { client } => {
            if s.holder == client {
                let mut r = s;
                r.holder = -1;
                r.deadline = 0;
                NodeOut { node: r, out: None }
            } else {
                NodeOut { node: s, out: None }
            }
        }
    }
}
";

/// Minimal `src/bin/check.rs` using `std` (must be excluded from `CoreSource::parse`).
pub const CLEAN_CHECK_RS: &str = "\
use std::fs;
fn main() {
    println!(\"std bin allowed\");
    let _ = fs::metadata(\".\");
}
";

/// Generated `Domain_read.v` for `lease`.
pub const LEASE_DOMAIN_READ: &str = "\
Lemma Domain_read_Node : forall (s : Node),
  NodeOK s <-> (0 <= now s <= 100 /\\ (0 <= holder s <= 1 \\/ holder s = -1) /\\ 0 <= deadline s <= 110).
Proof. intros. Qed.
";

/// Generated `Step_index.v` for `lease`.
pub const LEASE_STEP_INDEX: &str = "\
Lemma Step_index : True.
Proof. exact I. Qed.
";

/// Generated `Step_reads_Tick.v` for `lease` (reads `now` only).
pub const LEASE_READS_TICK: &str = "\
Lemma Step_reads_Tick : forall (s t : Node) (a_time : Z),
  NodeOK s -> NodeOK t -> EventOK (Tick a_time) ->
  now s = now t ->
  out (Step s (Tick a_time)) = out (Step t (Tick a_time)) /\\
  now (node (Step s (Tick a_time))) = now (node (Step t (Tick a_time))) /\\
  kept_or_same (holder s) (holder (node (Step s (Tick a_time)))) (holder t) (holder (node (Step t (Tick a_time)))) /\\
  kept_or_same (deadline s) (deadline (node (Step s (Tick a_time)))) (deadline t) (deadline (node (Step t (Tick a_time)))).
Proof. intros. Qed.
";

/// Generated `Step_reads_Acquire.v` for `lease` (reads `now`, `holder`, `deadline`).
pub const LEASE_READS_ACQUIRE: &str = "\
Lemma Step_reads_Acquire : forall (s t : Node) (a_client : Z),
  NodeOK s -> NodeOK t -> EventOK (Acquire a_client) ->
  now s = now t ->
  holder s = holder t ->
  deadline s = deadline t ->
  out (Step s (Acquire a_client)) = out (Step t (Acquire a_client)) /\\
  now (node (Step s (Acquire a_client))) = now (node (Step t (Acquire a_client))) /\\
  holder (node (Step s (Acquire a_client))) = holder (node (Step t (Acquire a_client))) /\\
  deadline (node (Step s (Acquire a_client))) = deadline (node (Step t (Acquire a_client))).
Proof. intros. Qed.
";

/// Generated `Step_reads_Release.v` for `lease` (reads `holder` only).
pub const LEASE_READS_RELEASE: &str = "\
Lemma Step_reads_Release : forall (s t : Node) (a_client : Z),
  NodeOK s -> NodeOK t -> EventOK (Release a_client) ->
  holder s = holder t ->
  out (Step s (Release a_client)) = out (Step t (Release a_client)) /\\
  kept_or_same (now s) (now (node (Step s (Release a_client)))) (now t) (now (node (Step t (Release a_client)))) /\\
  holder (node (Step s (Release a_client))) = holder (node (Step t (Release a_client))) /\\
  kept_or_same (deadline s) (deadline (node (Step s (Release a_client)))) (deadline t) (deadline (node (Step t (Release a_client)))).
Proof. intros. Qed.
";

/// Generated `Cover_Tick.v` (`cover2` over `holder` and `deadline`).
pub const LEASE_COVER_TICK: &str = "\
Lemma Cover_Tick : forall (s : Node) (a_time : Z),
  NodeOK s -> EventOK (Tick a_time) ->
  exists c c', In c (map fst Cases_Tick.cases_Tick) /\\ In c' (map fst Cases_Tick.cases_Tick) /\\
    snd c = Tick a_time /\\ now (fst c) = now s /\\
    snd c' = Tick a_time /\\ now (fst c') = now s /\\
    holder (fst c) <> holder (fst c') /\\ deadline (fst c) <> deadline (fst c').
Proof. intros. Qed.
";

/// Generated `Cover_Acquire.v` (`cover1`).
pub const LEASE_COVER_ACQUIRE: &str = "\
Lemma Cover_Acquire : forall (s : Node) (a_client : Z),
  NodeOK s -> EventOK (Acquire a_client) ->
  exists c, In c (map fst Cases_Acquire.cases_Acquire) /\\
    snd c = Acquire a_client /\\ now (fst c) = now s /\\ holder (fst c) = holder s /\\ deadline (fst c) = deadline s.
Proof. intros. Qed.
";

/// Generated `Cover_Release.v` (`cover2` over `now` and `deadline`).
pub const LEASE_COVER_RELEASE: &str = "\
Lemma Cover_Release : forall (s : Node) (a_client : Z),
  NodeOK s -> EventOK (Release a_client) ->
  exists c c', In c (map fst Cases_Release.cases_Release) /\\ In c' (map fst Cases_Release.cases_Release) /\\
    snd c = Release a_client /\\ holder (fst c) = holder s /\\
    snd c' = Release a_client /\\ holder (fst c') = holder s /\\
    now (fst c) <> now (fst c') /\\ deadline (fst c) <> deadline (fst c').
Proof. intros. Qed.
";

/// A scratch checkout with fake `rocq` and `rustc` executables for pure-Rust `CoreGate` tests.
pub struct ToyCoreGate {
    scratch: Scratch,
    example: PathBuf,
    files: PathBuf,
    build: PathBuf,
    fake_rocq: PathBuf,
    fake_rustc: PathBuf,
    arms: Vec<String>,
}

impl ToyCoreGate {
    /// Creates a `lease`-shaped core checkout with a valid sibling `rocq/rocq.receipt.md`.
    pub fn new() -> Self {
        let scratch = Scratch::new();
        let root = scratch.root();
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(2)
            .unwrap();
        seed_lease_files(&scratch, repo);

        let fake_rocq = write_exec(&scratch, "fake/rocq.sh", &fake_rocq_script(root));
        let fake_rustc = write_exec(&scratch, "fake/rustc.sh", &fake_rustc_script(root));

        let example = root.join("examples/demo");
        let build = root.join("build");
        let files = root.join("files");

        // Seal a genuine Current sibling rocq.receipt.md using RocqGate with fake_rocq.
        let mut log = Vec::new();
        let status = RocqGate::new(root)
            .with_build(&build)
            .with_rocq(&fake_rocq)
            .with_jobs(1, Caps::default())
            .run(std::slice::from_ref(&example), &mut log)
            .unwrap();
        assert_eq!(status, 0, "{}", String::from_utf8_lossy(&log));

        Self {
            scratch,
            example,
            files,
            build,
            fake_rocq,
            fake_rustc,
            arms: vec![
                "Tick".to_owned(),
                "Acquire".to_owned(),
                "Release".to_owned(),
            ],
        }
    }

    pub fn root(&self) -> &Path {
        self.scratch.root()
    }

    pub fn example(&self) -> &Path {
        &self.example
    }

    pub fn put(&self, rel: &str, text: &str) {
        let _p = self.scratch.put(rel, text);
    }

    pub fn set_arms(&mut self, arms: &[&str]) {
        self.arms = arms.iter().map(|s| (*s).to_owned()).collect();
        self.put("fake/arms.txt", &format!("{}\n", arms.join("\n")));
    }

    pub fn set_probe_override(&self, stem: &str, exit_code: u8, output: &str) {
        let key = format!("fake/override_{stem}.txt");
        let code_key = format!("fake/override_{stem}.code");
        self.put(&key, output);
        self.put(&code_key, &exit_code.to_string());
    }

    pub fn gate(&self) -> CoreGate {
        CoreGate::new(self.root())
            .with_build(&self.build)
            .with_files(&self.files)
            .with_rocq(&self.fake_rocq)
            .with_rustc(&self.fake_rustc)
            .with_expected_refused("# stub refused list\n")
            .with_jobs(1, Caps::default())
    }

    pub fn verify_result(&self) -> Result<(CoreProved, String), ultrastate_receipts::ReceiptError> {
        let mut out = Vec::new();
        let proved = self.gate().verify(&self.example, &mut out)?;
        Ok((proved, String::from_utf8_lossy(&out).into_owned()))
    }

    pub fn verify(&self) -> (CoreProved, String) {
        self.verify_result().unwrap()
    }

    pub fn run(&self) -> (u8, String) {
        let mut out = Vec::new();
        let code = self.gate().run(&self.example, &mut out).unwrap();
        (code, String::from_utf8_lossy(&out).into_owned())
    }

    pub fn probe(&self, name: &str) -> String {
        let path = self
            .build
            .join(format!("core/examples/demo/probes/{name}.v"));
        fs::read_to_string(path).unwrap()
    }
}

fn seed_lease_files(scratch: &Scratch, repo: &Path) {
    let rocq_text = fs::read_to_string(repo.join(ROCQ)).unwrap();
    for (rel, text) in [
        ("rocq-version", "9.3.1\n"),
        (RocqProof::AXIOMS, ""),
        (RUST, "# stub refused list\n"),
        (ROCQ, rocq_text.as_str()),
        ("rocq/lib/Lib.v", "(* lib *)\n"),
        ("rocq/step/Step.v", "(* step *)\n"),
        (
            "examples/demo/rocq/proof.txt",
            "source rocq\nproperty OneHolder\n",
        ),
        ("examples/demo/rocq/Spec.v", "(* spec *)\n"),
        ("examples/demo/rocq/Safety.v", "(* safety *)\n"),
        ("examples/demo/rocq/Witness.v", "(* witness *)\n"),
        (
            "examples/demo/rocq/core.txt",
            "crate lease_core\ninstance mkConstants 2 10 3 100\n",
        ),
        ("examples/demo/out/lease_core/Cargo.toml", CLEAN_MANIFEST),
        ("examples/demo/out/lease_core/src/lib.rs", CLEAN_LIB_RS),
        ("examples/demo/out/lease_core/src/step.rs", CLEAN_STEP_RS),
        (
            "examples/demo/out/lease_core/src/bin/check.rs",
            CLEAN_CHECK_RS,
        ),
        ("files/lemmas/Names.v", "(* names *)\n"),
        ("files/lemmas/Step_closed.v", "(* step_closed *)\n"),
        ("files/lemmas/Domain_read.v", LEASE_DOMAIN_READ),
        ("files/lemmas/Step_index.v", LEASE_STEP_INDEX),
        ("files/lemmas/Step_reads_Tick.v", LEASE_READS_TICK),
        ("files/lemmas/Step_reads_Acquire.v", LEASE_READS_ACQUIRE),
        ("files/lemmas/Step_reads_Release.v", LEASE_READS_RELEASE),
        ("files/lemmas/Cover_Tick.v", LEASE_COVER_TICK),
        ("files/lemmas/Cover_Acquire.v", LEASE_COVER_ACQUIRE),
        ("files/lemmas/Cover_Release.v", LEASE_COVER_RELEASE),
        ("fake/print_spec.out", LEASE_PRINT_SPEC),
        ("fake/print_of_message.out", ""),
        ("fake/arms.txt", "Tick\nAcquire\nRelease\n"),
        ("fake/overrides.txt", ""),
    ] {
        let _p = scratch.put(rel, text);
    }
}

fn write_exec(scratch: &Scratch, rel: &str, content: &str) -> PathBuf {
    let path = scratch.put(rel, content);
    let mut perms = fs::metadata(&path).unwrap().permissions();
    perms.set_mode(0o755);
    fs::set_permissions(&path, perms).unwrap();
    path
}

fn fake_rocq_script(root: &Path) -> String {
    let fake_dir = root.join("fake");
    format!(
        "#!/bin/sh\n\
         FAKE='{fake}'\n\
         if [ \"$1\" = \"--version\" ]; then\n\
           echo 'The Rocq Prover, version 9.3.1'\n\
           exit 0\n\
         fi\n\
         if [ \"$1\" = \"dep\" ]; then\n\
           shift\n\
           while [ $# -gt 0 ]; do\n\
             case \"$1\" in\n\
               -Q) shift 3 ;;\n\
               *) echo \"${{1%.v}}.vo ${{1%.v}}.glob: $1\"; shift ;;\n\
             esac\n\
           done\n\
           exit 0\n\
         fi\n\
         if [ \"$1\" = \"compile\" ]; then\n\
           last=''\n\
           for a in \"$@\"; do last=\"$a\"; done\n\
           stem=$(basename \"$last\" .v)\n\
           vo=\"${{last%.v}}.vo\"\n\
           case \"$last\" in\n\
             */probes/*)\n\
               if [ -f \"$FAKE/override_$stem.code\" ]; then\n\
                 cat \"$FAKE/override_$stem.txt\"\n\
                 exit $(cat \"$FAKE/override_$stem.code\")\n\
               fi\n\
               ;;\n\
           esac\n\
           case \"$stem\" in\n\
             print_spec) cat \"$FAKE/print_spec.out\" ;;\n\
             print_of_message) cat \"$FAKE/print_of_message.out\" ;;\n\
             Lib|Init|Cases_*)\n\
               echo 'Closed under the global context'\n\
               echo '     = 42'\n\
               echo '     : Corelib.Init.Datatypes.nat'\n\
               ;;\n\
             *) echo 'Closed under the global context' ;;\n\
           esac\n\
           : > \"$vo\"\n\
           exit 0\n\
         fi\n\
         exit 2\n",
        fake = fake_dir.display()
    )
}

fn fake_rustc_script(root: &Path) -> String {
    let arms_file = root.join("fake/arms.txt");
    format!(
        "#!/bin/sh\n\
         out=''\n\
         ctype=''\n\
         prev=''\n\
         for a in \"$@\"; do\n\
           if [ \"$prev\" = \"-o\" ]; then out=\"$a\"; fi\n\
           if [ \"$prev\" = \"--crate-type\" ]; then ctype=\"$a\"; fi\n\
           prev=\"$a\"\n\
         done\n\
         mkdir -p \"$(dirname \"$out\")\"\n\
         if [ \"$ctype\" = \"lib\" ]; then\n\
           echo 'fake-rlib' > \"$out\"\n\
           exit 0\n\
         fi\n\
         cat <<'INNER' > \"$out\"\n\
         #!/bin/sh\n\
         mkdir -p \"$1\"\n\
         echo '(* Lib *)' > \"$1/Lib.v\"\n\
         echo '(* Init *)' > \"$1/Init.v\"\n\
         while IFS= read -r arm; do\n\
           [ -n \"$arm\" ] && echo \"(* Cases_$arm *)\" > \"$1/Cases_$arm.v\"\n\
         done < '{arms}'\n\
         INNER\n\
         chmod +x \"$out\"\n",
        arms = arms_file.display()
    )
}
