## 1. The core alone

- [x] 1.1 `trials/synod_node`: a workspace of its own, with `paxos_single` by path and Longshore at `8ea679a8`; confirm
  that UltraState's `Cargo.lock` does not change
- [x] 1.2 `scripts/trial.sh` and `make trial-synod-node`: build in release with Longshore's exploration flag, in a
  target folder that stays warm
- [x] 1.3 Level 0: count the states of a node, and the pairs of state and event, for nodes 0, 1 and 2 (D7)
- [x] 1.4 If level 0 alone exceeds 20 million pairs, stop and report before writing the program. *It did:* 93.7 million
  if any message may arrive. D2 now offers only what arrives in the cluster: 84,095 pairs for the three nodes together
- [x] 1.5 The user agrees to the change of D2

## 2. The program

- [x] 2.1 The bytes of a message and of a record, with checksum and group, read through the core's checked constructors;
  tests for each type, each altered byte and each wrong length
- [x] 2.2 The trait for I/O (D4), and its implementation on the simulator
- [x] 2.3 The store: create, start, store (D3); tests for each row of D6
- [x] 2.4 The loop: step, store, then send; the outcome told only after the store

- [x] 2.5 Leave damaged blocks to the file system, as the user decided: the store without checksum and second copy, and
  the advice in `PROOF_TRANSFER.md` and in the book

## 3. The check

- [x] 3.1 The checker with rules 1 to 5 (D5)
- [x] 3.2 The scenario: local events, messages and bad bytes (D2), power loss and process end between any two steps
- [x] 3.3 What the digest holds; the explorer's audit of merged worlds passes
- [x] 3.4 The exploration in pieces between roots, layer by layer, so that every core works; the two checks of it (D7)
- [x] 3.5 The table of faults against events, with the pairs that never occurred
- [x] 3.6 The fourteen planted bugs (D8), each found under its rule at the lowest level that can show it

## 4. The measurement

- [x] 4.1 Level 1 for the three nodes: states, time and memory
- [x] 4.2 Level 2, only if level 1 found every state
- [x] 4.3 If a level is too large, the reductions of D7 in their order, each measured. *Not needed:* both levels closed
- [x] 4.4 A violation in the program itself: report it, correct it, and keep its sequence of answers as a test. *The
  exploration found none*

## 5. The result

- [x] 5.1 A note in `openspec/notes/` with the table of levels, the faults against events, what the trait lacked, an
  estimate for Multi-Paxos, Raft and VSR, and the recommendation of D9
- [x] 5.2 Correct step 0 and the decisions of `2026-12-17-simulated-disk-and-network.md` accordingly
- [x] 5.3 Ask the user: move the simulator, or not. *Approved on 2026-12-17:* it moves, in a change of its own
- [x] 5.4 Keep what the move needs, and remove the rest. *Kept:* the program, as the template for the generated crate;
  the checks, their counts and the planted bugs, as a test of the moved simulator. *Removed:* the two choices of
  messages that D2 rejected. Their counts stay in D7
