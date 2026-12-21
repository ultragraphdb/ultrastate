## Context

The TLA+ to Rocq experiment (`experiments/rocq/` on `explore-rocq-from-tla`) proves a protocol with one lemma file per
invariant conjunct and event kind: 315 lemmas for single-decree Paxos, 270 for Multi-Paxos. Each file is self-contained
(translation, invariant, tactic, lemma) except for the shared Rocq library, which it imports. Its driver, `hybrid.py`,
does two jobs: it writes the lemma files, and it runs them, six at a time, each through `capped.sh` (4 GB, 300 s over the
process tree). Lessons from the experiment that this design keeps:

- a capped lemma is unknown, not false; recording it as refused once threw away true invariants;
- stopping the driver left Rocq workers running until the cap followed the whole process tree;
- load from other work on the machine made the wall-clock cap stop lemmas that prove alone;
- escalation helps: a lemma tried first with few hypotheses, then with the full invariant, proves more and faster.

`add-receipt-binary` gives the record format, its hashes and its comparison. This change adds the Rocq record
(`proof/rocq.receipt.md`, `rocq-known`, `rocq-record`) and the runner around it.

## Goals / Non-Goals

**Goals:**
- An unchanged lemma never runs again: in a local run, in CI, and in an external repository.
- Every run of Rocq is capped in memory and time, and a stopped gate leaves no Rocq process behind.
- Nothing is recorded that Rocq did not accept, and nothing accepted rests on an unlisted axiom or an `Admitted`.
- Works in an external repository from a pinned install, with no Python.

**Non-Goals:**
- Writing lemma files. The generator emits them; the experiment's `hybrid.py` does it until then.
- The TLAPS proofs: `proof-gate.py` keeps them until they are retired.
- Choosing invariants or tactics.

## Decisions

**Rocq records.** One record per proof folder, `proof/rocq.receipt.md`, in the same format: a line
`- Lemma \`<file name>\`: \`<sha256 of the file>\`` per proved lemma, a line `- Version \`rocq\`: \`<version>\``, the
SHA-256 of `conformance/refused/proofs.txt`, a line `- Library \`<path>\`: \`<sha256>\`` per file of the shared Rocq
library, and the sealing line. A lemma file holds its translation, invariant definitions and statement, and imports the
shared library (constructs such as finite sets, majorities and `CHOOSE`, the generic tactic, protocol-family lemmas), so
its key is its own hash together with the library's: changing one conjunct makes only its lemmas new, and changing any
library file makes every lemma new. Taking the whole library, not the files a lemma happens to import, is deliberate: it
costs reruns when the library changes, and in exchange no change below a lemma can leave it recorded as proved.
`rocq-known` compares the file's hash, every library file's hash and the installed Rocq version (`rocq --version`) with
the record; the library folder is given with `--library DIR` and every `.v` file below it counts, in sorted order. `rocq-record` is called by the gate only after `rocq compile` exited 0;
nothing records a failure or a cap, since a capped proof is unknown, not false. A changed Rocq version makes every entry
stale.

**A command of `ultrastate_receipts`, not a new crate.** The gate's skip and record steps are the record code itself;
as a command it calls them as functions, with no second binary to pin. The command lives in its own module tree
(`src/types/gate/`, `src/bin/` dispatch), so the receipt code does not grow into it. Alternative: a sibling crate
`ultrastate_rocq` depending on `ultrastate_receipts`; rejected for now because an external repository would pin and
install two binaries. It can split later without changing the command line.

**Layout of a proof folder.**
```
proof/rocq/attempt1/L_S5_StartPolling.v     first attempt of each lemma
proof/rocq/attempt2/L_S5_StartPolling.v     a later attempt, only where the generator writes one
proof/rocq.receipt.md                       the record (add-receipt-binary)
```
A lemma is the file name; its attempts are the folders `attempt<n>` in numeric order. The gate tries a lemma's attempts in
order and stops at the first that Rocq accepts. A lemma counts as proved, and is skipped, when any of its attempt files is
recorded with its current hash. This keeps the experiment's escalation without the gate knowing what an attempt contains,
and an attempt that failed once does not run again once a later attempt is recorded.

**Skipping.** Before any run, the gate hashes the shared library folder once and asks the record, per lemma, whether an
attempt is current (the `rocq-known` logic: file hash, every library file's hash, Rocq version). A run where nothing
changed compiles nothing and exits 0 within seconds.

**Caps over a process group.** Each `rocq compile` starts in its own process group (`CommandExt::process_group(0)`). A
monitor samples the group's resident memory every 200 ms and kills the whole group (`kill(-pgid, SIGKILL)`) above the
memory cap or past the time cap. Memory is read with `ps -o rss= -g <pgid>` on macOS and Linux, which needs no platform
code and no `libc`; one `ps` per running job per sample costs well under the cap's resolution. On SIGINT or SIGTERM the
gate kills every running group before it exits. Defaults: 4096 MB and 300 s, set with `--memory-mb` and `--seconds`.
Alternative: `setrlimit` in the child; rejected because macOS does not enforce `RLIMIT_AS`, and a limit does not reach
workers that Rocq might start in another way.

**Parallelism.** `--jobs N`, default half the available cores. The time cap is wall-clock, so a loaded machine can stop a
lemma that proves alone; the report says which lemmas were capped so a rerun of only those (`--only FILE…`) settles it.

**Version check.** The repository pins the Rocq version in `rocq-version` at its root, one line (`9.3.1`). The gate
compares `rocq --version` with it before running anything and refuses to run on a mismatch. The record holds the
version too, so a changed pin makes every lemma new.

**Accepted means closed.** `rocq compile` exits 0 on a file whose lemma ends in `Admitted`, or that declares an
`Axiom`. So after a lemma compiles, the gate compiles a probe that imports it and runs `Print Assumptions <lemma>`, and
accepts the lemma only when the output is "Closed under the global context" or lists only axioms named in
`rocq-axioms.txt` at the root (empty by default). The lemma's name is its file name. Only then is it recorded.
Alternative: scanning the text for `Admitted`; rejected because comments, notations and the library would defeat it.

**Build output stays out of the checkout.** The library and each lemma compile into a build folder (`--build DIR`,
default `target/rocq/` under the root), never beside the sources, so `.vo` files are neither committed nor hashed.

**Recording as it goes.** The main thread writes the record after each accepted lemma, so an interrupted run keeps what
it proved. Lines of lemma files that no longer exist are dropped when the run ends (`rocq-record`'s rule).

**Report and exit status.** One line per lemma: `proved`, `known` (skipped), `refused` (Rocq's first error line),
`open` (an assumption outside the list), `capped-memory`, `capped-time`. Exit 0 only when every lemma is proved or
known; 1 otherwise; 2 when the gate could not run (version mismatch, missing library, bad arguments).

**Planted errors.** Fixtures under `conformance/fixtures/rocq/<case>/` each hold a proof folder that the gate must not
pass: a false lemma, an `Admitted` lemma, a lemma resting on an `Axiom`, a lemma that exceeds the memory cap, one that
exceeds the time cap. `gate --self-test` runs them with small caps; each case and its expected outcome is a line in
`conformance/refused/proofs.txt`, whose hash every Rocq record holds.

**External repositories.** `--root DIR` takes the proof folders, `rocq-version`, `rocq-axioms.txt`, the refused list and
the build folder from DIR. The shared library is given with `--library DIR` (as for `rocq-known`); where it comes from in
an external repository is decided in `add-receipt-binary`.

## Risks / Trade-offs

- [`ps` per sample is slow with many jobs] → one `ps -o pgid=,rss= -A` per sample for all groups; measured before the
  first release.
- [Wall-clock caps vary with load, so CI and a laptop may disagree] → only accepted lemmas are recorded, so the
  disagreement costs a rerun, never a wrong record; CI runs with `--jobs` sized to its runner.
- [A lemma's name must equal its file name for the assumption probe] → the generator writes them that way; the gate
  refuses a file whose lemma it cannot find.
- [A library axiom (for example functional extensionality) would make every lemma `open`] → it is named in
  `rocq-axioms.txt`, deliberately and visibly.
- [The Rocq record grows with every lemma ever proved, including lemmas whose text later changed] → `rocq-record` drops
  entries whose file no longer exists or has another hash; the record holds only the current lemmas.

## Migration Plan

1. After `add-receipt-binary` group 5 and the shared library are in place, add the gate behind `gate`.
2. Run it on the experiment's single-decree Paxos folder copied into `examples/paxos/paxos_single/proof/rocq/`, and
   compare its outcomes with the experiment's driver: the same lemmas proved, the record written, a second run skipping
   all of them.
3. A make target and a script (`scripts/rocq-gate.sh`) run it; a CI workflow runs it on proof folders whose record is not
   current.
4. `capped.sh` and the running half of `hybrid.py` are no longer used; the experiment branch keeps them as history.

## Open Questions

- Whether the gate should also run the faithfulness check (Rocq's `Step` against the generated Rust `step`), which has its
  own record entry in the experiment's note; it is cheap but is a check of the translation, not a proof.
- The CI runner size and `--jobs` there, decided with the first workflow run.
- Where the Rocq record lives for an external repository whose proofs are not under `proof/`; the first user (Longshore)
  decides.
- Where the shared Rocq library lives in UltraState, and how an external repository pins it; decided when it is
  extracted from the experiment.
