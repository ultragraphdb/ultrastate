## Why

A small fix in the generator makes receipts stale that it cannot affect. Commit `eaebef1` is one: it passes a small
node by value, which changes 3 files of the election's check crate and none of its core. A receipt written before it
no longer matches.

Three couplings cause this:

1. **One hash covers two crates.** A receipt makes claims about a core, but hashes the core and its check crate
   together.
2. **Regenerating checks the specification again.** `gen` checks the obligations before it writes. They depend
   on the specification, not on the Rust. For Multi-Paxos they took 794 s of the 1,472 s of the last receipt run.
3. **Verifying repeats everything.** `receipt --verify` cannot tell whether anything relevant changed. The six
   receipts took 58 minutes together, and the nightly workflow repeats them.

The proof gate has the third problem too: each night, and on each change to any specification or proof, it proves all
four examples again. Their 9,106 obligations took 13 min 41 s.

## What Changes

- **A receipt names what its claims depend on**: the specification, the core, the `tla-rs` version and the errors
  the checks refuse. The check crate's hash stays in the receipt, for information.
- **The planted errors stand for the checks.** The tests already plant errors that the checks must refuse, in each of
  the four crates a receipt rests on. A list of them, `conformance/refused/checks.txt`, is hashed instead of the
  checks' code: a lint fix leaves it alone, and closing a hole adds a line. The proof gate and the conformance gate
  have lists of their own.
- **A proof gets a record of its own**, beside its modules. It names the proof's files, the specification's
  modules they rest on, the `tlapm` and `tla-rs` versions and the errors the gate refuses. An example without a proof
  has no record, and nothing fails.
- **Receipts and proof records carry a hash of their own text**, so an edit by hand fails the comparison.
- **`make check-receipts` compares hashes** of the files in the checkout with those the receipts and records
  name. It runs no check, builds nothing and reads no git history. Each push runs it.
- **The nightly explorations and the scheduled models of the conformance gate get receipts too.**
- **A nightly run checks only what is stale.** It compares hashes first. If nothing changed, it stops there: no
  toolchain, no build, no check. Running everything again happens on demand.
- **Comments count.** A receipt hashes whole files, so a changed comment in a specification makes it stale. Each
  example's README says so.
- **The proof gate proves only what is not current**, unless asked for all.
- **`check-generated` regenerates without the obligations**, and tells a crate whose inputs changed, which
  fails, from one that only lags behind the generator, which it reports. Each push can then compare Multi-Paxos too.

| A change to | Makes stale |
|---|---|
| The generator, with the committed files unchanged | nothing |
| A check crate | nothing |
| One core | the receipt of that core |
| The text of a receipt or record, by hand | that receipt or record |
| A proof module | the record of that proof |
| A module of the specification, comments included | the receipts of the models that read it, its rows of the gate, and the proof's record if the proof reaches it |
| A model's configuration, comments included | the receipt of that model, and its row of the gate |
| A row of `conformance/expected.tsv` | that row |
| The `tla-rs` version | every receipt, every proof record and every row |
| The `tlapm` version | every proof record |
| The checks' code, with the same errors refused | nothing |
| The errors the checks refuse | every receipt |
| The errors the proof gate refuses | every proof record |
| The errors the conformance gate refuses | every row |

A change to a module or a configuration also calls for generating its crates again, before the receipt run: `gen` and
the receipt run each check the obligations.

## Capabilities

### Modified Capabilities
- `tla_conformance`: a receipt names what its claims depend on, and a comparison of hashes decides whether it is
  current; a list names each planted error the checks refuse.
- `tla_proofs`: a passing proof gate writes a record for each proof; the gate skips proofs whose record is current.
- `tla_generator`: regeneration skips the obligations; a crate may lag behind the generator.
- `protocol_examples`: the nightly run checks only what is stale; explorations write receipts; READMEs say that
  comments count.
- `tla_toolchain`: the gate's scheduled models have a receipt, and run only when stale.

## Impact

- **Code:** `ultrastate_codegen` with the receipt's templates; the tests of `ultrastate_codegen`, `ultrastate_reads`,
  `ultrastate_tla` and `ultrastate_sweep`; a new `scripts/check-receipts.py`; `examples.sh`, `example-receipt.py`,
  `example-explore.py`, `check-generated.py`, `proof-gate.py` and `conformance-gate.py` in `scripts/`, with their tests;
  the makefile and three workflows.
- **Cores are unchanged.** The check crates are generated once more, which makes no receipt stale.
- **All seven receipts move over without a run.** On 2026-12-17 the old hash of each matched its crates.
- **The four proofs** need one run of the gate, to write their first records.
- **The five explorations and the gate's scheduled models** run once more, in the first nightly run, to write theirs.
- **Documents:** `docs/PROOF_TRANSFER.md`, `AGENTS.md`, `README.md`, `conformance/README.md`,
  `examples/README.md`, and the READMEs of each example.
