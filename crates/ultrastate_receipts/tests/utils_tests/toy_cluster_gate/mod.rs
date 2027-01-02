// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Fake `rocq`, `rustc`, `cargo`, and `explorer` harness for pure-Rust `ClusterGate` and
//! `ClusterReceipt` unit tests.

mod fixtures;

pub use fixtures::{
    COUNTER_PRINT_CLUSTER, DEFAULT_STATES_1_V, DEFAULT_STATES_TXT, DEFAULT_SWEEP_TXT,
    NESTED_HISTORY_PRINT_CLUSTER, NO_HISTORY_PRINT_CLUSTER, PAXOS_MULTI_PRINT_CLUSTER,
    VSR_PRINT_CLUSTER,
};

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use ultrastate_receipts::{
    Caps, ClusterGate, ClusterProved, CoreGate, RocqGate, RocqProof, CLUSTER, ROCQ, RUST,
};

use super::Scratch;
use fixtures::{
    COUNTER_COVER_EVFULL, COUNTER_COVER_TELL, COUNTER_COVER_TICK, COUNTER_DOMAIN_READ,
    COUNTER_LIB_RS, COUNTER_OF_MESSAGE, COUNTER_PRINT_SPEC, COUNTER_READS_EVFULL,
    COUNTER_READS_TELL, COUNTER_READS_TICK, COUNTER_STEP_RS,
};

/// Scratch checkout with fake `rocq`, `rustc`, `cargo`, and `explorer` and valid sibling
/// `rocq.receipt.md` + `core.receipt.md`.
pub struct ToyClusterGate {
    scratch: Scratch,
    example: PathBuf,
    files: PathBuf,
    build: PathBuf,
    fake_rocq: PathBuf,
    fake_rustc: PathBuf,
    fake_cargo: PathBuf,
    fake_explorer: PathBuf,
}

impl ToyClusterGate {
    pub fn new(core_txt: &str) -> Self {
        let scratch = Scratch::new();
        let root = scratch.root();
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(2)
            .unwrap();
        seed_base(&scratch, repo, core_txt);
        let fake_rocq = write_exec(&scratch, "fake/rocq.sh", &fake_rocq_script(root));
        let fake_rustc = write_exec(&scratch, "fake/rustc.sh", &fake_rustc_script());
        let fake_cargo = write_exec(&scratch, "fake/cargo.sh", &fake_cargo_script(root));
        let fake_explorer = write_exec(&scratch, "fake/explorer.sh", &fake_explorer_script(root));

        let example = root.join("examples/demo");
        let files = root.join("files");
        let build = root.join("build");
        let this = Self {
            scratch,
            example,
            files,
            build,
            fake_rocq,
            fake_rustc,
            fake_cargo,
            fake_explorer,
        };
        this.reseal_siblings();
        this
    }

    pub fn reseal_siblings(&self) {
        let mut log = Vec::new();
        let rs = RocqGate::new(self.root())
            .with_build(&self.build)
            .with_rocq(&self.fake_rocq)
            .with_jobs(1, Caps::default())
            .run(std::slice::from_ref(&self.example), &mut log)
            .unwrap();
        assert_eq!(
            rs,
            0,
            "rocq seal failed:\n{}",
            String::from_utf8_lossy(&log)
        );
        log.clear();
        let cs = CoreGate::new(self.root())
            .with_build(&self.build)
            .with_files(&self.files)
            .with_rocq(&self.fake_rocq)
            .with_rustc(&self.fake_rustc)
            .with_expected_refused("# stub rust list\n")
            .with_jobs(1, Caps::default())
            .run(&self.example, &mut log)
            .unwrap();
        assert_eq!(
            cs,
            0,
            "core seal failed:\n{}",
            String::from_utf8_lossy(&log)
        );
        let _rm = fs::remove_file(self.root().join("fake/rocq.log"));
    }

    pub fn root(&self) -> &Path {
        self.scratch.root()
    }

    pub fn example(&self) -> &Path {
        &self.example
    }

    pub fn files(&self) -> &Path {
        &self.files
    }

    pub fn build(&self) -> &Path {
        &self.build
    }

    pub fn fake_explorer(&self) -> &Path {
        &self.fake_explorer
    }

    pub fn put(&self, rel: &str, text: &str) -> PathBuf {
        self.scratch.put(rel, text)
    }

    pub fn read(&self, rel: &str) -> String {
        self.scratch.read(rel)
    }

    pub fn set_probe_override(&self, stem: &str, exit_code: u8, output: &str) {
        let _p = self.put(&format!("fake/override_{stem}.txt"), output);
        let _c = self.put(
            &format!("fake/override_{stem}.code"),
            &exit_code.to_string(),
        );
    }

    pub fn gate(&self) -> ClusterGate {
        ClusterGate::new(self.root())
            .with_library(self.root().join("rocq/lib"))
            .with_build(&self.build)
            .with_files(&self.files)
            .with_rocq(&self.fake_rocq)
            .with_cargo(&self.fake_cargo)
            .with_expected_refused("# stub cluster list\n")
            .with_jobs(1, Caps::default())
    }

    pub fn verify_covering(&self) -> (ClusterProved, String) {
        let mut out = Vec::new();
        let proved = self
            .gate()
            .verify_covering(&self.example, &mut out)
            .unwrap();
        (proved, String::from_utf8_lossy(&out).into_owned())
    }

    pub fn verify_states(&self) -> (ClusterProved, String) {
        let mut out = Vec::new();
        let proved = self.gate().verify_states(&self.example, &mut out).unwrap();
        (proved, String::from_utf8_lossy(&out).into_owned())
    }

    pub fn verify_cluster(&self) -> (ClusterProved, String) {
        let mut out = Vec::new();
        let proved = self.gate().verify_cluster(&self.example, &mut out).unwrap();
        (proved, String::from_utf8_lossy(&out).into_owned())
    }

    pub fn probe(&self, mode: &str, name: &str) -> String {
        fs::read_to_string(
            self.build
                .join(format!("{mode}/examples/demo/probes/{name}.v")),
        )
        .unwrap()
    }
}

fn seed_base(scratch: &Scratch, repo: &Path, core_txt: &str) {
    let rocq_text = fs::read_to_string(repo.join(ROCQ)).unwrap();
    let manifest = "[workspace]\n\n[package]\nname = \"counter_core\"\nedition = \"2021\"\nversion = \"0.1.0\"\n\n\
         [features]\nexplore = [\"dep:ultrastate_sweep\"]\n\n\
         [dependencies]\nultrastate_sweep = { path = \"../../../../crates/ultrastate_sweep\", optional = true }\n";
    for (rel, text) in [
        ("rocq-version", "9.3.1\n"),
        (RocqProof::AXIOMS, ""),
        (ROCQ, rocq_text.as_str()),
        (RUST, "# stub rust list\n"),
        (CLUSTER, "# stub cluster list\n"),
        ("rocq/lib/Lib.v", "(* lib *)\n"),
        ("rocq/step/Step.v", "(* step *)\n"),
        ("rocq/cluster/Covering.v", "(* cluster *)\n"),
        (
            "crates/ultrastate_sweep/Cargo.toml",
            "[package]\nname = \"ultrastate_sweep\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        ),
        (
            "examples/demo/rocq/proof.txt",
            "source rocq\nproperty FullIsFull\nproperty HeardOfFull\n",
        ),
        ("examples/demo/rocq/Spec.v", "(* spec *)\n"),
        ("examples/demo/rocq/Exec.v", "(* exec *)\n"),
        ("examples/demo/rocq/Safety.v", "(* safety *)\n"),
        ("examples/demo/rocq/Witness.v", "(* witness *)\n"),
        ("examples/demo/rocq/core.txt", core_txt),
        ("examples/demo/out/counter_core/Cargo.toml", manifest),
        ("examples/demo/out/counter_core/src/lib.rs", COUNTER_LIB_RS),
        (
            "examples/demo/out/counter_core/src/step.rs",
            COUNTER_STEP_RS,
        ),
        (
            "examples/demo/out/counter_core/src/bin/check/main.rs",
            "fn main() {}\n",
        ),
    ] {
        let _p = scratch.put(rel, text);
    }
    seed_lemma_and_fake_files(scratch);
}

fn seed_lemma_and_fake_files(scratch: &Scratch) {
    for (rel, text) in [
        ("files/lemmas/Names.v", "(* names *)\n"),
        ("files/lemmas/Step_closed.v", "(* closed *)\n"),
        ("files/lemmas/Domain_read.v", COUNTER_DOMAIN_READ),
        (
            "files/lemmas/Step_index.v",
            "Lemma Step_index : True.\nProof. exact I. Qed.\n",
        ),
        ("files/lemmas/Step_reads_Tick.v", COUNTER_READS_TICK),
        ("files/lemmas/Step_reads_Tell.v", COUNTER_READS_TELL),
        ("files/lemmas/Step_reads_EvFull.v", COUNTER_READS_EVFULL),
        ("files/lemmas/Cover_Tick.v", COUNTER_COVER_TICK),
        ("files/lemmas/Cover_Tell.v", COUNTER_COVER_TELL),
        ("files/lemmas/Cover_EvFull.v", COUNTER_COVER_EVFULL),
        (
            "files/covering/files.txt",
            "Names.v\nCovers.v\nOrder.v\nNodeEq.v\nTake.v\nNext.v\nStill.v\nCovered_FullIsFull.v\n",
        ),
        ("files/covering/Names.v", "(* cov names *)\n"),
        ("files/covering/Covers.v", "(* covers *)\n"),
        ("files/covering/Order.v", "(* order *)\n"),
        ("files/covering/NodeEq.v", "(* nodeeq *)\n"),
        ("files/covering/Take.v", "(* take *)\n"),
        ("files/covering/Next.v", "(* next *)\n"),
        ("files/covering/Still.v", "(* still *)\n"),
        ("files/covering/Covered_FullIsFull.v", "(* covered *)\n"),
        ("files/states/Text.v", "(* text *)\n"),
        ("fake/print_spec.out", COUNTER_PRINT_SPEC),
        ("fake/print_of_message.out", COUNTER_OF_MESSAGE),
        ("fake/print_cluster.out", COUNTER_PRINT_CLUSTER),
        ("fake/states.txt", DEFAULT_STATES_TXT),
        ("fake/sweep.txt", DEFAULT_SWEEP_TXT),
        ("fake/States_1.v", DEFAULT_STATES_1_V),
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
         echo \"$*\" >> \"$FAKE/rocq.log\"\n\
         if [ \"$1\" = \"--version\" ]; then echo 'The Rocq Prover, version 9.3.1'; exit 0; fi\n\
         if [ \"$1\" = \"dep\" ]; then\n\
           shift\n\
           while [ $# -gt 0 ]; do\n\
             case \"$1\" in -Q) shift 3 ;; *) echo \"${{1%.v}}.vo ${{1%.v}}.glob: $1\"; shift ;; esac\n\
           done\n\
           exit 0\n\
         fi\n\
         if [ \"$1\" = \"compile\" ]; then\n\
           last=''; for a in \"$@\"; do last=\"$a\"; done\n\
           stem=$(basename \"$last\" .v)\n\
           vo=\"${{last%.v}}.vo\"\n\
           case \"$last\" in */probes/*) if [ -f \"$FAKE/override_$stem.code\" ]; then cat \"$FAKE/override_$stem.txt\"; exit $(cat \"$FAKE/override_$stem.code\"); fi ;; esac\n\
           case \"$stem\" in\n\
             Of_Spec) echo 'Closed under the global context'; echo 'Record State : Type := mkState {{ full : Corelib.Numbers.BinNums.Z -> Prop }}.' ;;\n\
             print_spec) cat \"$FAKE/print_spec.out\" ;;\n\
             print_of_message) cat \"$FAKE/print_of_message.out\" ;;\n\
             print_cluster) cat \"$FAKE/print_cluster.out\" ;;\n\
             Lib|Init|Cases_*) echo 'Closed under the global context'; echo '     = 42'; echo '     : Corelib.Init.Datatypes.nat' ;;\n\
             *) echo 'Closed under the global context' ;;\n\
           esac\n\
           : > \"$vo\"\n\
           exit 0\n\
         fi\n\
         exit 2\n",
        fake = fake_dir.display()
    )
}

fn fake_rustc_script() -> String {
    "#!/bin/sh\n\
     out=''; ctype=''; prev=''\n\
     for a in \"$@\"; do\n\
       if [ \"$prev\" = \"-o\" ]; then out=\"$a\"; fi\n\
       if [ \"$prev\" = \"--crate-type\" ]; then ctype=\"$a\"; fi\n\
       prev=\"$a\"\n\
     done\n\
     mkdir -p \"$(dirname \"$out\")\"\n\
     if [ \"$ctype\" = \"lib\" ]; then echo 'fake-rlib' > \"$out\"; exit 0; fi\n\
     cat <<'INNER' > \"$out\"\n\
     #!/bin/sh\n\
     mkdir -p \"$1\"\n\
     echo '(* Lib *)' > \"$1/Lib.v\"\n\
     echo '(* Init *)' > \"$1/Init.v\"\n\
     echo '(* Tick *)' > \"$1/Cases_Tick.v\"\n\
     echo '(* Tell *)' > \"$1/Cases_Tell.v\"\n\
     echo '(* EvFull *)' > \"$1/Cases_EvFull.v\"\n\
     INNER\n\
     chmod +x \"$out\"\n"
        .to_owned()
}

fn fake_cargo_script(root: &Path) -> String {
    let fake_dir = root.join("fake");
    format!(
        "#!/bin/sh\n\
         FAKE='{fake}'\n\
         echo \"$*\" >> \"$FAKE/cargo.log\"\n\
         manifest=''; prev=''; last_dir=''\n\
         for a in \"$@\"; do\n\
           if [ \"$prev\" = \"--manifest-path\" ]; then manifest=\"$a\"; fi\n\
           if [ \"$a\" != \"states\" ]; then last_dir=\"$a\"; fi\n\
           prev=\"$a\"\n\
         done\n\
         if [ -n \"$manifest\" ] && [ -f \"$manifest\" ]; then cp \"$manifest\" \"$FAKE/staged_manifest.toml\"; fi\n\
         mkdir -p \"$last_dir\"\n\
         echo '(* Start *)' > \"$last_dir/Start.v\"\n\
         cp \"$FAKE/States_1.v\" \"$last_dir/States_1.v\"\n\
         cp \"$FAKE/states.txt\" \"$last_dir/states.txt\"\n\
         cp \"$FAKE/sweep.txt\" \"$last_dir/sweep.txt\"\n",
        fake = fake_dir.display()
    )
}

fn fake_explorer_script(root: &Path) -> String {
    let fake_dir = root.join("fake");
    format!(
        "#!/bin/sh\n\
         FAKE='{fake}'\n\
         echo \"$*\" >> \"$FAKE/explorer.log\"\n\
         mkdir -p \"$1\"\n\
         echo '(* Start *)' > \"$1/Start.v\"\n\
         cp \"$FAKE/States_1.v\" \"$1/States_1.v\"\n\
         cp \"$FAKE/states.txt\" \"$1/states.txt\"\n\
         cp \"$FAKE/sweep.txt\" \"$1/sweep.txt\"\n",
        fake = fake_dir.display()
    )
}
