All implementation work stays inside `crates/ultrastate_sim` (zero external dependencies,
`#![deny(unsafe_code)]`, `publish = false`, `rust-version = "1.89"`, files under ~400 lines,
Apache-2.0 headers, private fields, static dispatch, mirrored `tests/` and `tests/sealed/`).
Multi-machine `Cluster`, `Clock`, `ScriptedPeer`, and `IoQueue` live in the follow-on change
`add-cluster-sim-and-io-queue`. Longshore's relocation (`move-network-simulator-to-ultrastate`)
depends only on this change landing on UltraState `main`.

## 1. `PacketLink`, shared `Fault` constants, `Disk` extensions, MSRV `1.89`, and `NOTICE`

- [x] 1.1 Set `rust-version = "1.89"` explicitly in `crates/ultrastate_sim/Cargo.toml` (matching
  Longshore's MSRV) and add the 11 shared network/packet `Fault` constants (`CONNECT_REFUSED`,
  `RESET`, `SHORT_SEND`, `PARTIAL_RECV`, `DELAY`, `UDP_DROP`, `REORDER`, `LOSS`, `DUPLICATE`,
  `POWER_LOSS`, `PLACED`) in `src/types/fault/` with unit tests.
- [x] 1.2 Port `PacketError`, `End`, `PacketSizes`, `PacketFaults`, `PacketCounts`, and
  `PacketLink` (`mod.rs`, `ring.rs`, `flight.rs`, `digest.rs`) from Longshore's
  `crates/longshore_sim/src/packet.rs` and `packet/link.rs`, preserving Carver Automation
  Corporation provenance comments, adding `with_chooser` and canonical free-list-independent
  `Digest`, and adding mirrored unit tests plus `tests/sealed/` zero-allocation checks.
- [x] 1.3 Extend `Disk` (Gap 9):
  - opt-in `byte_short_write` rate + `PlacedFault::ByteShortWrite` (`len >= 2`; disabled inside
    sectors on `OpenFlags::direct` handles),
  - `short_read` rate + `PlacedFault::ShortRead` (`avail >= 2`; `Fail` on non-reads),
  - `OpenFlags::direct` (default `false`): check `file_off`, `len`, and buffer pointer alignment on
    `read`/`write`, per-piece length and pointer on `write_gather`, and `file_off`/`len` on `punch`,
    returning `DiskError::Invalid` on mismatch,
  - `Disk::datasync`: refuse directory handles with `DiskError::Invalid`; on regular files flush
    file data/size, fail identically to `Disk::sync`, and document the metadata-free model.
  Confirm zero-rate calls draw nothing and add unit + aligned-buffer + sealed tests.
- [x] 1.4 Update root `NOTICE` and `crates/ultrastate_sim/src/lib.rs` exports and crate docs.

## 2. Plain-call `Sockets`, `PacketMarks`, cuts, faults, and two-phase hooks

- [x] 2.1 Add `NetError` (including `WouldBlock`, `NoFileSlots`, `ConnectionReset`,
  `ConnectionRefused`, `Io`), `NetConfig`, `NetFaults`, `NetFaultCounters`, `NetAddr`, `Shut`, and
  `PlacedNetFault` (`Fail`, `ConnectRefused`, `Reset`, `ShortSend`, `PartialRecv`, `BitFlip`,
  `UdpDrop`) under `src/{errors,types}`, pre-allocating capacities for sockets, routes, cuts, and
  placed faults.
- [x] 2.2 Implement `Sockets` (`mod.rs`, `stream.rs`, `stream_io.rs`, `datagram.rs`, `routes.rs`,
  `cuts.rs`, `packet_marks.rs`, `hooks.rs`, `digest.rs`): IP and Unix listen/connect/accept
  (`SO_REUSEPORT`, derived peer address), stream send/recv/shutdown/close, UDP bind/connect/send/recv,
  routes with segment sizes and path limits, `cut_reset`, TCP-stall / UDP-drop `cut_silent`, `heal`,
  `PacketMarks` (diagnostic packet-length log gated under `#[cfg(not(ultrastate_explore))]`),
  canonical history-free `Digest`, and the 6 two-phase hooks (`accept_into_range`, `recv_state`,
  `maybe_reset`, `packet_marks_ahead`, `take_rx`, woken-peer reporting on `send`).
- [x] 2.3 Add mirrored unit tests covering every socket op, fault rate, placed fault (including
  mismatched ops and 1-byte transfers), `cut_reset` vs. TCP/UDP `cut_silent`, packet-boundary
  marks, two-phase hooks, and canonical digest equality/inequality, plus `tests/sealed/` coverage.

## 3. Verification, mutation testing, and Longshore scratch parity check

- [x] 3.1 Verify `scripts/license-headers.py --check`, `cargo fmt`, workspace
  `cargo clippy --workspace --all-targets -- -D warnings` (plus `--cfg ultrastate_explore` on
  `ultrastate_sim`), `cargo test -p ultrastate_sim` (291 unit + 4 sealed tests),
  `cargo tree -p ultrastate_sim -e normal` (zero external deps), and Rust `1.89` compatibility
  (`cargo +1.89 test -p ultrastate_sim`: 291 unit + 4 sealed tests). Note: `make fix` (`--fix`)
  is blocked in the sandbox by clippy's parent lock server; `cargo clippy --workspace --all-targets -- -D warnings`
  passed with zero warnings.
- [x] 3.2 Run `scripts/mutants.sh --full --crate ultrastate_sim` across all new and edited files:
  1,172 mutants tested (`1,106 caught, 66 unviable, 0 missed, 0 timeouts`); 12 new single-mutant
  equivalent exclusions recorded in `.cargo/mutants.toml` and verified via `comm -13` (13 total
  including the pre-existing `Digester::digest` entry).
- [x] 3.3 Run Longshore's `longshore_sim` suites (`sim_traces`, `sim_packet`, `sim_sockets`,
  `sim_packets`, `sim_recv_zc`, `sim_send_zc`, `sim_armed_faults`, `sim_disk`, `sim_storage`, and
  remaining targets — 21 `test result: ok` lines covering all 19 test binaries, lib, and doctests)
  in a scratch copy path-patched to this working copy's `ultrastate_sim`; all passed with identical
  trace hashes and outcomes.
- [x] 3.4 Record final LOC counts (3,170 lines across new `src/` files; 9,663 lines total in
  `crates/ultrastate_sim/src/`, max file `disk_ops.rs` = 384 lines; `stream.rs` = 317,
  `stream_io.rs` = 261) and update `ARCHITECTURE_TRANSITION_ROCQ.md` Phase 4 status. Pending merge
  of branch `relocate-network-simulator` to `main` to unblock Longshore's
  `move-network-simulator-to-ultrastate`.