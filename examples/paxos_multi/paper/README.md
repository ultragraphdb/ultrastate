# Multi-Paxos: the paper

[`lamport-paxos.pdf`](lamport-paxos.pdf): Leslie Lamport, *The Part-Time Parliament*, ACM Transactions on Computer Systems 16(2), May
1998, 133–169; minor corrections 29 August 2000.

## Sections in scope

| Section   | Content                                                                                       |
|-----------|-----------------------------------------------------------------------------------------------|
| §1.2      | Requirements: consistency of the ledgers                                                      |
| §2.1–§2.4 | The single-decree Synod protocol each decree number runs, as in `../paxos_part_time_parliament` |
| §3.1–§3.2 | The multi-decree Parliament and its properties                                                |

Out of scope: §3.3 (further developments: the law, choosing the president, learning decrees) and §4 (the relation to
computer science); liveness.

## Claims to prove

| Where      | Claim                                                                 |
|------------|-----------------------------------------------------------------------|
| §1.2, §3.2 | no two ledgers hold different decrees under the same number           |
| §2.1       | for each decree number, the claims of `../paxos_part_time_parliament` |

## Still to write

The state kept across a crash, the deliberate bug and the departures from the paper are written with the
specification.
