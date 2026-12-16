## Why

TLAPS proves the Synod's specification safe for every size. The generated Rust is compared with the
specification only on the states an exploration reaches and on the pairs the obligations evaluate. So
the proof says nothing about the Rust beyond what can be explored, which for 3 priests ends at a few
ballots.

The comparison also had two holes, found by planting errors in a crate with 50 ballots: a step that
goes wrong in a rare state by reading a field it should not, and an operator that is wrong for one
value of an arm whose calls the obligations abstract. Both passed.

## What Changes

- **Agreement on every node and event.** The obligations' pairs, and two analyses of the fields each arm
  reads, decide that `step` and `Step` agree on every node of `Node`, reachable or not, and every event.
- **The reads of the generated `step`** are found in the source Cargo compiles, by a new crate,
  `ultrastate_reads`, and must lie within those of the same arm of `Step`.
- **Refused forms.** `ultrastate_reads` refuses a source that the analysis would misread: hidden state, code
  that differs between builds, names that mean something else, and files that are not read.
- **Types that show what they hold.** The core's structs and variants must have exactly the fields α reads,
  and its getters and conversions must give them unchanged.
- **Second fillings.** Each pair of a joint check is compared again with the fields not read at other
  values, so that keeping a field and writing it a constant differ.
- **Abstracted arms** run the Rust on every value of the fields they read.
- **The argument is written down** in `docs/PROOF_TRANSFER.md`, with what each step rests on, crashes and
  restarts included, and the rules a calling program must keep.

## Capabilities

### Modified Capabilities
- `tla_conformance`: step agreement covers every node and event; the receipt claims it.

## Impact

- **New crate** `ultrastate_reads`, on `syn`, which the workspace already locks. Check crates depend on
  it; generated cores do not.
- **Generated cores are unchanged.** The check crates of all four examples are generated again. Their
  receipts follow.
- **Time.** The mode `obligation_steps` takes 1 s for the Synod at its committed size and 2 minutes at
  50 ballots. Multi-Paxos's, 1,285 s before, about doubles.
