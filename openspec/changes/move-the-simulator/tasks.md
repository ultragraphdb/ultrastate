Groups 1 and 4 change Longshore and need the user's agreement there. Groups 1 and 2 do not wait for each other.

## 1. Longshore: the feature `sim` goes

- [ ] 1.1 The user agrees to a change in Longshore; propose it there as `remove-sim-feature`, with its specifications
  `simulated-disk` and `model-checking` (D11)
- [ ] 1.2 Record what has to stay: the names of all tests, the trace hashes, the states and time of each exploration,
  the 17 bugs found, all at one commit, in a file of that change
- [ ] 1.3 The digest as ordinary code in `longshore_common`, for any engine whose world has a digest; the public getters
  for `ListenOpts` and the engine's limits, and its reset (D3)
- [ ] 1.4 The digests of the other seven crates without the feature; the three `check` files generic; `heard` under
  `--cfg longshore_explore`
- [ ] 1.5 `longshore_sim`, not published: the simulator, with `SimIo` as a type of its own that hands on every method of
  `Io`, checked by the lint (D4), and the 47 test files that belong to it
- [ ] 1.6 The tests, benchmarks and fuzzing targets import `longshore_sim`; the feature, the crates' dependencies on
  themselves, and `longshore::sim` go
- [ ] 1.7 The tests under the condition `feature = "sim"`: remove the condition where a test is worth keeping, and
  delete the others in a commit that names them (D3)
- [ ] 1.8 Scripts, CI, README files and docs.rs settings without the feature; the check of the packaged manifests also
  looks for `longshore_sim` and `ultrastate_sim`
- [ ] 1.9 Compare with 1.2: no test missing but those deleted in 1.7, same hashes, same states, same bugs; note the
  times

## 2. UltraState: `ultrastate_sim`

- [ ] 2.1 The crate: no dependencies, `publish = false`, this workspace's lints; built once with the Rust 1.89 it
  promises; `NOTICE` (D9, D10)
- [ ] 2.2 The joined chooser, the random numbers and the digest (D5, D7), with the tests of both sides
- [ ] 2.3 `ultrastate_sweep` uses them and exports the same names; its tests pass unchanged, and `make check-receipts`
  lists the same 13 current receipts as before; `.cargo/mutants.toml`, `scripts/mutants.sh` and the README's table of
  crates name the new places
- [ ] 2.4 The disk by plain calls, with `DiskError` (D6): files and directories, what is written and what is durable
- [ ] 2.5 Power loss, with a prefix of a write or any of its sectors; end of the process; files opened for durable
  writes; every fault by rate and by place, each documented with the real failure it stands for
- [ ] 2.6 The digest of the disk, and the test mode that compares kept digests with fresh ones
- [ ] 2.7 `contents()`, and a start from contents
- [ ] 2.8 The count of writes and directory changes made durable for want of room
- [ ] 2.9 Tests for each scenario of the specification, under an allocator that aborts; coverage near 100%; mutation
  testing of the new crate

## 3. The first comparison, before Longshore depends on it

- [ ] 3.1 In the scratch folder, put `ultrastate_sim` under a copy of `longshore_sim` and run Longshore's simulator
  tests: the same hashes
- [ ] 3.2 Note the lines written and correct the plan's later estimates
- [ ] 3.3 Commit and push UltraState, when the user asks for it: Longshore needs it on `main`

## 4. Longshore: the shared disk

- [ ] 4.1 `longshore_sim` rests on `ultrastate_sim` from the branch `main`, with the commit in the lock files (D9); its
  own disk and chooser go; the adapter keeps operations, buffers and Linux's error numbers
- [ ] 4.2 `longshore_explore` uses the joined chooser and aborts when a run departs from its list; the
  explorations of files fail if a write was made durable for want of room (D6)
- [ ] 4.3 Compare with 1.2 again: hashes, states, bugs and times
- [ ] 4.4 `cargo package` of every published crate succeeds, and no manifest names either simulator

## 5. The trial

- [ ] 5.1 Raise the trial's commit of Longshore, with `ultrastate_sim` from the working copy; levels 1 and 2 give the
  same counts, and the 14 bugs are found (D8, 4a)
- [ ] 5.2 The trial's I/O on the disk itself, without `SimIo`; it uses `contents()`, and fails if an unsynced write was
  made durable for want of room
- [ ] 5.3 Levels 1 and 2 again: the same starting points, rules 1 to 5 kept, the 14 bugs found; a difference in states
  is explained in the trial's note

## 6. UltraGraphDB, and the plan

- [ ] 6.1 The user agrees to a change of the plan in UltraGraphDB; tasks 3.1 to 3.3 and the design of
  `stage-6-5-tile-store` then name `ultrastate_sim` for the grid's faults, and `SimStorage` is no longer extended
- [ ] 6.2 Tell UltraGraphDB what changes for its log when it raises its commit of Longshore: the imports, its own
  feature `sim`, its tests under that condition, and the branch `main` of UltraState (D9)
- [ ] 6.3 Step 1 in `2026-12-17-simulated-disk-and-network.md` marked as done, with the result
- [ ] 6.4 `make format && make fix`, `make build`, `make test`
