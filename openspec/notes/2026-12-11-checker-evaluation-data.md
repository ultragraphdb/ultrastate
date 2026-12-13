# Data: Rust TLA+ checkers against TLC, 2026-12-11

The measurements behind [`2026-12-11-design.md`](2026-12-11-design.md), section *Evidence*. Every number here was measured on the machine below; nothing is copied from the tools' READMEs.

## Setup

- **Machine:** Apple Silicon arm64, 16 cores, 128 GB, macOS.
- **Watchdog:** every checker run went through `capped.py`: the whole process group capped at 16,000 MB resident memory and 600 s, sampled every 0.2 s, killed past either. One run hit the cap (fabracht, below).
- **Timing:** `/usr/bin/time -l` real seconds and maximum RSS. The watchdog's own wall time has a 0.2 s floor and is used only where `/usr/bin/time` is missing.
- **One run at a time**, so timings do not compete.
- **Reference:** TLC `tla2tools.jar` v1.7.4 (TLC2 2.19, rev 5a47802), Temurin JDK 21.0.13.1+2 aarch64, `-XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g`.
- **Specs:** tlaplus/Examples at `efba04f` (2026-12-04), configs unchanged. Specs that `EXTEND` the TLAPS proof library could not be parsed by any tool without it, so `TLAPS`, `FiniteSetTheorems`, `NaturalsInduction`, `SequenceTheorems`, `WellFoundedInduction`, `BagsTheorems` (tlapm `451dd89`) and CommunityModules `Functions`, `Folds` were copied into `Paxos/`, `PaxosHowToWinATuringAward/` and `ewd840/`. The runs that failed with status 150 before that are in the log below.

| Tool | Commit | Version | Build s | Build peak MB | Mode flags |
|---|---|---|---|---|---|
| tlx | `e5efd88` | 0.3.0 | 146 | 5,461 | default; `-tlc` for TLC-identical counts |
| bbcvc tla-rs (`tla-tools`) | `f1f6c66` | 0.3.0 | 20 | 2,188 | |
| tla-mc, excluded | `980693b` | 0.4.2 | 16 | 491 | interpreted; `-compile` builds a native checker per spec |
| fabracht tla-rs (`tla-checker`), excluded | `8713e0b` | 0.24.13 | 47 | 2,511 | |
| diodor, excluded | `9c6007a` | 0.2.0 | 71 | 1,825 | |

Rust 1.100.1 for all builds except tlx, which pins 1.93.0. Build times include fetching dependencies into an empty cache.

## Models

| Id | Directory under `specifications/` | Spec | Config |
|---|---|---|---|
| MCPaxos | `Paxos` | `MCPaxos.tla` | `MCPaxos.cfg` |
| MCVoting | `Paxos` | `MCVoting.tla` | `MCVoting.cfg` |
| MCPaxosTiny | `PaxosHowToWinATuringAward` | `MCPaxos.tla` | `MCPaxosTiny.cfg` |
| PaxosCommit | `transaction_commit` | `PaxosCommit.tla` | `PaxosCommit.cfg` |
| MultiPaxos_small | `MultiPaxos-SMR` | `MultiPaxos_MC.tla` | `MultiPaxos_MC_small.cfg` |
| DieHard | `DieHard` | `DieHard.tla` | `DieHard.cfg` |
| TCommit | `transaction_commit` | `TCommit.tla` | `TCommit.cfg` |
| TwoPhase | `transaction_commit` | `TwoPhase.tla` | `TwoPhase.cfg` |
| EWD840 | `ewd840` | `EWD840.tla` | `EWD840.cfg` |
| SyncTermDet | `ewd840` | `SyncTerminationDetection.tla` | `SyncTerminationDetection.cfg` |
| DisruptorLive | `Disruptor` | `MCDisruptor_MPMC.tla` | `MCDisruptor_MPMC_liveliness.cfg` |
| ReadersWriters | `ReadersWriters` | `MC.tla` | `MC.cfg` |
| MCLamportMutex | `lamport_mutex` | `MCLamportMutex.tla` | `MCLamportMutex.cfg` |
| RefinementBad | `SpecificationRefinement` | `bad.tla` | `bad.cfg` |
| RTHourClock | `SpecifyingSystems/RealTime` | `MCRealTimeHourClock.tla` | `MCRealTimeHourClock.cfg` |

## Which run each cell reports

- TLC, bbcvc and tla-mc (excluded) interpreted: the phase-3 reruns, the only ones timed with `/usr/bin/time` and made with the proof-library modules in place.
- tlx default and tlx `-tlc` at 1 worker: phase 2. tlx `-tlc` at 8 workers and every RTHourClock cell: phase 4.
- tla-mc `-compile` (excluded): *cold* includes building the generated checker with Cargo; *warm* reruns from its cache.
- Excluded tools: their last run per cell, before they were dropped.

## Results per model

`w` is the number of workers. *trace* is the counterexample's length. On a violation, the states counted before the checker stopped depend on search order, for TLC too; the trace length is what is compared.

### MCPaxos  (TLC w1: pass, distinct 25, depth 9)
| tool | w | outcome | distinct | generated | depth | trace | wall s | peak MB | note |
|---|---|---|---|---|---|---|---|---|---|
| TLC | 1 | pass | 25 | 82 | 9 | – | 0.74 | 198.1 |  |
| TLC | 8 | pass | 25 | 82 | 9 | – | 0.73 | 193.5 |  |
| tlx default | 1 | pass | 25 | 82 | 9 | – | 0.13 | 44.4 |  |
| tlx default | 8 | pass | 25 | 82 | 9 | – | 0.08 | 28.9 |  |
| tlx -tlc | 1 | pass | 25 | 82 | 9 | – | 0.08 | 26.0 |  |
| tlx -tlc | 8 | pass | 25 | 82 | 9 | – | 0.08 | 28.7 |  |
| bbcvc tla-rs | 1 | pass | 25 | 82 | 9 | – | 0.06 | 18.8 |  |
| bbcvc tla-rs | 8 | pass | 25 | 82 | 9 | – | 0.06 | 19.1 |  |

### MCVoting  (TLC w1: pass, distinct 77, depth 11)
| tool | w | outcome | distinct | generated | depth | trace | wall s | peak MB | note |
|---|---|---|---|---|---|---|---|---|---|
| TLC | 1 | pass | 77 | 451 | 11 | – | 0.81 | 250.0 |  |
| TLC | 8 | pass | 77 | 451 | 11 | – | 0.77 | 247.6 |  |
| tlx default | 1 | pass | 77 | 451 | 11 | – | 0.15 | 47.1 |  |
| tlx default | 8 | pass | 77 | 451 | 11 | – | 0.13 | 48.0 |  |
| tlx -tlc | 1 | pass | 77 | 451 | 11 | – | 0.09 | 37.5 |  |
| tlx -tlc | 8 | pass | 77 | 451 | 11 | – | 0.08 | 39.2 |  |
| bbcvc tla-rs | 1 | pass | 77 | 451 | 11 | – | 0.06 | 18.3 |  |
| bbcvc tla-rs | 8 | pass | 77 | 451 | 11 | – | 0.06 | 18.5 |  |

### MCPaxosTiny  (TLC w1: pass, distinct 3921, depth 17)
| tool | w | outcome | distinct | generated | depth | trace | wall s | peak MB | note |
|---|---|---|---|---|---|---|---|---|---|
| TLC | 1 | pass | 3921 | 23563 | 17 | – | 1.79 | 782.8 |  |
| TLC | 8 | pass | 3921 | 23563 | 17 | – | 1.07 | 768.7 |  |
| tlx default | 1 | pass | 3921 | 23563 | 17 | – | 0.28 | 68.3 |  |
| tlx default | 8 | pass | 3921 | 23563 | 17 | – | 0.15 | 71.8 |  |
| tlx -tlc | 1 | pass | 3921 | 23563 | 17 | – | 0.27 | 69.9 |  |
| tlx -tlc | 8 | pass | 3921 | 23563 | 17 | – | 0.15 | 73.0 |  |
| bbcvc tla-rs | 1 | pass | 3921 | 23563 | 17 | – | 1.01 | 20.4 |  |
| bbcvc tla-rs | 8 | pass | 3921 | 23563 | 17 | – | 0.53 | 23.1 |  |

### PaxosCommit  (TLC w1: pass, distinct 1321761, depth 28)
| tool | w | outcome | distinct | generated | depth | trace | wall s | peak MB | note |
|---|---|---|---|---|---|---|---|---|---|
| TLC | 1 | pass | 1321761 | 16959159 | 28 | – | 124.81 | 2005.4 |  |
| TLC | 8 | pass | 1321761 | 16959159 | 28 | – | 17.19 | 3021.8 |  |
| tlx default | 1 | pass | 119992 | 1545109 | 28 | – | 0.53 | 71.0 | symmetry-reduced (default mode) |
| tlx default | 8 | pass | 119992 | 1545109 | 28 | – | 0.18 | 77.6 | symmetry-reduced (default mode) |
| tlx -tlc | 1 | pass | 1321761 | 16959159 | 28 | – | 2.15 | 142.3 |  |
| tlx -tlc | 8 | pass | 1321761 | 16959159 | 28 | – | 0.29 | 141.0 |  |
| bbcvc tla-rs | 1 | pass | 1321761 | 16959159 | 28 | – | 92.78 | 484.9 |  |
| bbcvc tla-rs | 8 | pass | 1321761 | 16959159 | 28 | – | 26.1 | 829.1 |  |

### MultiPaxos_small  (TLC w1: pass, distinct 343796, depth 28)
| tool | w | outcome | distinct | generated | depth | trace | wall s | peak MB | note |
|---|---|---|---|---|---|---|---|---|---|
| TLC | 1 | pass | 343796 | 736012 | 28 | – | 17.1 | 2333.3 |  |
| TLC | 8 | pass | 343796 | 736012 | 28 | – | 3.28 | 2895.8 |  |
| tlx default | 1 | pass | 343796 | 736012 | 28 | – | 2.59 | 148.2 |  |
| tlx default | 8 | pass | 343796 | 736012 | 28 | – | 0.71 | 188.2 |  |
| tlx -tlc | 1 | pass | 343796 | 736012 | 28 | – | 2.52 | 149.9 |  |
| tlx -tlc | 8 | pass | 343796 | 736012 | 28 | – | 0.66 | 188.5 |  |
| bbcvc tla-rs | 1 | pass | 343796 | 736012 | 28 | – | 15.14 | 123.0 |  |
| bbcvc tla-rs | 8 | pass | 343796 | 736012 | 28 | – | 4.8 | 189.0 |  |

### DieHard  (TLC w1: violation, distinct 14, depth 7, trace 7)
| tool | w | outcome | distinct | generated | depth | trace | wall s | peak MB | note |
|---|---|---|---|---|---|---|---|---|---|
| TLC | 1 | violation | 14 | 73 | 7 | 7 | 0.63 | 134.8 |  |
| TLC | 8 | violation | 16 | 84 | 9 | 9 | 0.65 | 135.9 | trace len 9 vs TLC w1 7 |
| tlx default | 1 | violation | 14 | 73 | 7 | 7 | 0.03 | 25.9 |  |
| tlx default | 8 | violation | 14 | 73 | 7 | 7 | 0.02 | 27.1 |  |
| tlx -tlc | 1 | violation | 14 | 73 | 7 | 7 | 0.03 | 24.5 |  |
| tlx -tlc | 8 | violation | 14 | 73 | 7 | 7 | 0.02 | 25.8 |  |
| bbcvc tla-rs | 1 | violation | 14 | 73 | 7 | 7 | 0.01 | 11.1 |  |
| bbcvc tla-rs | 8 | violation | 14 | 73 | 7 | 7 | 0.01 | 11.3 |  |

### TCommit  (TLC w1: pass, distinct 34, depth 7)
| tool | w | outcome | distinct | generated | depth | trace | wall s | peak MB | note |
|---|---|---|---|---|---|---|---|---|---|
| TLC | 1 | pass | 34 | 94 | 7 | – | 0.64 | 132.5 |  |
| TLC | 8 | pass | 34 | 94 | 7 | – | 0.64 | 131.3 |  |
| tlx default | 1 | pass | 13 | 37 | 7 | – | 0.03 | 28.9 | symmetry-reduced (default mode) |
| tlx default | 8 | pass | 13 | 37 | 7 | – | 0.03 | 30.2 | symmetry-reduced (default mode) |
| tlx -tlc | 1 | pass | 34 | 94 | 7 | – | 0.02 | 27.5 |  |
| tlx -tlc | 8 | pass | 34 | 94 | 7 | – | 0.02 | 29.5 |  |
| bbcvc tla-rs | 1 | pass | 34 | 94 | 7 | – | 0.0 | 10.6 |  |
| bbcvc tla-rs | 8 | pass | 34 | 94 | 7 | – | 0.0 | 10.8 |  |

### TwoPhase  (TLC w1: pass, distinct 288, depth 11)
| tool | w | outcome | distinct | generated | depth | trace | wall s | peak MB | note |
|---|---|---|---|---|---|---|---|---|---|
| TLC | 1 | pass | 288 | 1146 | 11 | – | 0.66 | 144.6 |  |
| TLC | 8 | pass | 288 | 1146 | 11 | – | 0.65 | 141.8 |  |
| tlx default | 1 | pass | 80 | 318 | 11 | – | 0.05 | 32.1 | symmetry-reduced (default mode) |
| tlx default | 8 | pass | 80 | 318 | 11 | – | 0.05 | 35.0 | symmetry-reduced (default mode) |
| tlx -tlc | 1 | pass | 288 | 1146 | 11 | – | 0.03 | 32.0 |  |
| tlx -tlc | 8 | pass | 288 | 1146 | 11 | – | 0.03 | 34.6 |  |
| bbcvc tla-rs | 1 | pass | 288 | 1146 | 11 | – | 0.01 | 12.4 |  |
| bbcvc tla-rs | 8 | pass | 288 | 1146 | 11 | – | 0.01 | 12.7 |  |

### EWD840  (TLC w1: pass, distinct 302, depth 9)
| tool | w | outcome | distinct | generated | depth | trace | wall s | peak MB | note |
|---|---|---|---|---|---|---|---|---|---|
| TLC | 1 | pass | 302 | 2001 | 9 | – | 0.75 | 180.7 |  |
| TLC | 8 | pass | 302 | 2001 | 9 | – | 0.73 | 175.9 |  |
| tlx default | 1 | pass | 302 | 2001 | 9 | – | 0.05 | 34.3 |  |
| tlx default | 8 | pass | 302 | 2001 | 9 | – | 0.05 | 37.2 |  |
| tlx -tlc | 1 | pass | 302 | 2001 | 9 | – | 0.05 | 33.8 |  |
| tlx -tlc | 8 | pass | 302 | 2001 | 9 | – | 0.05 | 36.5 |  |
| bbcvc tla-rs | 1 | pass | 302 | 2001 | 9 | – | 0.03 | 15.2 |  |
| bbcvc tla-rs | 8 | pass | 302 | 2001 | 9 | – | 0.03 | 15.2 |  |

### SyncTermDet  (TLC w1: pass, distinct 129, depth 1)
| tool | w | outcome | distinct | generated | depth | trace | wall s | peak MB | note |
|---|---|---|---|---|---|---|---|---|---|
| TLC | 1 | pass | 129 | 3722 | 1 | – | 0.68 | 152.0 |  |
| TLC | 8 | pass | 129 | 3722 | 1 | – | 0.68 | 156.0 |  |
| tlx default | 1 | pass | 9 | 356 | 1 | – | 0.05 | 33.5 | symmetry-reduced (default mode) |
| tlx default | 8 | pass | 9 | 356 | 1 | – | 0.05 | 36.3 | symmetry-reduced (default mode) |
| tlx -tlc | 1 | pass | 129 | 3722 | 1 | – | 0.03 | 30.8 |  |
| tlx -tlc | 8 | pass | 129 | 3722 | 1 | – | 0.03 | 32.9 |  |
| bbcvc tla-rs | 1 | pass | 129 | 3722 | 1 | – | 0.01 | 11.3 |  |
| bbcvc tla-rs | 8 | pass | 129 | 3722 | 1 | – | 0.01 | 11.3 |  |

### DisruptorLive  (TLC w1: pass, distinct 14365, depth 61)
| tool | w | outcome | distinct | generated | depth | trace | wall s | peak MB | note |
|---|---|---|---|---|---|---|---|---|---|
| TLC | 1 | pass | 14365 | 44581 | 61 | – | 1.82 | 773.7 |  |
| TLC | 8 | pass | 14365 | 44581 | 61 | – | 1.02 | 866.9 |  |
| tlx default | 1 | pass | 14365 | 44581 | 61 | – | 0.1 | 45.5 |  |
| tlx default | 8 | pass | 14365 | 44581 | 61 | – | 0.07 | 62.9 |  |
| tlx -tlc | 1 | pass | 14365 | 44581 | 61 | – | 0.1 | 45.2 |  |
| tlx -tlc | 8 | pass | 14365 | 44581 | 61 | – | 0.07 | 64.9 |  |
| bbcvc tla-rs | 1 | pass | 14365 | 44581 | 61 | – | 0.72 | 19.0 |  |
| bbcvc tla-rs | 8 | pass | 14365 | 44581 | 61 | – | 0.73 | 19.0 |  |

### ReadersWriters  (TLC w1: pass, distinct 21527, depth 13)
| tool | w | outcome | distinct | generated | depth | trace | wall s | peak MB | note |
|---|---|---|---|---|---|---|---|---|---|
| TLC | 1 | pass | 21527 | 59674 | 13 | – | 2.1 | 818.3 |  |
| TLC | 8 | pass | 21527 | 59674 | 13 | – | 1.33 | 868.2 |  |
| tlx default | 1 | pass | 21527 | 59674 | 13 | – | 0.1 | 41.9 |  |
| tlx default | 8 | pass | 21527 | 59674 | 13 | – | 0.05 | 45.8 |  |
| tlx -tlc | 1 | pass | 21527 | 59674 | 13 | – | 0.1 | 41.5 |  |
| tlx -tlc | 8 | pass | 21527 | 59674 | 13 | – | 0.05 | 46.2 |  |
| bbcvc tla-rs | 1 | pass | 21527 | 59674 | 13 | – | 0.9 | 22.9 |  |
| bbcvc tla-rs | 8 | pass | 21527 | 59674 | 13 | – | 0.92 | 22.4 |  |

### MCLamportMutex  (TLC w1: pass, distinct 724274, depth 61)
| tool | w | outcome | distinct | generated | depth | trace | wall s | peak MB | note |
|---|---|---|---|---|---|---|---|---|---|
| TLC | 1 | pass | 724274 | 2729079 | 61 | – | 11.55 | 2544.8 |  |
| TLC | 8 | pass | 724274 | 2729079 | 61 | – | 2.73 | 2859.3 |  |
| tlx default | 1 | pass | 724274 | 2729079 | 61 | – | 0.6 | 98.3 |  |
| tlx default | 8 | pass | 724274 | 2729079 | 61 | – | 0.13 | 128.0 |  |
| tlx -tlc | 1 | pass | 724274 | 2729079 | 61 | – | 0.59 | 96.7 |  |
| tlx -tlc | 8 | pass | 724274 | 2729079 | 61 | – | 0.12 | 126.4 |  |
| bbcvc tla-rs | 1 | pass | 724274 | 2729079 | 61 | – | 13.86 | 90.7 |  |
| bbcvc tla-rs | 8 | pass | 724274 | 2729079 | 61 | – | 3.21 | 154.8 |  |

### RefinementBad  (TLC w1: violation, distinct 12, depth 5, trace 5)
| tool | w | outcome | distinct | generated | depth | trace | wall s | peak MB | note |
|---|---|---|---|---|---|---|---|---|---|
| TLC | 1 | violation | 12 | 13 | 5 | 5 | 0.66 | 136.0 |  |
| TLC | 8 | violation | 13 | 15 | 5 | 5 | 0.66 | 138.5 |  |
| tlx default | 1 | violation | 12 | 13 | 5 | 5 | 0.02 | 27.6 |  |
| tlx default | 8 | violation | 13 | 15 | 5 | 5 | 0.02 | 28.6 |  |
| tlx -tlc | 1 | violation | 12 | 13 | 5 | 5 | 0.02 | 25.5 |  |
| tlx -tlc | 8 | violation | 13 | 15 | 5 | 5 | 0.02 | 27.4 |  |
| bbcvc tla-rs | 1 | violation | 12 | 13 | 5 | 5 | 0.01 | 12.3 |  |
| bbcvc tla-rs | 8 | violation | 12 | 13 | 5 | 5 | 0.01 | 12.5 |  |

### RTHourClock  (TLC w1: violation, distinct 216, trace 4)
| tool | w | outcome | distinct | generated | depth | trace | wall s | peak MB | note |
|---|---|---|---|---|---|---|---|---|---|
| TLC | 1 | violation | 216 | 696 | – | 4 | 0.67 | 141.8 |  |
| TLC | 8 | violation | 216 | 696 | – | 4 | 0.67 | 143.0 |  |
| tlx default | 1 | violation | 216 | 696 | 2 | 4 | 0.02 | 28.4 |  |
| tlx default | 8 | violation | 216 | 696 | 2 | 4 | 0.02 | 31.2 |  |
| tlx -tlc | 1 | violation | 216 | 696 | 2 | 4 | 0.02 | 28.2 |  |
| tlx -tlc | 8 | violation | 216 | 696 | 2 | 4 | 0.02 | 31.5 |  |
| bbcvc tla-rs | 1 | violation | 216 | 696 | 2 | 4 | 0.0 | 11.5 |  |
| bbcvc tla-rs | 8 | violation | 216 | 696 | 2 | 4 | 0.0 | 11.6 |  |

## Speed and memory relative to TLC

TLC time divided by the tool's, at the same number of workers, over the models both passed. Runs under 2 s are dominated by TLC's 0.6–0.9 s JVM start; the big three (MultiPaxos_small, MCLamportMutex, PaxosCommit) measure the checkers.

tlx default w1: n=15 median speedup 18.2x (min 5.4, max 235.5); median mem ratio 5.3x; big3 speedups [6.6, 19.3, 235.5]
tlx default w8: n=15 median speedup 14.6x (min 4.6, max 95.5); median mem ratio 5.2x; big3 speedups [4.6, 21.0, 95.5]
tlx -tlc w1: n=15 median speedup 21.0x (min 6.6, max 58.1); median mem ratio 6.7x; big3 speedups [6.8, 19.6, 58.1]
tlx -tlc w8: n=15 median speedup 22.7x (min 5.0, max 59.3); median mem ratio 6.3x; big3 speedups [5.0, 22.8, 59.3]
bbcvc tla-rs w1: n=15 median speedup 13.5x (min 0.8, max 68.0); median mem ratio 12.5x; big3 speedups [1.1, 0.8, 1.3]
bbcvc tla-rs w8: n=15 median speedup 12.8x (min 0.7, max 68.0); median mem ratio 12.3x; big3 speedups [0.7, 0.9, 0.7]

## The Synod cluster

`examples/paxos_part_time_parliament/spec/MCSynodCluster.tla` with `N = 3`, `MaxDecree = 1`, `Buggy = FALSE`, 8 workers, the same
machine. Library modules: TLAPS library (tlapm `451dd89`), CommunityModules `Functions` and `Folds` (`debd73d`),
Lamport's `Voting` and `Consensus` (tlaplus/Examples `efba04f`). tlx `e5efd88` with `-tlc -fpmem 1024 -maxmem 4096`
unless stated; `tla-rs` `f1f6c66`. Memory is the process group's resident size, sampled every 2 s.

| Run | `MaxBallot` | Outcome | Distinct | Generated | Depth | Wall | Peak MB |
|---|---|---|---|---|---|---|---|
| tlx compiled (default tier) | 1 | pass | 3,085,868 | 337,715,383 | 59 | 138.8 s | 4,191 (flat from 30 s) |
| tlx `-interp` | 1 | stopped | 207,881 | 16,787,314 | – | 335 s | 1,078 |
| `tla-rs` | 1 | stopped | 110,133 | 8,166,439 | – | 325 s | 115 |
| `tla-rs`, no-op steps left out | 1 | **pass** | **3,085,868** | 15,662,382 | 59 | 457.5 s | 1,232 (260, 459, 638, 787, 966, 1,106, 1,213 by minute) |
| tlx compiled, `Buggy = TRUE`, 1 worker | 1 | `V!Spec` violated, trace 16 | 20,611 | 1,594,531 | 16 | 49.0 s | 3,675 |
| tlx compiled, `-fpmem 4096 -maxmem 8192` | 2 | killed at the 16 GB cap | 58,922 | 2,678,629 | – | 70.4 s | 16,029 |
| tlx compiled, `-maxmem 4096 -stats`, SIGTERM at 12 GB | 2 | stopped | 45,345 | 2,273,161 | – | 67.0 s | 12,004 |

tlx's `-stats` report of the last run: live allocated 5,513,876,568 bytes against a budget of 4,294,967,296 at
pressure stage 4; peak RSS 12,589,006,848 bytes; fingerprint table 1,072,719,488 bytes; 35,033 archived states;
one layout-miss restart.

tlx `-interp` against the compiled tier: about 140,000 distinct states after 223 s against 20 s; once running,
about 650 against 25,000 distinct states a second.

## The generated Synod priest

Generator and harness spikes against `tla-rs` `f1f6c66` and
`ultrastate_sweep` at `9e81ba2`, release builds, 8 threads unless stated,
under the memory watchdog. Model: N = 3, MaxBallot = 1, MaxDecree = 1.

| Run | Distinct | Steps + initial | Events | Depth | Oracle | Time | Peak |
|---|---|---|---|---|---|---|---|
| Exploration alone | 3,085,868 | 15,662,382 | 337,715,382 | 58 | none | 1.96 s | 289 MB |
| Step agreement | 3,085,868 | 15,662,382 | 337,715,382 | 59 | 86,256 pairs, 0 disagree | 11.8 s | 280 MB |
| Successor sets, by value | 3,085,868 | 15,662,382 | 337,715,382 | 59 | 3,085,868 states, edges 15,662,381 each side, 0 disagree | 306 s | 277 MB |
| Buggy priest, step agreement, 4 threads | 25,444,818 | 142,825,178 | 2,865,977,834 | 66 | disagreements, the bug's pairs | 230 s | 2.2 GB |
| Buggy priest, successor sets, first 20,000 states | 20,000 | – | – | – | 29 states disagree; edges spec 104,540, Rust 104,569 | 2.4 s | 25 MB |

The successor-set check first compared printed values and reported
3,078,217 disagreements with equal edge totals: `tla-rs` prints a
record's fields in symbol-interning order, so a record built by `Step`
and one built by α print differently. Compared by `Value::equals`, none
remained.

## Excluded tools, every parsed result

### tla-mc

Dropped after the measurements: it refused three temporal properties, counted fewer generated states than TLC on four models, and its `-codegen` writes a model checker for one spec, not an implementation of it. Its rows from the per-model tables:

| model | tool | w | outcome | distinct | generated | depth | trace | wall s | peak MB | note |
|---|---|---|---|---|---|---|---|---|---|---|
| MCPaxos | tla-mc | 1 | pass | 25 | 82 | 9 | – | 0.0 | 16.8 |  |
| MCPaxos | tla-mc | 8 | pass | 25 | 82 | 9 | – | 0.0 | 21.1 |  |
| MCVoting | tla-mc | 1 | pass | 77 | 280 | 11 | – | 0.0 | 15.1 | generated differs |
| MCVoting | tla-mc | 8 | pass | 77 | 280 | 11 | – | 0.0 | 25.0 | generated differs |
| MCPaxosTiny | tla-mc | 1 | pass | 3921 | 22995 | 17 | – | 0.48 | 20.1 | generated differs |
| MCPaxosTiny | tla-mc | 8 | pass | 3921 | 22995 | 17 | – | 0.09 | 37.7 | generated differs |
| PaxosCommit | tla-mc | 1 | pass | 1321761 | 15242979 | 28 | – | 38.54 | 281.6 | generated differs |
| PaxosCommit | tla-mc | 8 | pass | 1321761 | 15242979 | 28 | – | 6.15 | 468.9 | generated differs |
| PaxosCommit | tla-mc -compile warm | 1 | pass | 1321761 | 15242979 | 28 | – | 24.06 | 284.0 | generated differs |
| PaxosCommit | tla-mc -compile warm | 8 | pass | 1321761 | 15242979 | 28 | – | 3.38 | 444.1 | generated differs |
| PaxosCommit | tla-mc -compile cold | 8 | pass | 1321761 | 15242979 | 28 | – | 10.55 | 475.8 | generated differs |
| MultiPaxos_small | tla-mc | 1 | pass | 343796 | 735918 | 28 | – | 7.66 | 145.5 | generated differs |
| MultiPaxos_small | tla-mc | 8 | pass | 343796 | 735918 | 28 | – | 1.09 | 233.5 | generated differs |
| MultiPaxos_small | tla-mc -compile warm | 1 | pass | 343796 | 735918 | 28 | – | 6.22 | 152.5 | generated differs |
| MultiPaxos_small | tla-mc -compile warm | 8 | pass | 343796 | 735918 | 28 | – | 0.87 | 359.1 | generated differs |
| MultiPaxos_small | tla-mc -compile cold | 8 | pass | 343796 | 735918 | 28 | – | 9.49 | 344.8 | generated differs |
| DieHard | tla-mc | 1 | violation | 14 | 73 | 6 | 7 | 0.0 | 14.3 |  |
| DieHard | tla-mc | 8 | violation | 14 | 73 | 6 | 7 | 0.0 | 14.5 |  |
| TCommit | tla-mc | 1 | pass | 34 | 94 | 7 | – | 0.0 | 15.0 |  |
| TCommit | tla-mc | 8 | pass | 34 | 94 | 7 | – | 0.0 | 21.2 |  |
| TwoPhase | tla-mc | 1 | pass | 288 | 1146 | 11 | – | 0.0 | 15.2 |  |
| TwoPhase | tla-mc | 8 | pass | 288 | 1146 | 11 | – | 0.0 | 24.4 |  |
| EWD840 | tla-mc | 1 | error(2) | – | – | – | – | 0.0 | 3.5 |  |
| EWD840 | tla-mc | 8 | error(2) | – | – | – | – | 0.0 | 3.5 |  |
| SyncTermDet | tla-mc | 1 | error(2) | – | – | – | – | 0.0 | 3.3 |  |
| SyncTermDet | tla-mc | 8 | error(2) | – | – | – | – | 0.0 | 3.3 |  |
| DisruptorLive | tla-mc | 1 | pass | 14365 | 44581 | 61 | – | 0.45 | 25.3 |  |
| DisruptorLive | tla-mc | 8 | pass | 14365 | 44581 | 61 | – | 0.17 | 41.6 |  |
| ReadersWriters | tla-mc | 1 | pass | 21527 | 59674 | 13 | – | 0.32 | 30.6 |  |
| ReadersWriters | tla-mc | 8 | pass | 21527 | 59674 | 13 | – | 0.08 | 51.6 |  |
| MCLamportMutex | tla-mc | 1 | pass | 724274 | 2729079 | 61 | – | 6.0 | 66.8 |  |
| MCLamportMutex | tla-mc | 8 | pass | 724274 | 2729079 | 61 | – | 2.55 | 105.0 |  |
| MCLamportMutex | tla-mc -compile warm | 1 | pass | 724274 | 2729079 | 61 | – | 3.19 | 64.3 |  |
| MCLamportMutex | tla-mc -compile warm | 8 | pass | 724274 | 2729079 | 61 | – | 0.48 | 107.9 |  |
| MCLamportMutex | tla-mc -compile cold | 8 | pass | 724274 | 2729079 | 61 | – | 17.11 | 112.1 |  |
| RefinementBad | tla-mc | 1 | violation | 11 | 13 | 4 | 5 | 0.0 | 15.0 |  |
| RefinementBad | tla-mc | 8 | violation | 12 | 15 | 4 | 5 | 0.0 | 17.5 |  |
| RTHourClock | tla-mc | 1 | error(2) | – | – | – | – | 0.0 | 3.2 |  |
| RTHourClock | tla-mc | 8 | error(2) | – | – | – | – | 0.0 | 3.2 |  |

Speed and memory relative to TLC, computed as in the section above:

tla-mc w1: n=12 median speedup 34.8x (min 1.9, max 81.0); median mem ratio 13.9x; big3 speedups [2.2, 1.9, 3.2]
tla-mc w8: n=12 median speedup 40.3x (min 1.1, max 77.0); median mem ratio 9.6x; big3 speedups [3.0, 1.1, 2.8]
tla-mc -compile warm w1: n=3 median speedup 3.6x (min 2.7, max 5.2); median mem ratio 15.3x; big3 speedups [2.7, 3.6, 5.2]
tla-mc -compile warm w8: n=3 median speedup 5.1x (min 3.8, max 5.7); median mem ratio 8.1x; big3 speedups [3.8, 5.7, 5.1]
tla-mc -compile cold w8: n=3 median speedup 0.3x (min 0.2, max 1.6); median mem ratio 8.4x; big3 speedups [0.3, 0.2, 1.6]

### fabracht tla-rs and diodor

| Tool | Model | w | Status | Reason | Distinct | Wall s | Peak MB |
|---|---|---|---|---|---|---|---|
| diodor (excluded) | DieHard | 1 | 12 | exit | 14 | 0.0 | 7.2 |
| diodor (excluded) | DieHard | 8 | 12 | exit | 14 | 0.0 | 7.2 |
| fabracht tla-rs (excluded) | DieHard | 1 | 1 | exit | 12 | 0.0 | 3.5 |
| diodor (excluded) | DisruptorLive | 1 | 0 | exit | 14365 | 0.19 | 37.2 |
| diodor (excluded) | DisruptorLive | 8 | 0 | exit | 14365 | 0.09 | 106.0 |
| fabracht tla-rs (excluded) | DisruptorLive | 1 | -9 | memory | – | 2.7 | 17083.1 |
| diodor (excluded) | EWD840 | 1 | 3 | exit | – | 0.0 | 3.5 |
| diodor (excluded) | EWD840 | 8 | 3 | exit | – | 0.0 | 3.5 |
| fabracht tla-rs (excluded) | EWD840 | 1 | 1 | exit | – | 0.0 | 4.5 |
| diodor (excluded) | MCLamportMutex | 1 | 0 | exit | 724274 | 0.52 | 72.5 |
| diodor (excluded) | MCLamportMutex | 8 | 0 | exit | 724274 | 0.16 | 98.5 |
| fabracht tla-rs (excluded) | MCLamportMutex | 1 | -9 | exit | – | 100.26 | 725.0 |
| diodor (excluded) | MCPaxosTiny | 1 | 3 | exit | – | 0.0 | 3.6 |
| diodor (excluded) | MCPaxosTiny | 8 | 3 | exit | – | 0.0 | 3.6 |
| fabracht tla-rs (excluded) | MCPaxosTiny | 1 | 1 | exit | – | 0.0 | 3.3 |
| diodor (excluded) | MCPaxos | 1 | 3 | exit | – | 0.0 | 3.6 |
| diodor (excluded) | MCPaxos | 8 | 3 | exit | – | 0.0 | 3.6 |
| fabracht tla-rs (excluded) | MCPaxos | 1 | 1 | exit | – | 0.0 | 3.3 |
| diodor (excluded) | MCVoting | 1 | 3 | exit | – | 0.0 | 3.5 |
| diodor (excluded) | MCVoting | 8 | 3 | exit | – | 0.0 | 3.5 |
| fabracht tla-rs (excluded) | MCVoting | 1 | 1 | exit | – | 0.0 | 2.6 |
| diodor (excluded) | MultiPaxos_small | 1 | 3 | exit | – | 0.0 | 7.9 |
| diodor (excluded) | MultiPaxos_small | 8 | 3 | exit | – | 0.0 | 7.9 |
| fabracht tla-rs (excluded) | MultiPaxos_small | 1 | 1 | exit | – | 551.25 | 2866.8 |
| diodor (excluded) | PaxosCommit | 1 | 0 | exit | 1321761 | 16.32 | 544.3 |
| diodor (excluded) | PaxosCommit | 8 | 0 | exit | 1321761 | 6.33 | 819.3 |
| diodor (excluded) | ReadersWriters | 1 | 0 | exit | 21527 | 0.13 | 49.2 |
| diodor (excluded) | ReadersWriters | 8 | 0 | exit | 21527 | 0.11 | 88.9 |
| fabracht tla-rs (excluded) | ReadersWriters | 1 | 1 | exit | – | 0.0 | 4.0 |
| diodor (excluded) | RefinementBad | 1 | 13 | exit | 12 | 0.0 | 8.4 |
| diodor (excluded) | RefinementBad | 8 | 13 | exit | 12 | 0.0 | 8.4 |
| fabracht tla-rs (excluded) | RefinementBad | 1 | 1 | exit | – | 0.0 | 3.5 |
| diodor (excluded) | SyncTermDet | 1 | 0 | exit | 129 | 0.0 | 9.2 |
| diodor (excluded) | SyncTermDet | 8 | 0 | exit | 129 | 0.0 | 18.2 |
| fabracht tla-rs (excluded) | SyncTermDet | 1 | 0 | exit | 129 | 0.02 | 4.4 |
| diodor (excluded) | TCommit | 1 | 0 | exit | 34 | 0.0 | 7.7 |
| diodor (excluded) | TCommit | 8 | 0 | exit | 34 | 0.0 | 7.7 |
| fabracht tla-rs (excluded) | TCommit | 1 | 0 | exit | 34 | 0.0 | 3.7 |
| diodor (excluded) | TwoPhase | 1 | 0 | exit | 288 | 0.0 | 8.2 |
| diodor (excluded) | TwoPhase | 8 | 0 | exit | 288 | 0.0 | 19.1 |
| fabracht tla-rs (excluded) | TwoPhase | 1 | 0 | exit | 288 | 0.01 | 4.2 |

Their refusals, as printed:

- fabracht: MultiPaxos_small ran 551 s, then `SelectSeq test must be a LAMBDA expression`; MCPaxos, MCPaxosTiny: cfg substitution `Ballot <- [Module] ...` not supported; MCVoting: `ASSUME QuorumNonEmpty!:` parse error; EWD840, RefinementBad: `[A]_v reached eval`; ReadersWriters: `SelectSeq`; DieHard: violation found, exit 1; DisruptorLive: killed at 17,083 MB after 2.7 s; MCLamportMutex: stopped at 100 s when the tool was dropped.
- diodor: `unsupported module declaration at "BY"` (Voting.tla) and `at "OBVIOUS"` (TLAPS.tla), which rules out MCPaxos, MCVoting, MCPaxosTiny and EWD840; MultiPaxos: `startup definition MultiPaxos!InitPending: unsupported expression: deferred startup computation may change effect or token order`.
- tla-mc: EWD840 `PROPERTY TDSpec: unsupported temporal formula Temporal("WF", ...)`; SyncTermDet `PROPERTY Quiescence: unsupported shape under []` for `[](terminated => []terminated)`; RTHourClock `a temporal formula where a value is expected` for `[]((now # 4) => <>[](now # 4))`.

## Build log

```jsonl
{"cmd": "cargo build --release --locked --bin tla", "status": 0, "reason": "exit", "wall_s": 47.13, "peak_rss_mb": 2511.0}
{"cmd": "cargo build --release --locked -p tla-tools", "status": 0, "reason": "exit", "wall_s": 20.18, "peak_rss_mb": 2188.3}
{"cmd": "env RUSTUP_TOOLCHAIN=stable cargo build --release --locked -p diodor", "status": 0, "reason": "exit", "wall_s": 70.93, "peak_rss_mb": 1825.3}
{"cmd": "cargo build --release --locked", "status": 0, "reason": "exit", "wall_s": 15.9, "peak_rss_mb": 490.7}
{"cmd": "cargo build --release --locked", "status": 0, "reason": "exit", "wall_s": 145.67, "peak_rss_mb": 5461.3}
```

## Watchdog log: every attempt

318 records in run order, reruns and failed attempts included. `status` is the exit status, `reason` why the run ended (`exit`, `memory`, `timeout`), `wall_s` and `peak_rss_mb` the watchdog's own measurements. `$EVAL` is the scratch directory the evaluation ran in.

```jsonl
{"cmd": "$EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 1 -metadir $EVAL/meta/MCPaxos__tlc__w1 -config MCPaxos.cfg MCPaxos.tla", "status": 150, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 5.8}
{"cmd": "$EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 1 -metadir $EVAL/meta/MCVoting__tlc__w1 -config MCVoting.cfg MCVoting.tla", "status": 150, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 5.4}
{"cmd": "$EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 1 -metadir $EVAL/meta/MCPaxosTiny__tlc__w1 -config MCPaxosTiny.cfg MCPaxos.tla", "status": 150, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 5.5}
{"cmd": "$EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 1 -metadir $EVAL/meta/DieHard__tlc__w1 -config DieHard.cfg DieHard.tla", "status": 12, "reason": "exit", "wall_s": 0.67, "peak_rss_mb": 134.6}
{"cmd": "$EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 1 -metadir $EVAL/meta/TCommit__tlc__w1 -config TCommit.cfg TCommit.tla", "status": 0, "reason": "exit", "wall_s": 0.68, "peak_rss_mb": 133.2}
{"cmd": "$EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 1 -metadir $EVAL/meta/TwoPhase__tlc__w1 -config TwoPhase.cfg TwoPhase.tla", "status": 0, "reason": "exit", "wall_s": 0.68, "peak_rss_mb": 143.5}
{"cmd": "$EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 1 -metadir $EVAL/meta/SyncTermDet__tlc__w1 -config SyncTerminationDetection.cfg SyncTerminationDetection.tla", "status": 0, "reason": "exit", "wall_s": 0.92, "peak_rss_mb": 150.3}
{"cmd": "$EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 1 -metadir $EVAL/meta/DisruptorLive__tlc__w1 -config MCDisruptor_MPMC_liveliness.cfg MCDisruptor_MPMC.tla", "status": 0, "reason": "exit", "wall_s": 2.02, "peak_rss_mb": 768.7}
{"cmd": "$EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 1 -metadir $EVAL/meta/RefinementBad__tlc__w1 -config bad.cfg bad.tla", "status": 13, "reason": "exit", "wall_s": 0.68, "peak_rss_mb": 135.6}
{"cmd": "$EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 1 -metadir $EVAL/meta/ReadersWriters__tlc__w1 -config MC.cfg MC.tla", "status": 0, "reason": "exit", "wall_s": 2.24, "peak_rss_mb": 844.7}
{"cmd": "$EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 1 -metadir $EVAL/meta/MultiPaxos_small__tlc__w1 -config MultiPaxos_MC_small.cfg MultiPaxos_MC.tla", "status": 0, "reason": "exit", "wall_s": 17.42, "peak_rss_mb": 1476.0}
{"cmd": "$EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 1 -metadir $EVAL/meta/MCLamportMutex__tlc__w1 -config MCLamportMutex.cfg MCLamportMutex.tla", "status": 0, "reason": "exit", "wall_s": 11.67, "peak_rss_mb": 2563.8}
{"cmd": "$EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 1 -metadir $EVAL/meta/PaxosCommit__tlc__w1 -config PaxosCommit.cfg PaxosCommit.tla", "status": 0, "reason": "exit", "wall_s": 125.6, "peak_rss_mb": 1967.0}
{"cmd": "$EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 8 -metadir $EVAL/meta/MCPaxos__tlc__w8 -config MCPaxos.cfg MCPaxos.tla", "status": 150, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 5.4}
{"cmd": "$EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 8 -metadir $EVAL/meta/MCVoting__tlc__w8 -config MCVoting.cfg MCVoting.tla", "status": 150, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 5.7}
{"cmd": "$EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 8 -metadir $EVAL/meta/MCPaxosTiny__tlc__w8 -config MCPaxosTiny.cfg MCPaxos.tla", "status": 150, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 5.3}
{"cmd": "$EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 8 -metadir $EVAL/meta/DieHard__tlc__w8 -config DieHard.cfg DieHard.tla", "status": 12, "reason": "exit", "wall_s": 0.68, "peak_rss_mb": 136.5}
{"cmd": "$EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 8 -metadir $EVAL/meta/TCommit__tlc__w8 -config TCommit.cfg TCommit.tla", "status": 0, "reason": "exit", "wall_s": 0.68, "peak_rss_mb": 131.5}
{"cmd": "$EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 8 -metadir $EVAL/meta/TwoPhase__tlc__w8 -config TwoPhase.cfg TwoPhase.tla", "status": 0, "reason": "exit", "wall_s": 0.68, "peak_rss_mb": 141.3}
{"cmd": "$EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 8 -metadir $EVAL/meta/SyncTermDet__tlc__w8 -config SyncTerminationDetection.cfg SyncTerminationDetection.tla", "status": 0, "reason": "exit", "wall_s": 0.68, "peak_rss_mb": 154.8}
{"cmd": "$EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 8 -metadir $EVAL/meta/DisruptorLive__tlc__w8 -config MCDisruptor_MPMC_liveliness.cfg MCDisruptor_MPMC.tla", "status": 0, "reason": "exit", "wall_s": 1.13, "peak_rss_mb": 873.5}
{"cmd": "$EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 8 -metadir $EVAL/meta/RefinementBad__tlc__w8 -config bad.cfg bad.tla", "status": 13, "reason": "exit", "wall_s": 0.68, "peak_rss_mb": 137.6}
{"cmd": "$EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 8 -metadir $EVAL/meta/ReadersWriters__tlc__w8 -config MC.cfg MC.tla", "status": 0, "reason": "exit", "wall_s": 1.57, "peak_rss_mb": 869.5}
{"cmd": "$EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 8 -metadir $EVAL/meta/MultiPaxos_small__tlc__w8 -config MultiPaxos_MC_small.cfg MultiPaxos_MC.tla", "status": 0, "reason": "exit", "wall_s": 3.58, "peak_rss_mb": 2822.1}
{"cmd": "$EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 8 -metadir $EVAL/meta/MCLamportMutex__tlc__w8 -config MCLamportMutex.cfg MCLamportMutex.tla", "status": 0, "reason": "exit", "wall_s": 2.9, "peak_rss_mb": 2841.5}
{"cmd": "$EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 8 -metadir $EVAL/meta/PaxosCommit__tlc__w8 -config PaxosCommit.cfg PaxosCommit.tla", "status": 0, "reason": "exit", "wall_s": 17.45, "peak_rss_mb": 2992.9}
{"cmd": "$EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 1 -metadir $EVAL/meta/MCPaxos__tlc__w1 -config MCPaxos.cfg MCPaxos.tla", "status": 150, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 5.8}
{"cmd": "$EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 1 -metadir $EVAL/meta/MCVoting__tlc__w1 -config MCVoting.cfg MCVoting.tla", "status": 150, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 5.5}
{"cmd": "$EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 1 -metadir $EVAL/meta/MCPaxosTiny__tlc__w1 -config MCPaxosTiny.cfg MCPaxos.tla", "status": 150, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 5.8}
{"cmd": "$EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 1 -metadir $EVAL/meta/EWD840__tlc__w1 -config EWD840.cfg EWD840.tla", "status": 0, "reason": "exit", "wall_s": 0.9, "peak_rss_mb": 182.8}
{"cmd": "$EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 8 -metadir $EVAL/meta/MCPaxos__tlc__w8 -config MCPaxos.cfg MCPaxos.tla", "status": 150, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 5.7}
{"cmd": "$EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 8 -metadir $EVAL/meta/MCVoting__tlc__w8 -config MCVoting.cfg MCVoting.tla", "status": 150, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 5.4}
{"cmd": "$EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 8 -metadir $EVAL/meta/MCPaxosTiny__tlc__w8 -config MCPaxosTiny.cfg MCPaxos.tla", "status": 150, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 5.8}
{"cmd": "$EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 8 -metadir $EVAL/meta/EWD840__tlc__w8 -config EWD840.cfg EWD840.tla", "status": 0, "reason": "exit", "wall_s": 0.9, "peak_rss_mb": 174.3}
{"cmd": "$EVAL/src/bbcvc_tla-rs/target/release/tla-rs MCPaxos.tla -config MCPaxos.cfg -workers 1", "status": 150, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 5.1}
{"cmd": "$EVAL/src/bbcvc_tla-rs/target/release/tla-rs MCVoting.tla -config MCVoting.cfg -workers 1", "status": 150, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 5.1}
{"cmd": "$EVAL/src/bbcvc_tla-rs/target/release/tla-rs MCPaxos.tla -config MCPaxosTiny.cfg -workers 1", "status": 150, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 5.1}
{"cmd": "$EVAL/src/bbcvc_tla-rs/target/release/tla-rs DieHard.tla -config DieHard.cfg -workers 1", "status": 12, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 5.1}
{"cmd": "$EVAL/src/bbcvc_tla-rs/target/release/tla-rs TCommit.tla -config TCommit.cfg -workers 1", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 5.1}
{"cmd": "$EVAL/src/bbcvc_tla-rs/target/release/tla-rs TwoPhase.tla -config TwoPhase.cfg -workers 1", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 5.1}
{"cmd": "$EVAL/src/bbcvc_tla-rs/target/release/tla-rs EWD840.tla -config EWD840.cfg -workers 1", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 5.1}
{"cmd": "$EVAL/src/bbcvc_tla-rs/target/release/tla-rs SyncTerminationDetection.tla -config SyncTerminationDetection.cfg -workers 1", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 5.1}
{"cmd": "$EVAL/src/bbcvc_tla-rs/target/release/tla-rs MCDisruptor_MPMC.tla -config MCDisruptor_MPMC_liveliness.cfg -workers 1", "status": 0, "reason": "exit", "wall_s": 0.88, "peak_rss_mb": 18.6}
{"cmd": "$EVAL/src/bbcvc_tla-rs/target/release/tla-rs bad.tla -config bad.cfg -workers 1", "status": 13, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 5.1}
{"cmd": "$EVAL/src/bbcvc_tla-rs/target/release/tla-rs MC.tla -config MC.cfg -workers 1", "status": 0, "reason": "exit", "wall_s": 1.1, "peak_rss_mb": 22.2}
{"cmd": "$EVAL/src/bbcvc_tla-rs/target/release/tla-rs MultiPaxos_MC.tla -config MultiPaxos_MC_small.cfg -workers 1", "status": 0, "reason": "exit", "wall_s": 15.18, "peak_rss_mb": 120.8}
{"cmd": "$EVAL/src/bbcvc_tla-rs/target/release/tla-rs MCLamportMutex.tla -config MCLamportMutex.cfg -workers 1", "status": 0, "reason": "exit", "wall_s": 14.12, "peak_rss_mb": 90.7}
{"cmd": "$EVAL/src/bbcvc_tla-rs/target/release/tla-rs PaxosCommit.tla -config PaxosCommit.cfg -workers 1", "status": 0, "reason": "exit", "wall_s": 92.54, "peak_rss_mb": 483.1}
{"cmd": "$EVAL/src/bbcvc_tla-rs/target/release/tla-rs MCPaxos.tla -config MCPaxos.cfg -workers 8", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 5.0}
{"cmd": "$EVAL/src/bbcvc_tla-rs/target/release/tla-rs MCVoting.tla -config MCVoting.cfg -workers 8", "status": 0, "reason": "exit", "wall_s": 0.23, "peak_rss_mb": 5.1}
{"cmd": "$EVAL/src/bbcvc_tla-rs/target/release/tla-rs MCPaxos.tla -config MCPaxosTiny.cfg -workers 8", "status": 0, "reason": "exit", "wall_s": 0.67, "peak_rss_mb": 23.0}
{"cmd": "$EVAL/src/bbcvc_tla-rs/target/release/tla-rs DieHard.tla -config DieHard.cfg -workers 8", "status": 12, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 5.1}
{"cmd": "$EVAL/src/bbcvc_tla-rs/target/release/tla-rs TCommit.tla -config TCommit.cfg -workers 8", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 5.1}
{"cmd": "$EVAL/src/bbcvc_tla-rs/target/release/tla-rs TwoPhase.tla -config TwoPhase.cfg -workers 8", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 5.1}
{"cmd": "$EVAL/src/bbcvc_tla-rs/target/release/tla-rs EWD840.tla -config EWD840.cfg -workers 8", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 5.0}
{"cmd": "$EVAL/src/bbcvc_tla-rs/target/release/tla-rs SyncTerminationDetection.tla -config SyncTerminationDetection.cfg -workers 8", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 5.0}
{"cmd": "$EVAL/src/bbcvc_tla-rs/target/release/tla-rs MCDisruptor_MPMC.tla -config MCDisruptor_MPMC_liveliness.cfg -workers 8", "status": 0, "reason": "exit", "wall_s": 0.88, "peak_rss_mb": 18.6}
{"cmd": "$EVAL/src/bbcvc_tla-rs/target/release/tla-rs bad.tla -config bad.cfg -workers 8", "status": 13, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 5.1}
{"cmd": "$EVAL/src/bbcvc_tla-rs/target/release/tla-rs MC.tla -config MC.cfg -workers 8", "status": 0, "reason": "exit", "wall_s": 1.1, "peak_rss_mb": 22.4}
{"cmd": "$EVAL/src/bbcvc_tla-rs/target/release/tla-rs MultiPaxos_MC.tla -config MultiPaxos_MC_small.cfg -workers 8", "status": 0, "reason": "exit", "wall_s": 4.86, "peak_rss_mb": 186.7}
{"cmd": "$EVAL/src/bbcvc_tla-rs/target/release/tla-rs MCLamportMutex.tla -config MCLamportMutex.cfg -workers 8", "status": 0, "reason": "exit", "wall_s": 3.09, "peak_rss_mb": 157.7}
{"cmd": "$EVAL/src/bbcvc_tla-rs/target/release/tla-rs PaxosCommit.tla -config PaxosCommit.cfg -workers 8", "status": 0, "reason": "exit", "wall_s": 26.23, "peak_rss_mb": 814.9}
{"cmd": "$EVAL/src/enode_diodor/target/release/diodor check -workers 1 -config MCPaxos.cfg MCPaxos.tla", "status": 3, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 3.5}
{"cmd": "$EVAL/src/enode_diodor/target/release/diodor check -workers 1 -config MCVoting.cfg MCVoting.tla", "status": 3, "reason": "exit", "wall_s": 0.23, "peak_rss_mb": 0.0}
{"cmd": "$EVAL/src/enode_diodor/target/release/diodor check -workers 1 -config MCPaxosTiny.cfg MCPaxos.tla", "status": 3, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 0.0}
{"cmd": "$EVAL/src/enode_diodor/target/release/diodor check -workers 1 -config DieHard.cfg DieHard.tla", "status": 12, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 7.0}
{"cmd": "$EVAL/src/enode_diodor/target/release/diodor check -workers 1 -config TCommit.cfg TCommit.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 5.3}
{"cmd": "$EVAL/src/enode_diodor/target/release/diodor check -workers 1 -config TwoPhase.cfg TwoPhase.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 5.1}
{"cmd": "$EVAL/src/enode_diodor/target/release/diodor check -workers 1 -config EWD840.cfg EWD840.tla", "status": 3, "reason": "exit", "wall_s": 0.23, "peak_rss_mb": 0.0}
{"cmd": "$EVAL/src/enode_diodor/target/release/diodor check -workers 1 -config SyncTerminationDetection.cfg SyncTerminationDetection.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 6.0}
{"cmd": "$EVAL/src/enode_diodor/target/release/diodor check -workers 1 -config MCDisruptor_MPMC_liveliness.cfg MCDisruptor_MPMC.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 3.7}
{"cmd": "$EVAL/src/enode_diodor/target/release/diodor check -workers 1 -config bad.cfg bad.tla", "status": 13, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 6.0}
{"cmd": "$EVAL/src/enode_diodor/target/release/diodor check -workers 1 -config MC.cfg MC.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 5.3}
{"cmd": "$EVAL/src/enode_diodor/target/release/diodor check -workers 1 -config MultiPaxos_MC_small.cfg MultiPaxos_MC.tla", "status": 3, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 3.9}
{"cmd": "$EVAL/src/enode_diodor/target/release/diodor check -workers 1 -config MCLamportMutex.cfg MCLamportMutex.tla", "status": 0, "reason": "exit", "wall_s": 0.67, "peak_rss_mb": 71.4}
{"cmd": "$EVAL/src/enode_diodor/target/release/diodor check -workers 1 -config PaxosCommit.cfg PaxosCommit.tla", "status": 0, "reason": "exit", "wall_s": 16.96, "peak_rss_mb": 541.1}
{"cmd": "$EVAL/src/enode_diodor/target/release/diodor check -workers 8 -config MCPaxos.cfg MCPaxos.tla", "status": 3, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 0.0}
{"cmd": "$EVAL/src/enode_diodor/target/release/diodor check -workers 8 -config MCVoting.cfg MCVoting.tla", "status": 3, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 0.0}
{"cmd": "$EVAL/src/enode_diodor/target/release/diodor check -workers 8 -config MCPaxosTiny.cfg MCPaxos.tla", "status": 3, "reason": "exit", "wall_s": 0.23, "peak_rss_mb": 0.0}
{"cmd": "$EVAL/src/enode_diodor/target/release/diodor check -workers 8 -config DieHard.cfg DieHard.tla", "status": 12, "reason": "exit", "wall_s": 0.23, "peak_rss_mb": 7.1}
{"cmd": "$EVAL/src/enode_diodor/target/release/diodor check -workers 8 -config TCommit.cfg TCommit.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 7.3}
{"cmd": "$EVAL/src/enode_diodor/target/release/diodor check -workers 8 -config TwoPhase.cfg TwoPhase.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 5.1}
{"cmd": "$EVAL/src/enode_diodor/target/release/diodor check -workers 8 -config EWD840.cfg EWD840.tla", "status": 3, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 0.0}
{"cmd": "$EVAL/src/enode_diodor/target/release/diodor check -workers 8 -config SyncTerminationDetection.cfg SyncTerminationDetection.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 6.3}
{"cmd": "$EVAL/src/enode_diodor/target/release/diodor check -workers 8 -config MCDisruptor_MPMC_liveliness.cfg MCDisruptor_MPMC.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 4.4}
{"cmd": "$EVAL/src/enode_diodor/target/release/diodor check -workers 8 -config bad.cfg bad.tla", "status": 13, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 6.2}
{"cmd": "$EVAL/src/enode_diodor/target/release/diodor check -workers 8 -config MC.cfg MC.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 5.3}
{"cmd": "$EVAL/src/enode_diodor/target/release/diodor check -workers 8 -config MultiPaxos_MC_small.cfg MultiPaxos_MC.tla", "status": 3, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 3.9}
{"cmd": "$EVAL/src/enode_diodor/target/release/diodor check -workers 8 -config MCLamportMutex.cfg MCLamportMutex.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 5.0}
{"cmd": "$EVAL/src/enode_diodor/target/release/diodor check -workers 8 -config PaxosCommit.cfg PaxosCommit.tla", "status": 0, "reason": "exit", "wall_s": 6.19, "peak_rss_mb": 827.2}
{"cmd": "$EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 1 -metadir $EVAL/meta/MCPaxos__tlamc__w1 -config MCPaxos.cfg MCPaxos.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 3.8}
{"cmd": "$EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 1 -metadir $EVAL/meta/MCVoting__tlamc__w1 -config MCVoting.cfg MCVoting.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 3.7}
{"cmd": "$EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 1 -metadir $EVAL/meta/MCPaxosTiny__tlamc__w1 -config MCPaxosTiny.cfg MCPaxos.tla", "status": 0, "reason": "exit", "wall_s": 0.66, "peak_rss_mb": 18.8}
{"cmd": "$EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 1 -metadir $EVAL/meta/DieHard__tlamc__w1 -config DieHard.cfg DieHard.tla", "status": 12, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 12.4}
{"cmd": "$EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 1 -metadir $EVAL/meta/TCommit__tlamc__w1 -config TCommit.cfg TCommit.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 14.5}
{"cmd": "$EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 1 -metadir $EVAL/meta/TwoPhase__tlamc__w1 -config TwoPhase.cfg TwoPhase.tla", "status": 0, "reason": "exit", "wall_s": 0.23, "peak_rss_mb": 14.3}
{"cmd": "$EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 1 -metadir $EVAL/meta/EWD840__tlamc__w1 -config EWD840.cfg EWD840.tla", "status": 2, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 0.0}
{"cmd": "$EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 1 -metadir $EVAL/meta/SyncTermDet__tlamc__w1 -config SyncTerminationDetection.cfg SyncTerminationDetection.tla", "status": 2, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 0.0}
{"cmd": "$EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 1 -metadir $EVAL/meta/DisruptorLive__tlamc__w1 -config MCDisruptor_MPMC_liveliness.cfg MCDisruptor_MPMC.tla", "status": 0, "reason": "exit", "wall_s": 0.66, "peak_rss_mb": 22.9}
{"cmd": "$EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 1 -metadir $EVAL/meta/RefinementBad__tlamc__w1 -config bad.cfg bad.tla", "status": 12, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 11.1}
{"cmd": "$EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 1 -metadir $EVAL/meta/ReadersWriters__tlamc__w1 -config MC.cfg MC.tla", "status": 0, "reason": "exit", "wall_s": 0.44, "peak_rss_mb": 25.3}
{"cmd": "$EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 1 -metadir $EVAL/meta/MultiPaxos_small__tlamc__w1 -config MultiPaxos_MC_small.cfg MultiPaxos_MC.tla", "status": 0, "reason": "exit", "wall_s": 7.91, "peak_rss_mb": 141.7}
{"cmd": "$EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 1 -metadir $EVAL/meta/MCLamportMutex__tlamc__w1 -config MCLamportMutex.cfg MCLamportMutex.tla", "status": 0, "reason": "exit", "wall_s": 6.16, "peak_rss_mb": 63.5}
{"cmd": "$EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 1 -metadir $EVAL/meta/PaxosCommit__tlamc__w1 -config PaxosCommit.cfg PaxosCommit.tla", "status": 0, "reason": "exit", "wall_s": 37.85, "peak_rss_mb": 296.2}
{"cmd": "$EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 8 -metadir $EVAL/meta/MCPaxos__tlamc__w8 -config MCPaxos.cfg MCPaxos.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 3.7}
{"cmd": "$EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 8 -metadir $EVAL/meta/MCVoting__tlamc__w8 -config MCVoting.cfg MCVoting.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 3.7}
{"cmd": "$EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 8 -metadir $EVAL/meta/MCPaxosTiny__tlamc__w8 -config MCPaxosTiny.cfg MCPaxos.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 3.7}
{"cmd": "$EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 8 -metadir $EVAL/meta/DieHard__tlamc__w8 -config DieHard.cfg DieHard.tla", "status": 12, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 14.1}
{"cmd": "$EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 8 -metadir $EVAL/meta/TCommit__tlamc__w8 -config TCommit.cfg TCommit.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 12.4}
{"cmd": "$EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 8 -metadir $EVAL/meta/TwoPhase__tlamc__w8 -config TwoPhase.cfg TwoPhase.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 11.2}
{"cmd": "$EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 8 -metadir $EVAL/meta/EWD840__tlamc__w8 -config EWD840.cfg EWD840.tla", "status": 2, "reason": "exit", "wall_s": 0.23, "peak_rss_mb": 0.0}
{"cmd": "$EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 8 -metadir $EVAL/meta/SyncTermDet__tlamc__w8 -config SyncTerminationDetection.cfg SyncTerminationDetection.tla", "status": 2, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 0.0}
{"cmd": "$EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 8 -metadir $EVAL/meta/DisruptorLive__tlamc__w8 -config MCDisruptor_MPMC_liveliness.cfg MCDisruptor_MPMC.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 7.1}
{"cmd": "$EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 8 -metadir $EVAL/meta/RefinementBad__tlamc__w8 -config bad.cfg bad.tla", "status": 12, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 14.8}
{"cmd": "$EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 8 -metadir $EVAL/meta/ReadersWriters__tlamc__w8 -config MC.cfg MC.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 9.3}
{"cmd": "$EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 8 -metadir $EVAL/meta/MultiPaxos_small__tlamc__w8 -config MultiPaxos_MC_small.cfg MultiPaxos_MC.tla", "status": 0, "reason": "exit", "wall_s": 1.1, "peak_rss_mb": 224.6}
{"cmd": "$EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 8 -metadir $EVAL/meta/MCLamportMutex__tlamc__w8 -config MCLamportMutex.cfg MCLamportMutex.tla", "status": 0, "reason": "exit", "wall_s": 2.64, "peak_rss_mb": 97.1}
{"cmd": "$EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 8 -metadir $EVAL/meta/PaxosCommit__tlamc__w8 -config PaxosCommit.cfg PaxosCommit.tla", "status": 0, "reason": "exit", "wall_s": 6.17, "peak_rss_mb": 471.7}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -workers 1 -config MCPaxos.cfg MCPaxos.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -workers 1 -config MCVoting.cfg MCVoting.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -workers 1 -config MCPaxosTiny.cfg MCPaxos.tla", "status": 0, "reason": "exit", "wall_s": 0.44, "peak_rss_mb": 67.0}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -workers 1 -config DieHard.cfg DieHard.tla", "status": 12, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -workers 1 -config TCommit.cfg TCommit.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -workers 1 -config TwoPhase.cfg TwoPhase.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -workers 1 -config EWD840.cfg EWD840.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -workers 1 -config SyncTerminationDetection.cfg SyncTerminationDetection.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -workers 1 -config MCDisruptor_MPMC_liveliness.cfg MCDisruptor_MPMC.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -workers 1 -config bad.cfg bad.tla", "status": 13, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -workers 1 -config MC.cfg MC.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -workers 1 -config MultiPaxos_MC_small.cfg MultiPaxos_MC.tla", "status": 0, "reason": "exit", "wall_s": 2.64, "peak_rss_mb": 148.5}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -workers 1 -config MCLamportMutex.cfg MCLamportMutex.tla", "status": 0, "reason": "exit", "wall_s": 0.65, "peak_rss_mb": 88.6}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -workers 1 -config PaxosCommit.cfg PaxosCommit.tla", "status": 0, "reason": "exit", "wall_s": 0.66, "peak_rss_mb": 71.3}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -workers 8 -config MCPaxos.cfg MCPaxos.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -workers 8 -config MCVoting.cfg MCVoting.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -workers 8 -config MCPaxosTiny.cfg MCPaxos.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -workers 8 -config DieHard.cfg DieHard.tla", "status": 12, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -workers 8 -config TCommit.cfg TCommit.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -workers 8 -config TwoPhase.cfg TwoPhase.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -workers 8 -config EWD840.cfg EWD840.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -workers 8 -config SyncTerminationDetection.cfg SyncTerminationDetection.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -workers 8 -config MCDisruptor_MPMC_liveliness.cfg MCDisruptor_MPMC.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -workers 8 -config bad.cfg bad.tla", "status": 13, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -workers 8 -config MC.cfg MC.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -workers 8 -config MultiPaxos_MC_small.cfg MultiPaxos_MC.tla", "status": 0, "reason": "exit", "wall_s": 0.89, "peak_rss_mb": 182.7}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -workers 8 -config MCLamportMutex.cfg MCLamportMutex.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -workers 8 -config PaxosCommit.cfg PaxosCommit.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -tlc -workers 1 -config MCPaxos.cfg MCPaxos.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -tlc -workers 1 -config MCVoting.cfg MCVoting.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -tlc -workers 1 -config MCPaxosTiny.cfg MCPaxos.tla", "status": 0, "reason": "exit", "wall_s": 0.44, "peak_rss_mb": 70.1}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -tlc -workers 1 -config DieHard.cfg DieHard.tla", "status": 12, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -tlc -workers 1 -config TCommit.cfg TCommit.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -tlc -workers 1 -config TwoPhase.cfg TwoPhase.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -tlc -workers 1 -config EWD840.cfg EWD840.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -tlc -workers 1 -config SyncTerminationDetection.cfg SyncTerminationDetection.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -tlc -workers 1 -config MCDisruptor_MPMC_liveliness.cfg MCDisruptor_MPMC.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -tlc -workers 1 -config bad.cfg bad.tla", "status": 13, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -tlc -workers 1 -config MC.cfg MC.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -tlc -workers 1 -config MultiPaxos_MC_small.cfg MultiPaxos_MC.tla", "status": 0, "reason": "exit", "wall_s": 2.64, "peak_rss_mb": 150.4}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -tlc -workers 1 -config MCLamportMutex.cfg MCLamportMutex.tla", "status": 0, "reason": "exit", "wall_s": 0.66, "peak_rss_mb": 86.4}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -tlc -workers 1 -config PaxosCommit.cfg PaxosCommit.tla", "status": 0, "reason": "exit", "wall_s": 2.2, "peak_rss_mb": 141.6}
{"cmd": "/usr/bin/time -l $EVAL/src/fabracht_tla-rs/target/release/tla MCPaxos.tla --config MCPaxos.cfg --max-states 1000000000 --max-depth 1000000 --check-liveness", "status": 1, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/fabracht_tla-rs/target/release/tla MCVoting.tla --config MCVoting.cfg --max-states 1000000000 --max-depth 1000000 --check-liveness", "status": 1, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/fabracht_tla-rs/target/release/tla MCPaxos.tla --config MCPaxosTiny.cfg --max-states 1000000000 --max-depth 1000000 --check-liveness", "status": 1, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/fabracht_tla-rs/target/release/tla DieHard.tla --config DieHard.cfg --max-states 1000000000 --max-depth 1000000 --check-liveness", "status": 1, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/fabracht_tla-rs/target/release/tla TCommit.tla --config TCommit.cfg --max-states 1000000000 --max-depth 1000000 --check-liveness", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/fabracht_tla-rs/target/release/tla TwoPhase.tla --config TwoPhase.cfg --max-states 1000000000 --max-depth 1000000 --check-liveness", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/fabracht_tla-rs/target/release/tla EWD840.tla --config EWD840.cfg --max-states 1000000000 --max-depth 1000000 --check-liveness", "status": 1, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/fabracht_tla-rs/target/release/tla SyncTerminationDetection.tla --config SyncTerminationDetection.cfg --max-states 1000000000 --max-depth 1000000 --check-liveness", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/fabracht_tla-rs/target/release/tla MCDisruptor_MPMC.tla --config MCDisruptor_MPMC_liveliness.cfg --max-states 1000000000 --max-depth 1000000 --check-liveness", "status": -9, "reason": "memory", "wall_s": 2.7, "peak_rss_mb": 17083.1}
{"cmd": "/usr/bin/time -l $EVAL/src/fabracht_tla-rs/target/release/tla bad.tla --config bad.cfg --max-states 1000000000 --max-depth 1000000 --check-liveness", "status": 1, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.8}
{"cmd": "/usr/bin/time -l $EVAL/src/fabracht_tla-rs/target/release/tla MC.tla --config MC.cfg --max-states 1000000000 --max-depth 1000000 --check-liveness", "status": 1, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/fabracht_tla-rs/target/release/tla MultiPaxos_MC.tla --config MultiPaxos_MC_small.cfg --max-states 1000000000 --max-depth 1000000 --check-liveness", "status": 1, "reason": "exit", "wall_s": 551.47, "peak_rss_mb": 2865.5}
{"cmd": "/usr/bin/time -l $EVAL/src/fabracht_tla-rs/target/release/tla MCLamportMutex.tla --config MCLamportMutex.cfg --max-states 1000000000 --max-depth 1000000 --check-liveness", "status": -9, "reason": "exit", "wall_s": 100.26, "peak_rss_mb": 725.0}
{"cmd": "/usr/bin/time -l $EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 1 -metadir $EVAL/meta/MCPaxos__tlc__w1 -config MCPaxos.cfg MCPaxos.tla", "status": 0, "reason": "exit", "wall_s": 0.89, "peak_rss_mb": 199.1}
{"cmd": "/usr/bin/time -l $EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 1 -metadir $EVAL/meta/MCVoting__tlc__w1 -config MCVoting.cfg MCVoting.tla", "status": 0, "reason": "exit", "wall_s": 0.88, "peak_rss_mb": 250.9}
{"cmd": "/usr/bin/time -l $EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 1 -metadir $EVAL/meta/MCPaxosTiny__tlc__w1 -config MCPaxosTiny.cfg MCPaxos.tla", "status": 0, "reason": "exit", "wall_s": 1.99, "peak_rss_mb": 783.9}
{"cmd": "/usr/bin/time -l $EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 1 -metadir $EVAL/meta/DieHard__tlc__w1 -config DieHard.cfg DieHard.tla", "status": 12, "reason": "exit", "wall_s": 0.68, "peak_rss_mb": 135.8}
{"cmd": "/usr/bin/time -l $EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 1 -metadir $EVAL/meta/TCommit__tlc__w1 -config TCommit.cfg TCommit.tla", "status": 0, "reason": "exit", "wall_s": 0.67, "peak_rss_mb": 133.5}
{"cmd": "/usr/bin/time -l $EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 1 -metadir $EVAL/meta/TwoPhase__tlc__w1 -config TwoPhase.cfg TwoPhase.tla", "status": 0, "reason": "exit", "wall_s": 0.68, "peak_rss_mb": 145.5}
{"cmd": "/usr/bin/time -l $EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 1 -metadir $EVAL/meta/EWD840__tlc__w1 -config EWD840.cfg EWD840.tla", "status": 0, "reason": "exit", "wall_s": 0.9, "peak_rss_mb": 181.8}
{"cmd": "/usr/bin/time -l $EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 1 -metadir $EVAL/meta/SyncTermDet__tlc__w1 -config SyncTerminationDetection.cfg SyncTerminationDetection.tla", "status": 0, "reason": "exit", "wall_s": 0.92, "peak_rss_mb": 153.1}
{"cmd": "/usr/bin/time -l $EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 1 -metadir $EVAL/meta/DisruptorLive__tlc__w1 -config MCDisruptor_MPMC_liveliness.cfg MCDisruptor_MPMC.tla", "status": 0, "reason": "exit", "wall_s": 2.02, "peak_rss_mb": 774.8}
{"cmd": "/usr/bin/time -l $EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 1 -metadir $EVAL/meta/RefinementBad__tlc__w1 -config bad.cfg bad.tla", "status": 13, "reason": "exit", "wall_s": 0.68, "peak_rss_mb": 137.1}
{"cmd": "/usr/bin/time -l $EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 1 -metadir $EVAL/meta/ReadersWriters__tlc__w1 -config MC.cfg MC.tla", "status": 0, "reason": "exit", "wall_s": 2.22, "peak_rss_mb": 819.4}
{"cmd": "/usr/bin/time -l $EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 1 -metadir $EVAL/meta/MultiPaxos_small__tlc__w1 -config MultiPaxos_MC_small.cfg MultiPaxos_MC.tla", "status": 0, "reason": "exit", "wall_s": 17.2, "peak_rss_mb": 2310.8}
{"cmd": "/usr/bin/time -l $EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 1 -metadir $EVAL/meta/MCLamportMutex__tlc__w1 -config MCLamportMutex.cfg MCLamportMutex.tla", "status": 0, "reason": "exit", "wall_s": 11.72, "peak_rss_mb": 2545.8}
{"cmd": "/usr/bin/time -l $EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 1 -metadir $EVAL/meta/PaxosCommit__tlc__w1 -config PaxosCommit.cfg PaxosCommit.tla", "status": 0, "reason": "exit", "wall_s": 125.0, "peak_rss_mb": 2002.5}
{"cmd": "/usr/bin/time -l $EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 8 -metadir $EVAL/meta/MCPaxos__tlc__w8 -config MCPaxos.cfg MCPaxos.tla", "status": 0, "reason": "exit", "wall_s": 0.91, "peak_rss_mb": 194.5}
{"cmd": "/usr/bin/time -l $EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 8 -metadir $EVAL/meta/MCVoting__tlc__w8 -config MCVoting.cfg MCVoting.tla", "status": 0, "reason": "exit", "wall_s": 0.91, "peak_rss_mb": 248.7}
{"cmd": "/usr/bin/time -l $EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 8 -metadir $EVAL/meta/MCPaxosTiny__tlc__w8 -config MCPaxosTiny.cfg MCPaxos.tla", "status": 0, "reason": "exit", "wall_s": 1.13, "peak_rss_mb": 769.8}
{"cmd": "/usr/bin/time -l $EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 8 -metadir $EVAL/meta/DieHard__tlc__w8 -config DieHard.cfg DieHard.tla", "status": 12, "reason": "exit", "wall_s": 0.68, "peak_rss_mb": 137.0}
{"cmd": "/usr/bin/time -l $EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 8 -metadir $EVAL/meta/TCommit__tlc__w8 -config TCommit.cfg TCommit.tla", "status": 0, "reason": "exit", "wall_s": 0.68, "peak_rss_mb": 132.4}
{"cmd": "/usr/bin/time -l $EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 8 -metadir $EVAL/meta/TwoPhase__tlc__w8 -config TwoPhase.cfg TwoPhase.tla", "status": 0, "reason": "exit", "wall_s": 0.68, "peak_rss_mb": 142.8}
{"cmd": "/usr/bin/time -l $EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 8 -metadir $EVAL/meta/EWD840__tlc__w8 -config EWD840.cfg EWD840.tla", "status": 0, "reason": "exit", "wall_s": 0.92, "peak_rss_mb": 177.0}
{"cmd": "/usr/bin/time -l $EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 8 -metadir $EVAL/meta/SyncTermDet__tlc__w8 -config SyncTerminationDetection.cfg SyncTerminationDetection.tla", "status": 0, "reason": "exit", "wall_s": 0.92, "peak_rss_mb": 157.1}
{"cmd": "/usr/bin/time -l $EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 8 -metadir $EVAL/meta/DisruptorLive__tlc__w8 -config MCDisruptor_MPMC_liveliness.cfg MCDisruptor_MPMC.tla", "status": 0, "reason": "exit", "wall_s": 1.13, "peak_rss_mb": 867.9}
{"cmd": "/usr/bin/time -l $EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 8 -metadir $EVAL/meta/RefinementBad__tlc__w8 -config bad.cfg bad.tla", "status": 13, "reason": "exit", "wall_s": 0.68, "peak_rss_mb": 139.6}
{"cmd": "/usr/bin/time -l $EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 8 -metadir $EVAL/meta/ReadersWriters__tlc__w8 -config MC.cfg MC.tla", "status": 0, "reason": "exit", "wall_s": 1.34, "peak_rss_mb": 869.2}
{"cmd": "/usr/bin/time -l $EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 8 -metadir $EVAL/meta/MultiPaxos_small__tlc__w8 -config MultiPaxos_MC_small.cfg MultiPaxos_MC.tla", "status": 0, "reason": "exit", "wall_s": 3.33, "peak_rss_mb": 2896.8}
{"cmd": "/usr/bin/time -l $EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 8 -metadir $EVAL/meta/MCLamportMutex__tlc__w8 -config MCLamportMutex.cfg MCLamportMutex.tla", "status": 0, "reason": "exit", "wall_s": 2.92, "peak_rss_mb": 2860.4}
{"cmd": "/usr/bin/time -l $EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 8 -metadir $EVAL/meta/PaxosCommit__tlc__w8 -config PaxosCommit.cfg PaxosCommit.tla", "status": 0, "reason": "exit", "wall_s": 17.25, "peak_rss_mb": 3016.1}
{"cmd": "/usr/bin/time -l $EVAL/src/bbcvc_tla-rs/target/release/tla-rs MCPaxos.tla -config MCPaxos.cfg -workers 1", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/bbcvc_tla-rs/target/release/tla-rs MCVoting.tla -config MCVoting.cfg -workers 1", "status": 0, "reason": "exit", "wall_s": 0.23, "peak_rss_mb": 1.5}
{"cmd": "/usr/bin/time -l $EVAL/src/bbcvc_tla-rs/target/release/tla-rs MCPaxos.tla -config MCPaxosTiny.cfg -workers 1", "status": 0, "reason": "exit", "wall_s": 1.1, "peak_rss_mb": 21.4}
{"cmd": "/usr/bin/time -l $EVAL/src/bbcvc_tla-rs/target/release/tla-rs DieHard.tla -config DieHard.cfg -workers 1", "status": 12, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/bbcvc_tla-rs/target/release/tla-rs TCommit.tla -config TCommit.cfg -workers 1", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/bbcvc_tla-rs/target/release/tla-rs TwoPhase.tla -config TwoPhase.cfg -workers 1", "status": 0, "reason": "exit", "wall_s": 0.23, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/bbcvc_tla-rs/target/release/tla-rs EWD840.tla -config EWD840.cfg -workers 1", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/bbcvc_tla-rs/target/release/tla-rs SyncTerminationDetection.tla -config SyncTerminationDetection.cfg -workers 1", "status": 0, "reason": "exit", "wall_s": 0.23, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/bbcvc_tla-rs/target/release/tla-rs MCDisruptor_MPMC.tla -config MCDisruptor_MPMC_liveliness.cfg -workers 1", "status": 0, "reason": "exit", "wall_s": 0.89, "peak_rss_mb": 19.7}
{"cmd": "/usr/bin/time -l $EVAL/src/bbcvc_tla-rs/target/release/tla-rs bad.tla -config bad.cfg -workers 1", "status": 13, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/bbcvc_tla-rs/target/release/tla-rs MC.tla -config MC.cfg -workers 1", "status": 0, "reason": "exit", "wall_s": 1.11, "peak_rss_mb": 23.9}
{"cmd": "/usr/bin/time -l $EVAL/src/bbcvc_tla-rs/target/release/tla-rs MultiPaxos_MC.tla -config MultiPaxos_MC_small.cfg -workers 1", "status": 0, "reason": "exit", "wall_s": 15.19, "peak_rss_mb": 124.0}
{"cmd": "/usr/bin/time -l $EVAL/src/bbcvc_tla-rs/target/release/tla-rs MCLamportMutex.tla -config MCLamportMutex.cfg -workers 1", "status": 0, "reason": "exit", "wall_s": 13.88, "peak_rss_mb": 91.7}
{"cmd": "/usr/bin/time -l $EVAL/src/bbcvc_tla-rs/target/release/tla-rs PaxosCommit.tla -config PaxosCommit.cfg -workers 1", "status": 0, "reason": "exit", "wall_s": 92.99, "peak_rss_mb": 485.9}
{"cmd": "/usr/bin/time -l $EVAL/src/bbcvc_tla-rs/target/release/tla-rs MCPaxos.tla -config MCPaxos.cfg -workers 8", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.3}
{"cmd": "/usr/bin/time -l $EVAL/src/bbcvc_tla-rs/target/release/tla-rs MCVoting.tla -config MCVoting.cfg -workers 8", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/bbcvc_tla-rs/target/release/tla-rs MCPaxos.tla -config MCPaxosTiny.cfg -workers 8", "status": 0, "reason": "exit", "wall_s": 0.66, "peak_rss_mb": 24.0}
{"cmd": "/usr/bin/time -l $EVAL/src/bbcvc_tla-rs/target/release/tla-rs DieHard.tla -config DieHard.cfg -workers 8", "status": 12, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/bbcvc_tla-rs/target/release/tla-rs TCommit.tla -config TCommit.cfg -workers 8", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/bbcvc_tla-rs/target/release/tla-rs TwoPhase.tla -config TwoPhase.cfg -workers 8", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/bbcvc_tla-rs/target/release/tla-rs EWD840.tla -config EWD840.cfg -workers 8", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/bbcvc_tla-rs/target/release/tla-rs SyncTerminationDetection.tla -config SyncTerminationDetection.cfg -workers 8", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.4}
{"cmd": "/usr/bin/time -l $EVAL/src/bbcvc_tla-rs/target/release/tla-rs MCDisruptor_MPMC.tla -config MCDisruptor_MPMC_liveliness.cfg -workers 8", "status": 0, "reason": "exit", "wall_s": 0.88, "peak_rss_mb": 19.7}
{"cmd": "/usr/bin/time -l $EVAL/src/bbcvc_tla-rs/target/release/tla-rs bad.tla -config bad.cfg -workers 8", "status": 13, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/bbcvc_tla-rs/target/release/tla-rs MC.tla -config MC.cfg -workers 8", "status": 0, "reason": "exit", "wall_s": 1.11, "peak_rss_mb": 23.0}
{"cmd": "/usr/bin/time -l $EVAL/src/bbcvc_tla-rs/target/release/tla-rs MultiPaxos_MC.tla -config MultiPaxos_MC_small.cfg -workers 8", "status": 0, "reason": "exit", "wall_s": 4.86, "peak_rss_mb": 190.0}
{"cmd": "/usr/bin/time -l $EVAL/src/bbcvc_tla-rs/target/release/tla-rs MCLamportMutex.tla -config MCLamportMutex.cfg -workers 8", "status": 0, "reason": "exit", "wall_s": 3.32, "peak_rss_mb": 155.8}
{"cmd": "/usr/bin/time -l $EVAL/src/bbcvc_tla-rs/target/release/tla-rs PaxosCommit.tla -config PaxosCommit.cfg -workers 8", "status": 0, "reason": "exit", "wall_s": 26.32, "peak_rss_mb": 830.2}
{"cmd": "/usr/bin/time -l $EVAL/src/enode_diodor/target/release/diodor check -workers 1 -config MCPaxos.cfg MCPaxos.tla", "status": 3, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/enode_diodor/target/release/diodor check -workers 1 -config MCVoting.cfg MCVoting.tla", "status": 3, "reason": "exit", "wall_s": 0.23, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/enode_diodor/target/release/diodor check -workers 1 -config MCPaxosTiny.cfg MCPaxos.tla", "status": 3, "reason": "exit", "wall_s": 0.23, "peak_rss_mb": 1.7}
{"cmd": "/usr/bin/time -l $EVAL/src/enode_diodor/target/release/diodor check -workers 1 -config DieHard.cfg DieHard.tla", "status": 12, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/enode_diodor/target/release/diodor check -workers 1 -config TCommit.cfg TCommit.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/enode_diodor/target/release/diodor check -workers 1 -config TwoPhase.cfg TwoPhase.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/enode_diodor/target/release/diodor check -workers 1 -config EWD840.cfg EWD840.tla", "status": 3, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/enode_diodor/target/release/diodor check -workers 1 -config SyncTerminationDetection.cfg SyncTerminationDetection.tla", "status": 0, "reason": "exit", "wall_s": 0.23, "peak_rss_mb": 1.4}
{"cmd": "/usr/bin/time -l $EVAL/src/enode_diodor/target/release/diodor check -workers 1 -config MCDisruptor_MPMC_liveliness.cfg MCDisruptor_MPMC.tla", "status": 0, "reason": "exit", "wall_s": 0.23, "peak_rss_mb": 2.0}
{"cmd": "/usr/bin/time -l $EVAL/src/enode_diodor/target/release/diodor check -workers 1 -config bad.cfg bad.tla", "status": 13, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/enode_diodor/target/release/diodor check -workers 1 -config MC.cfg MC.tla", "status": 0, "reason": "exit", "wall_s": 0.23, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/enode_diodor/target/release/diodor check -workers 1 -config MultiPaxos_MC_small.cfg MultiPaxos_MC.tla", "status": 3, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/enode_diodor/target/release/diodor check -workers 1 -config MCLamportMutex.cfg MCLamportMutex.tla", "status": 0, "reason": "exit", "wall_s": 0.66, "peak_rss_mb": 71.9}
{"cmd": "/usr/bin/time -l $EVAL/src/enode_diodor/target/release/diodor check -workers 1 -config PaxosCommit.cfg PaxosCommit.tla", "status": 0, "reason": "exit", "wall_s": 16.53, "peak_rss_mb": 545.2}
{"cmd": "/usr/bin/time -l $EVAL/src/enode_diodor/target/release/diodor check -workers 8 -config MCPaxos.cfg MCPaxos.tla", "status": 3, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/enode_diodor/target/release/diodor check -workers 8 -config MCVoting.cfg MCVoting.tla", "status": 3, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/enode_diodor/target/release/diodor check -workers 8 -config MCPaxosTiny.cfg MCPaxos.tla", "status": 3, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 2.9}
{"cmd": "/usr/bin/time -l $EVAL/src/enode_diodor/target/release/diodor check -workers 8 -config DieHard.cfg DieHard.tla", "status": 12, "reason": "exit", "wall_s": 0.23, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/enode_diodor/target/release/diodor check -workers 8 -config TCommit.cfg TCommit.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.4}
{"cmd": "/usr/bin/time -l $EVAL/src/enode_diodor/target/release/diodor check -workers 8 -config TwoPhase.cfg TwoPhase.tla", "status": 0, "reason": "exit", "wall_s": 0.23, "peak_rss_mb": 2.9}
{"cmd": "/usr/bin/time -l $EVAL/src/enode_diodor/target/release/diodor check -workers 8 -config EWD840.cfg EWD840.tla", "status": 3, "reason": "exit", "wall_s": 0.23, "peak_rss_mb": 3.0}
{"cmd": "/usr/bin/time -l $EVAL/src/enode_diodor/target/release/diodor check -workers 8 -config SyncTerminationDetection.cfg SyncTerminationDetection.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/enode_diodor/target/release/diodor check -workers 8 -config MCDisruptor_MPMC_liveliness.cfg MCDisruptor_MPMC.tla", "status": 0, "reason": "exit", "wall_s": 0.23, "peak_rss_mb": 1.4}
{"cmd": "/usr/bin/time -l $EVAL/src/enode_diodor/target/release/diodor check -workers 8 -config bad.cfg bad.tla", "status": 13, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/enode_diodor/target/release/diodor check -workers 8 -config MC.cfg MC.tla", "status": 0, "reason": "exit", "wall_s": 0.23, "peak_rss_mb": 1.4}
{"cmd": "/usr/bin/time -l $EVAL/src/enode_diodor/target/release/diodor check -workers 8 -config MultiPaxos_MC_small.cfg MultiPaxos_MC.tla", "status": 3, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/enode_diodor/target/release/diodor check -workers 8 -config MCLamportMutex.cfg MCLamportMutex.tla", "status": 0, "reason": "exit", "wall_s": 0.23, "peak_rss_mb": 1.5}
{"cmd": "/usr/bin/time -l $EVAL/src/enode_diodor/target/release/diodor check -workers 8 -config PaxosCommit.cfg PaxosCommit.tla", "status": 0, "reason": "exit", "wall_s": 6.43, "peak_rss_mb": 818.5}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 1 -metadir $EVAL/meta/MCPaxos__tlamc__w1 -config MCPaxos.cfg MCPaxos.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 1 -metadir $EVAL/meta/MCVoting__tlamc__w1 -config MCVoting.cfg MCVoting.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 1 -metadir $EVAL/meta/MCPaxosTiny__tlamc__w1 -config MCPaxosTiny.cfg MCPaxos.tla", "status": 0, "reason": "exit", "wall_s": 0.66, "peak_rss_mb": 20.8}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 1 -metadir $EVAL/meta/DieHard__tlamc__w1 -config DieHard.cfg DieHard.tla", "status": 12, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 1 -metadir $EVAL/meta/TCommit__tlamc__w1 -config TCommit.cfg TCommit.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 1 -metadir $EVAL/meta/TwoPhase__tlamc__w1 -config TwoPhase.cfg TwoPhase.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 1 -metadir $EVAL/meta/EWD840__tlamc__w1 -config EWD840.cfg EWD840.tla", "status": 2, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 1 -metadir $EVAL/meta/SyncTermDet__tlamc__w1 -config SyncTerminationDetection.cfg SyncTerminationDetection.tla", "status": 2, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 1 -metadir $EVAL/meta/DisruptorLive__tlamc__w1 -config MCDisruptor_MPMC_liveliness.cfg MCDisruptor_MPMC.tla", "status": 0, "reason": "exit", "wall_s": 0.66, "peak_rss_mb": 26.3}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 1 -metadir $EVAL/meta/RefinementBad__tlamc__w1 -config bad.cfg bad.tla", "status": 12, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 1 -metadir $EVAL/meta/ReadersWriters__tlamc__w1 -config MC.cfg MC.tla", "status": 0, "reason": "exit", "wall_s": 0.44, "peak_rss_mb": 27.2}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 1 -metadir $EVAL/meta/MultiPaxos_small__tlamc__w1 -config MultiPaxos_MC_small.cfg MultiPaxos_MC.tla", "status": 0, "reason": "exit", "wall_s": 7.71, "peak_rss_mb": 146.5}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 1 -metadir $EVAL/meta/MCLamportMutex__tlamc__w1 -config MCLamportMutex.cfg MCLamportMutex.tla", "status": 0, "reason": "exit", "wall_s": 6.16, "peak_rss_mb": 67.8}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 1 -metadir $EVAL/meta/PaxosCommit__tlamc__w1 -config PaxosCommit.cfg PaxosCommit.tla", "status": 0, "reason": "exit", "wall_s": 38.63, "peak_rss_mb": 282.6}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 8 -metadir $EVAL/meta/MCPaxos__tlamc__w8 -config MCPaxos.cfg MCPaxos.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 8 -metadir $EVAL/meta/MCVoting__tlamc__w8 -config MCVoting.cfg MCVoting.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 8 -metadir $EVAL/meta/MCPaxosTiny__tlamc__w8 -config MCPaxosTiny.cfg MCPaxos.tla", "status": 0, "reason": "exit", "wall_s": 0.23, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 8 -metadir $EVAL/meta/DieHard__tlamc__w8 -config DieHard.cfg DieHard.tla", "status": 12, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 8 -metadir $EVAL/meta/TCommit__tlamc__w8 -config TCommit.cfg TCommit.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 8 -metadir $EVAL/meta/TwoPhase__tlamc__w8 -config TwoPhase.cfg TwoPhase.tla", "status": 0, "reason": "exit", "wall_s": 0.23, "peak_rss_mb": 1.3}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 8 -metadir $EVAL/meta/EWD840__tlamc__w8 -config EWD840.cfg EWD840.tla", "status": 2, "reason": "exit", "wall_s": 0.23, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 8 -metadir $EVAL/meta/SyncTermDet__tlamc__w8 -config SyncTerminationDetection.cfg SyncTerminationDetection.tla", "status": 2, "reason": "exit", "wall_s": 0.23, "peak_rss_mb": 1.3}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 8 -metadir $EVAL/meta/DisruptorLive__tlamc__w8 -config MCDisruptor_MPMC_liveliness.cfg MCDisruptor_MPMC.tla", "status": 0, "reason": "exit", "wall_s": 0.23, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 8 -metadir $EVAL/meta/RefinementBad__tlamc__w8 -config bad.cfg bad.tla", "status": 12, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 8 -metadir $EVAL/meta/ReadersWriters__tlamc__w8 -config MC.cfg MC.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 8 -metadir $EVAL/meta/MultiPaxos_small__tlamc__w8 -config MultiPaxos_MC_small.cfg MultiPaxos_MC.tla", "status": 0, "reason": "exit", "wall_s": 1.11, "peak_rss_mb": 222.2}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 8 -metadir $EVAL/meta/MCLamportMutex__tlamc__w8 -config MCLamportMutex.cfg MCLamportMutex.tla", "status": 0, "reason": "exit", "wall_s": 2.66, "peak_rss_mb": 105.6}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 8 -metadir $EVAL/meta/PaxosCommit__tlamc__w8 -config PaxosCommit.cfg PaxosCommit.tla", "status": 0, "reason": "exit", "wall_s": 6.2, "peak_rss_mb": 469.7}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -compile -workers 8 -metadir $EVAL/meta/MCLamportMutex__tlamcc__w8 -config MCLamportMutex.cfg MCLamportMutex.tla", "status": 0, "reason": "exit", "wall_s": 17.22, "peak_rss_mb": 496.3}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -compile -workers 8 -metadir $EVAL/meta/MultiPaxos_small__tlamcc__w8 -config MultiPaxos_MC_small.cfg MultiPaxos_MC.tla", "status": 0, "reason": "exit", "wall_s": 9.52, "peak_rss_mb": 483.8}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -compile -workers 8 -metadir $EVAL/meta/PaxosCommit__tlamcc__w8 -config PaxosCommit.cfg PaxosCommit.tla", "status": 0, "reason": "exit", "wall_s": 10.61, "peak_rss_mb": 475.2}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -compile -workers 8 -metadir $EVAL/meta/MCLamportMutex__tlamcc2__w8 -config MCLamportMutex.cfg MCLamportMutex.tla", "status": 0, "reason": "exit", "wall_s": 0.67, "peak_rss_mb": 107.8}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -compile -workers 8 -metadir $EVAL/meta/MultiPaxos_small__tlamcc2__w8 -config MultiPaxos_MC_small.cfg MultiPaxos_MC.tla", "status": 0, "reason": "exit", "wall_s": 0.89, "peak_rss_mb": 326.1}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -compile -workers 8 -metadir $EVAL/meta/PaxosCommit__tlamcc2__w8 -config PaxosCommit.cfg PaxosCommit.tla", "status": 0, "reason": "exit", "wall_s": 3.54, "peak_rss_mb": 445.0}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -compile -workers 1 -metadir $EVAL/meta/MCLamportMutex__tlamcc2__w1 -config MCLamportMutex.cfg MCLamportMutex.tla", "status": 0, "reason": "exit", "wall_s": 3.3, "peak_rss_mb": 65.0}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -compile -workers 1 -metadir $EVAL/meta/MultiPaxos_small__tlamcc2__w1 -config MultiPaxos_MC_small.cfg MultiPaxos_MC.tla", "status": 0, "reason": "exit", "wall_s": 6.38, "peak_rss_mb": 153.5}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -compile -workers 1 -metadir $EVAL/meta/PaxosCommit__tlamcc2__w1 -config PaxosCommit.cfg PaxosCommit.tla", "status": 0, "reason": "exit", "wall_s": 24.26, "peak_rss_mb": 285.1}
{"cmd": "/usr/bin/time -l $EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 1 -metadir $EVAL/meta/RTHourClock__tlc__w1 -config MCRealTimeHourClock.cfg MCRealTimeHourClock.tla", "status": 13, "reason": "exit", "wall_s": 0.91, "peak_rss_mb": 142.9}
{"cmd": "/usr/bin/time -l $EVAL/jdk/jdk-21.0.13.1+2/Contents/Home/bin/java -XX:+UseParallelGC -Xmx8g -XX:MaxDirectMemorySize=4g -Djava.io.tmpdir=$EVAL/tmp -cp $EVAL/dl-tlc/tla2tools.jar tlc2.TLC -workers 8 -metadir $EVAL/meta/RTHourClock__tlc__w8 -config MCRealTimeHourClock.cfg MCRealTimeHourClock.tla", "status": 13, "reason": "exit", "wall_s": 0.91, "peak_rss_mb": 144.0}
{"cmd": "/usr/bin/time -l $EVAL/src/bbcvc_tla-rs/target/release/tla-rs MCRealTimeHourClock.tla -config MCRealTimeHourClock.cfg -workers 1", "status": 13, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/bbcvc_tla-rs/target/release/tla-rs MCRealTimeHourClock.tla -config MCRealTimeHourClock.cfg -workers 8", "status": 13, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 1 -metadir $EVAL/meta/RTHourClock__tlamc__w1 -config MCRealTimeHourClock.cfg MCRealTimeHourClock.tla", "status": 2, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/ddalton_tla-mc/target/release/tla-mc -workers 8 -metadir $EVAL/meta/RTHourClock__tlamc__w8 -config MCRealTimeHourClock.cfg MCRealTimeHourClock.tla", "status": 2, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -workers 1 -config MCRealTimeHourClock.cfg MCRealTimeHourClock.tla", "status": 13, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -workers 8 -config MCRealTimeHourClock.cfg MCRealTimeHourClock.tla", "status": 13, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -tlc -workers 1 -config MCRealTimeHourClock.cfg MCRealTimeHourClock.tla", "status": 13, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -tlc -workers 8 -config MCRealTimeHourClock.cfg MCRealTimeHourClock.tla", "status": 13, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.7}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -tlc -workers 8 -config MCPaxos.cfg MCPaxos.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -tlc -workers 8 -config MCVoting.cfg MCVoting.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -tlc -workers 8 -config MCPaxosTiny.cfg MCPaxos.tla", "status": 0, "reason": "exit", "wall_s": 0.23, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -tlc -workers 8 -config DieHard.cfg DieHard.tla", "status": 12, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -tlc -workers 8 -config TCommit.cfg TCommit.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -tlc -workers 8 -config TwoPhase.cfg TwoPhase.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -tlc -workers 8 -config EWD840.cfg EWD840.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -tlc -workers 8 -config SyncTerminationDetection.cfg SyncTerminationDetection.tla", "status": 0, "reason": "exit", "wall_s": 0.23, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -tlc -workers 8 -config MCDisruptor_MPMC_liveliness.cfg MCDisruptor_MPMC.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -tlc -workers 8 -config bad.cfg bad.tla", "status": 13, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -tlc -workers 8 -config MC.cfg MC.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -tlc -workers 8 -config MultiPaxos_MC_small.cfg MultiPaxos_MC.tla", "status": 0, "reason": "exit", "wall_s": 0.67, "peak_rss_mb": 140.4}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -tlc -workers 8 -config MCLamportMutex.cfg MCLamportMutex.tla", "status": 0, "reason": "exit", "wall_s": 0.22, "peak_rss_mb": 1.2}
{"cmd": "/usr/bin/time -l $EVAL/src/tlaplus-x_tlx/target/release/tlx check -tlc -workers 8 -config PaxosCommit.cfg PaxosCommit.tla", "status": 0, "reason": "exit", "wall_s": 0.44, "peak_rss_mb": 131.0}
```
