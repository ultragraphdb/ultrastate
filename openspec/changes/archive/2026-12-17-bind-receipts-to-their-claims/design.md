## Context

A receipt states what the checks found about one core. Its section "Sources" names the hash of each file of the
specification, and one hash over the core and its check crate. `receipt --verify` runs every check again and
compares the text above the section "Run".

A proof states what holds of a specification at every size. `scripts/proof-gate.py` proves it again and keeps no
record of the result.

## Goals / Non-Goals

**Goals:**
- A change makes stale only the results it can affect.
- Deciding what is stale reads files and runs no check.
- An example may have a proof or none.
- A nightly run in which nothing changed ends after the comparison.

**Non-Goals:**
- Proving the generator correct.
- Running only some checks of a stale receipt. `tla-rs`'s search and the successor sets share one walk.
- Signing receipts. See D6.

## Decisions

### D1. A receipt depends on four things

| Named in the receipt | Compared with |
|---|---|
| The SHA-256 of the configuration and of each module the model reads | the same files, hashed again |
| The SHA-256 of the core | the committed core, hashed again |
| The `tla-rs` version, which the check crate is built with | the pin in `Cargo.toml`, as text |
| The SHA-256 of the errors the checks refuse (D2) | `conformance/refused/checks.txt`, hashed again |

The receipt is current if all four agree. The core's hash covers one line `<sha256>  <path>` for `Cargo.toml` and
each file below `src/` and `tests/`, in path order. Each file's hash covers the code below its header and is
computed from that code, not read from the header. So a new time in a header changes nothing, and a hand edit does.

The check crate's hash, the generator's version and the headers' values move to the section "Run".

*Alternative:* hash the check crate too. That is the present state. It marks every receipt stale for a lint fix.

### D2. The planted errors stand for the checks

A receipt depends on how strict the checks were, not on their text. Strictness shows in what a check refuses, and the
tests already plant errors for that. A receipt rests on the checks of four crates:

| Crate | Errors its tests plant |
|---|---|
| `ultrastate_codegen` | 20 in the generated code of small fixtures; the Synod's bug control; the specifications and the control that a receipt run must refuse |
| `ultrastate_reads` | the sources it must refuse |
| `ultrastate_tla` | specifications whose obligations fail, such as the Synod without a guard; models whose invariant or property is violated |
| `ultrastate_sweep` | a violated property, an incomplete run, a path that does not replay |

The proof gate has 9 cases of its own, and the conformance gate a wrong count and a run past its memory cap.

Three files in `conformance/refused/` list them, one line for each error. A line of `checks.txt` names the crate whose
tests plant the error, the error, and the check that refuses it:

| List | Planted in | Named by |
|---|---|---|
| `checks.txt` | the tests of the four crates | receipts and explorations |
| `proofs.txt` | `conformance/fixtures/proofs` | proof records |
| `gate.txt` | `conformance/fixtures/wrong-count.tsv` and the gate's other self-test | the gate's receipt |

- **The tests hold each list to the planted errors.** They fail on an error without a line, on a line without an error,
  and on an error that its check no longer refuses. Each crate's tests hold the lines of that crate. They run on each
  push already, the bug control in the job `synod`; the proof gate tests its own cases whenever it runs.
- **`checks.txt` lists what a receipt rests on**, not every refusal in the four crates. A refusal that only stops the
  generator, such as a type it cannot infer, stays out: no receipt depends on it.
- **A receipt names the SHA-256 of its list.** The generator is built with `checks.txt` and writes its hash into the
  check crate. The mode `receipt` takes the list of the checkout as `--refused=<file>`, which `scripts/examples.sh` and
  `scripts/example-receipt.py` pass. The path comes from the caller because check crates also run from `.receipt/` and
  from the tests' scratch folders. Without the flag, or with a list of another hash, the mode refuses to write or
  verify a receipt and says to generate the crate again. So an old check cannot claim the new list.

A new line therefore costs more than the receipt runs: the check crates must be generated again first, and `gen` checks
the obligations, about 13 minutes for Multi-Paxos.

| A change to the checks | The list | Receipts |
|---|---|---|
| A lint fix, a faster check, new wording | stays | stay current |
| A closed hole, with the error that got through planted | gains a line | stale |
| A check weakened by mistake | stays, and a test fails | the push fails |

To close a hole, plant the error that got through, see it pass, and then correct the check until it is refused.
`AGENTS.md` says so.

*Alternatives:* hash the checks' code, and every edit makes every receipt stale. Or number the checks by hand, and a
forgotten number leaves old receipts looking current, while a weakened check goes unnoticed.

### D3. A proof has a record of its own

A passing proof gate writes `proof/proof.receipt.md`, which names:

| Named in the record | Compared with |
|---|---|
| The SHA-256 of each `.tla` and `.cfg` file in `proof/` and of `assumptions.txt` | the same files, hashed again; a file added or removed differs too |
| The SHA-256 of each module of the specification the proof reaches | the same files, hashed again |
| The `tlapm` version, which covers TLAPS's library | the pin in `scripts/proof-gate.py`, as text |
| The `tla-rs` version, which evaluates the assumptions (D13) | the pin in `Cargo.toml`, as text |
| The SHA-256 of the errors the gate refuses (D2) | `conformance/refused/proofs.txt`, hashed again |

It also names the theorems' modules and the obligations proved.

The record stands apart from the receipts because the two depend on different things:

- The proof covers every size, so it does not depend on a model's configuration or on a core. The Synod's one proof
  serves both `paxos_single` and `paxos_single_larger`.
- A receipt does not depend on the proof. A new lemma makes no receipt stale.

The Rust is proved safe at a crate's size only if the crate's receipt and the proof's record are both current and
name the same hash for each module of the specification they share. `check-receipts` reports this for each
receipt.

A proof also restricts the constants: Viewstamped Replication's holds for an odd `N` and `DiskView = TRUE`. Hashes
cannot show that a crate's constants meet this, so the report prints the crate's constants from its receipt beside the
assumptions of `proof/assumptions.txt`, and the reader compares them.

*Alternative:* put the proof's hash into each receipt. Each edit to a proof would then run the Rust's checks again.

### D4. A proof is optional

| In the example | `check-receipts` says | Fails |
|---|---|---|
| No `proof/` | no proof | no |
| `proof/` without a record | proof not checked | no |
| A current record | proved | no |
| A record that is not current | names what differs | yes |

The second row keeps a proof in progress from failing a push. `check-receipts` never calls such a proof checked.

### D5. Comparing uses the checkout alone

`scripts/check-receipts.py` needs only Python. It reads files in the checkout, hashes them and compares text. It
reads no git history and no commit of this repository. The `tla-rs` and `tlapm` versions are commit ids of other
repositories, compared as text.

It finds each module in the folders `config.path` names, in the order `ultrastate_tla` searches them.

### D6. A receipt carries a hash of its own text

The last line of each receipt and proof record is `Content: <sha256>`, over every byte above that line, the section
"Run" included. Whatever writes the file computes it: the check binary, `example-explore.py`, the proof gate, the
conformance gate, or the migration script.
`check-receipts` computes it again first. If it differs or is missing, the file was edited, and nothing else in it
counts: the comparison fails and says to restore the file or write it again.

This finds an edit by hand, a bad merge and a truncated file. It does not find someone who edits the text and computes
the hash again, because anyone can compute it.

Receipts are not signed. An organization whose proofs are mission-critical must decide that itself: who holds the keys,
which machines may sign, and who verifies. It can sign the receipts as they are, since each is one file.
`docs/PROOF_TRANSFER.md` says so.

### D7. A receipt whose crate is not committed

`paxos_single_larger` and `vsr_log` describe crates that are generated, checked and thrown away. The comparison
covers everything else, and reports the core as not committed. A generator change that alters such a core goes unnoticed
until its checks run again. The receipt still names the core's hash, so anyone
can generate the crate and compare.

### D8. Regenerating skips the obligations

`check-generated` replays each recorded command with `--skip_obligations`. The obligations decide whether `gen`
writes, not what it writes, with one exception: a test of the check crate carries `#[ignore]` when they ran more
than 10,000,000 evaluations. That test becomes always ignored. The mode `obligation_steps` and every receipt run
still make the same check.

On 2026-12-17, each of the five committed cores and check crates equalled its generation without the obligations, but
for that attribute in the check crates of Raft and Multi-Paxos. Each generation took less than a second. So
`ci-multi-paxos`, which compares only the hashes in the headers today, compares a fresh generation as the others do.

`gen` itself still checks the obligations before it publishes a crate, and a receipt run checks them again.

### D9. A committed crate may lag behind the generator

`check-generated` with the generator compares a fresh crate with the committed one:

- **Other inputs**, by the `Inputs:` line of the header: the specification changed and nobody regenerated. It fails,
  even where the code is the same. The line covers whole files, as a receipt does (D12).
- **The same inputs, other code:** the generator changed. It names the crates and files that lag, and passes.

A lagging core keeps its guarantee, because the receipt rests on checks of the committed code, not on the
generator. The generator's fixtures and the election find the generator's errors on each push.

### D10. A nightly run checks only what is stale

`conformance/receipts.tsv` lists every receipt, with the `make` target that writes it, the one that verifies it if there
is one, and whether a stale one fails a push. Each nightly workflow starts with one job that runs `check-receipts` and
passes on the targets of the receipts that are stale or missing. The other jobs run those targets only. If there are
none, GitHub skips the jobs: nothing installs a toolchain, builds or explores.

The nightly run calls the targets that write, such as `receipt-raft`. Today it calls `verify-receipt-raft`, which must
fail on a stale receipt. The manual run of everything calls the targets that verify, where a receipt is current.

The proof gate proves an example whose record is missing or stale. The nightly run passes `--recorded`, which leaves out
those without a record.

| State | A push | The nightly run |
|---|---|---|
| Current | passes | skips it |
| Edited by hand | fails | runs it |
| Stale: the receipt of a committed crate, or a proof's record | fails | runs it |
| Stale or missing: a crate that is not committed, an exploration, a row of the gate | reports it | runs it |
| `proof/` without a record | reports it | skips it: `make check-proofs` writes the first record |

The third row fails because a committed crate would carry a claim nobody checked. The fourth does not, so nobody has to
run a long exploration before pushing. Where the list of errors changed, the nightly run cannot write the receipt of a
committed crate until someone generates its check crate again (D2); it fails and says so.

**The nightly run commits nothing.** Its workflows may only read the repository. It offers each new receipt for download
and names it in the run's summary, and a person commits it. Until then it also keeps the receipt in GitHub's cache, in
one entry with the others not yet committed, so the next night finds it there and does not run the check again. The
entry's key is the run's id and decides nothing: a receipt from the cache passes the same comparison as a committed one,
and a stale one is ignored. A failed check writes no receipt, so it runs, and fails, each night until someone fixes it.

*Alternative:* let the workflow commit. It would need to write to `main`, where only pull requests go.

### D11. Receipts of explorations and of the gate

- **An exploration** (`check-raft-terms`, `check-raft-values`, `check-vsr-views`, `check-vsr-paper`,
  `check-multi-paxos-ballots`) writes `out/<name>.exploration.md`. It depends on the same four things as a receipt (D1),
  and names the states explored and the claims that held, or the claim the model had to violate. The name differs
  because it claims less: `tla-rs` did not search the model, and the successor sets were not compared. The file also says
  how far `step` was compared with `Step`: on every pair the obligations admit and those of the first 300,000 states, or,
  for a model that must fail such as `vsr-paper`, not at all and with the obligations skipped. Its crate is not
  committed, so D7 applies.
- **Only these five write a file.** `example-explore.py` writes one when called with `--record`. `check-election-bug`
  uses the same script on each push, without the flag: it takes seconds, needs no receipt, and `check-receipts` would
  refuse a file that `receipts.tsv` does not name.
- **The gate** writes `conformance/scheduled.receipt.md`, with one entry for each scheduled row of `expected.tsv`: the
  SHA-256 of the row and of each file its model reads, the `tla-rs` version and the SHA-256 of
  `conformance/refused/gate.txt` (D13 on the version). A nightly run checks the rows that are not current. Each push
  still runs the `ci` rows.

### D12. Comments count

The hash covers each file of a specification as it is, comments and blank lines included. Anyone can then compute it
with `shasum -a 256`, and no reading of TLA+ has to be trusted.

So a changed comment makes every receipt stale that names the file. It also changes the `Inputs:` line of the crates, so
they are generated again first (D9). Where it moves a definition to another line, the code changes too, since each
generated item names its line. The README of each example says:

> A receipt names the SHA-256 of each file of the specification, comments included. After any change to a file, even to
> a comment, generate the crates again and run the checks again: `make check-receipts` names the receipts and the
> commands.

*Alternative:* leave comments out, as `scripts/tla_text.py` can. It would save runs, and one mistake in that reading could
hide a real change.

### D13. The two gates cannot confirm the `tla-rs` version

A check crate is built with the pinned `tla-rs`, so its receipt names the version that ran. The proof gate and the
conformance gate run the binary that `TLA_RS` names, and `tla-rs --version` prints `tla-rs 0.3.0` without a commit. The
record and the gate's receipt therefore name the pinned version and say that it is the pin, not a reading of the
binary. The workflows install the binary at the pinned commit. On another machine, whoever runs the gate answers for it.

`tlapm --version` does name its commit, and the proof gate refuses another one already.

*Alternative:* accept only records written on GitHub. A person could then not write the first record, or repair a stale
one before pushing.

## What each result rests on

| Result | Status |
|---|---|
| The specification is safe at every size its assumptions allow | proved by TLAPS, where a current record exists |
| A crate's constants meet the proof's assumptions | read by a person, from the report |
| The core agrees with the specification | checked within the model's bounds, by the run that wrote the receipt |
| A receipt or record is current | computed from the files in the checkout |
| A proof's record, or an entry of the gate, comes from the pinned `tla-rs` | installed at the pin on GitHub, trusted elsewhere |
| Nobody edited a receipt or record by hand | computed from its own hash, unless the editor computed that again |
| The checks still refuse every listed error | tested on each push; the proof gate's whenever it runs |
| A closed hole has its error planted | trusted: review |
| The hash was written by a passing run | trusted between full runs |

## Evaluation

Against Paul and Elder's *Miniature Guide to Critical Thinking*:

| Element or standard | Finding | Met in |
|---|---|---|
| Purpose | Rerun only what a change can affect | D1, D3 |
| Question | What does each claim depend on? | D1, D3 |
| Information | Recorded run times, and the files one fix changed | Proposal |
| Assumptions | Whoever closes a hole plants its error; a local `tla-rs` is the pinned one; SHA-256 does not collide | D2, D13, Risks |
| Implications | Lagging crates, and fewer full runs | D9, D10, Risks |
| Point of view | A maintainer fixing the generator; a reader trusting a receipt | D6, D9 |
| Clarity | `check-receipts` names each difference and the command that resolves it; READMEs say that comments count | D10, D12 |
| Accuracy | Hashes are computed from the files, not read from their headers; a receipt's own text is covered | D1, D6 |
| Precision | The table of what each change makes stale | Proposal |
| Depth | Proof and Rust combine only over the same specification | D3 |
| Breadth | Crates that are not committed; examples without a proof; nightly explorations and the gate | D4, D7, D11 |
| Fairness | What becomes weaker is stated | Risks |

## Risks / Trade-offs

- **Someone closes a hole without planting its error.** Old receipts then look current although a weaker check wrote
  them. Such a fix lacks its test, which `AGENTS.md` rules out and a reviewer can see. `scripts/mutants.sh` could find
  it, but mutates only `ultrastate_statechart` and `ultrastate_sweep` today.
- **An error planted although the checks refused it already makes every receipt stale once.** The list cannot tell it
  from a closed hole.
- **Someone edits a receipt and computes its hash again.** The comparison cannot tell. The next full run can. Today
  the nightly run would find it within a day.
- **Nightly runs also test the machine and toolchain.** A fault that shows only on GitHub's runners appears later.
  Each push still runs the checks on the first 300,000 states.
- **Someone deletes a proof's record.** The example falls back to "proof not checked" without a failure. The report
  shows it.
- **A comment in a specification costs a generation and a run** (D12). For Multi-Paxos that is about 13 minutes for the
  obligations in `gen`, and 25 for the receipt run, which checks them again.
- **A new receipt waits for a person to commit it.** If GitHub drops the cache first, the check runs once more.

## Migration

1. While the old templates stand, compute each receipt's old hash from its crates. Where it agrees with the receipt,
   rewrite the section "Sources" with the four names, add the hash of the text, and name the hash of the first
   `checks.txt`. No check runs. The section "Run" keeps the hash of the check crate that ran.
2. `paxos_single_larger` and `vsr_log` need their crates for that. `gen` writes them into a temporary folder; their
   obligations took 0.5 s and 13 s.
3. The old hash covers the check crate but not `ultrastate_tla`, `ultrastate_reads` and `ultrastate_sweep`. Confirm that
   none of them changed since `558a6cd`, the last change before the receipts were written.
4. Where an old hash does not agree by then, write that receipt again.
5. Generate the check crates again, once, after the last change to their templates and to `checks.txt`.
6. Run the proof gate once for the records of the four examples.
7. Let the first nightly run write the receipts of the explorations and of the gate, and commit them.

On 2026-12-17, at `6c9e693`, all seven old hashes agreed and the three crates had not changed since `558a6cd`. So steps 1
to 3 move every receipt over, and step 4 has nothing to do.
