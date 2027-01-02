Prerequisite: `relocate-network-simulator` is merged on `main`. All implementation work stays
inside `crates/ultrastate_sim` (zero external dependencies, `#![deny(unsafe_code)]`,
`publish = false`, `rust-version = "1.89"`, files under ~400 lines, Apache-2.0 headers, private
fields, static dispatch, mirrored `tests/` and `tests/sealed/`). Longshore's
`move-network-simulator-to-ultrastate` does not depend on this change.

## 0. Prerequisite

- [x] 0.1 Confirm `relocate-network-simulator` is merged on UltraState `main` (`b01470e`, PR #1).

## 1. `Clock`, `Machine`, and `Cluster`

- [x] 1.1 Implement `Clock` (`global_now_ns` causality clock separate from drifted local monotonic
  reading and jumpable wall clock `wall_ns`/`unix_secs`) and `Machine` (owns `Disk`, `Clock`, and
  socket range with independent `process_exit`, `power_loss`, `wipe_disk`, and `restore_disk` via
  `Disk::contents()`).
- [x] 1.2 Implement `Cluster` (`N` machines over shared `Sockets`, distinct from point-to-point
  `PacketLink`) with asymmetric one-way `cut_silent` (UDP drop / TCP `WouldBlock` stall),
  `cut_reset`, `heal`, and duplicate-process binding per node ID for Rule 6 fencing checks.
- [x] 1.3 Add `digest_timed` and `digest_untimed` modes on `Machine` and `Cluster` (omitting
  monotonic clock ticks in untimed mode) plus mirrored unit and `tests/sealed/` tests.

## 2. Protocol-agnostic `ScriptedPeer`

- [x] 2.1 Implement `PeerAction` (`Stall`, `Close`, `RecvThenClose`, `Flood`, `SendBytes`,
  `FlipBit`, `ReplayLast`) and passive `ScriptedPeer` backed by static or pre-allocated fixed
  buffers, stepping against `Sockets` or `PacketLink` with zero protocol awareness.
- [x] 2.2 Add mirrored unit tests (covering raw forged/replayed bytes, bit flips, stalls, closes,
  and floods) plus `tests/sealed/` zero-allocation tests.

## 3. Opt-in split start-and-poll `IoQueue`

- [x] 3.1 Add `QueueError` (`Full`, `TooLong`, `BadOpId`, `Disk`, `Net`), `QueueConfig`
  (`max_slots`, `payload_arena_bytes`, `max_op_bytes`), and full disk+network `IoOp` variants.
- [x] 3.2 Implement `IoQueue` (`submit -> OpId` copying payloads into the pre-allocated arena,
  `Chooser`-ordered `poll` with optional `DELAY`/`REORDER`, `process_exit` dropping pending disk
  ops while allowing pending network `Send`s to escape via `Chooser`, `power_loss` settling pending
  network `Send`s, all pending disk mutations, and pending `Sync`/`Datasync` ops via `Chooser`
  before `Disk::power_loss`, and canonical slot-index-free `Digest`).
- [x] 3.3 Add mirrored unit tests covering concurrent write reordering, escaping in-flight network
  sends, non-write mutation settlement on `power_loss`, `QueueError::{Full, TooLong}`, canonical
  digest equality across slot reuse, and `tests/sealed/` coverage.

## 4. End-to-end validation, mutation testing, and MSRV check

- [x] 4.1 Build an end-to-end validation harness (adapting `election_node` or a minimal replicated
  node over `Cluster`, `IoQueue`, and `ScriptedPeer`):
  - exhaustive single-node exploration (`Chooser::scripted`) with planted bugs breaking each of
    `PROOF_TRANSFER.md` Rules 1–6 (including concurrent `Write`+`Send` crash before polling),
  - seeded multi-machine cluster run checked by `ultrastate_sweep::LinearizabilityTester`.
- [x] 4.2 Verify `scripts/license-headers.py --check`, `make format`, `make fix`,
  `cargo test -p ultrastate_sim` (`ultrastate_sim_tests` and `ultrastate_sim_sealed_tests`),
  `cargo tree -p ultrastate_sim -e normal`, and Rust `1.89` build compatibility.
- [x] 4.3 Run `scripts/mutants.sh --crate ultrastate_sim`; kill every surviving mutant with a test
  or record verified equivalent mutants in `.cargo/mutants.toml` (confirmed with `comm`).
- [x] 4.4 Record final LOC counts and update `ARCHITECTURE_TRANSITION_ROCQ.md` Phase 4 status.
