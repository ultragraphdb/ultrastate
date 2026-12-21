## Why

Every proof UltraState runs — of its own examples, and of Longshore's and UltraGraphDB's crates — will be a Rocq proof.
Rocq is compute bound: one lemma takes from under a second to the five-minute cap, and a specification has hundreds. Today
the work around a Rocq run exists only in the experiment (`experiments/rocq/` on `explore-rocq-from-tla`): a Python
driver plans and runs the lemmas, and `capped.sh` caps each run's memory and time. Neither exists in an external
repository, and neither skips a lemma that was already proved.

`add-receipt-binary` gives the Rocq record and the commands `rocq-known` and `rocq-record`. This change adds the gate that
uses them: it plans the jobs, skips what the record holds, runs the rest under caps, and records what Rocq accepts. It is
the Rocq counterpart of `scripts/proof-gate.py`, written in Rust so an external repository can pin and install it.

## What Changes

- A command `gate` of the binary `ultrastate_receipts` (design decides between a command and a sibling crate) that:
  - plans one job per lemma file in a proof folder;
  - skips each lemma the Rocq record holds as proved, keyed by the lemma's SHA-256, every shared library file's SHA-256
    and the Rocq version;
  - runs `rocq compile` on the rest in parallel, each under a memory cap and a wall-clock cap that covers the whole process
    tree;
  - checks the installed Rocq version against the version the repository pins;
  - records a lemma only when Rocq accepted it; a refusal and a cap are reported, never recorded;
  - matches the refusals of planted proofs against `conformance/refused/proofs.txt`;
  - reports per lemma: proved, recorded, refused, capped (memory or time), and the exit status sums them up.
- `--root DIR` runs the gate on another repository's proof folders, with its own record, library and refused list.
- `capped.sh` is replaced by the gate's own caps.
- Not changed: generating the lemma files stays with the generator (today the experiment's `hybrid.py`); `proof-gate.py`
  keeps the TLAPS proofs in Python until they are retired.

## Capabilities

### New Capabilities
- `rocq_proof_gate`: planning, skipping, capped parallel runs, version check and recording of Rocq proofs, in this
  repository and in external ones.

### Modified Capabilities
<!-- None: ultrastate_receipts' Rocq record and commands are defined by add-receipt-binary, which this change uses as is. -->

## Impact

- **Prerequisites:** `add-receipt-binary` with its group 5 (the Rocq record, `rocq-known`, `rocq-record`), and the shared
  Rocq library placed in the repository (task 5.0 there).
- **Code:** `crates/ultrastate_receipts` gains the gate, or a new crate depends on it; a make target and a CI workflow run
  the gate on changed proof folders.
- **Dependencies:** none beyond the standard library and `sha2`; process groups and resource sampling through `libc` on
  macOS and Linux if the standard library does not suffice (decided in design).
- **External repositories:** Longshore's TCP deadlines check is the first user; it installs the binary from a pinned
  commit, as with the receipts.
