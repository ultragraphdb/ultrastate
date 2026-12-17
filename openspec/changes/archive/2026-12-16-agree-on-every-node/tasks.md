## 1. The reads of the generated step

- [x] 1.1 `ultrastate_reads`: the fields each arm of `step` reads, from the core's source
- [x] 1.2 Refuse the constructs the analysis rests on being absent
- [x] 1.3 Tests for each form followed, each not followed and each refusal
- [x] 1.4 Every `mod` leads to a file read; only known items, attributes, macros and implementations
- [x] 1.5 Every struct and variant has the fields α reads; getters and conversions give them unchanged

## 2. The comparison

- [x] 2.1 Pairs with the unread fields at second values
- [x] 2.2 Classes of an abstracted arm, and the generated `step` on every value of the fields it reads
- [x] 2.3 The check crate compares the reads and runs both comparisons
- [x] 2.4 Plant errors at 50 ballots, and confirm that each is caught
- [x] 2.5 Compare results as Rust values
- [x] 2.6 Fixtures with planted errors in the generator's tests

## 3. The argument

- [x] 3.1 `docs/PROOF_TRANSFER.md`
- [x] 3.2 An independent review that tries to break the check and the argument; fix what it finds
- [x] 3.3 README, the proof's README and the receipt's claims

## 4. The committed examples

- [x] 4.1 Generate the check crates of the four examples again
- [x] 4.2 `make format`, `make fix`, and the tests of the crates changed

## Next

The other examples come next. Their check crates are generated again here, because the old ones no longer
compile. Their proofs follow, and so do the six receipts of all examples, the Synod's included. `../../../notes/archive/2026-12-16-next-examples.md` lists what is open.
