## ADDED Requirements

### Requirement: One machine checked against the rules
An exploration of a program around a generated core SHALL run the program itself, with the committed core, on a
simulated disk. It SHALL check rules 1 to 5 of `docs/PROOF_TRANSFER.md`, "What the calling program must do", in every
state it reaches. It SHALL compute the expected node by its own calls of `step`, and SHALL NOT take it from the program.

#### Scenario: Power fails after a message has left
- **WHEN** a message leaves the machine and the power fails directly afterwards
- **THEN** the node restored is the one from which the message left, or a later one

#### Scenario: The process ends between two copies
- **WHEN** the process ends after the first copy of the record is written and before the second
- **THEN** the program starts again from one of the two nodes, and sends nothing before it has stored that node in both
  copies again

#### Scenario: Power fails during the first start
- **WHEN** the power fails at any moment before the first step
- **THEN** no message has left, and the program either starts at `init_node(p)` or refuses to start

### Requirement: Everything that can arrive in a group
The exploration SHALL offer the program, at each quiet point, every event that happens in some state of the cluster to a
node in the program's state, and no other event of the core. It SHALL fail if the program is in a state that no node of
the cluster has. It SHALL also offer altered bytes, a message of an older group, a message for another node and a
message that is too short. The program SHALL NOT change its node or send anything because of these four.

#### Scenario: The pairs of the receipt
- **WHEN** the events offered to the nodes are counted, the restart included
- **THEN** there are as many pairs of state and event as the receipt of the crate names

#### Scenario: A state outside the cluster
- **WHEN** the program goes on from a node that the cluster does not have
- **THEN** the exploration fails, even if no rule has been seen to break

#### Scenario: A message of an older group
- **WHEN** a whole and unaltered message arrives that names an older group
- **THEN** the program takes no step and sends nothing

### Requirement: Faults of the disk
The exploration SHALL allow a power loss or the end of the process between any two steps, without a limit on their
number, and at most one further fault of the disk in a run. Only a run for a planted bug that needs two MAY allow two.
The program SHALL go on from a node that the rules allow, or SHALL refuse to start; it SHALL NOT start from an older
node. Once its store was made, it SHALL refuse only if no copy on the disk is whole or a read went wrong. Without a
further fault, it SHALL always start.

#### Scenario: A write silently lost
- **WHEN** the disk reports the write of one copy as done but has not kept it
- **THEN** the program notices before anything leaves, and starts again from the disk

#### Scenario: A failed sync, then a new start
- **WHEN** a sync fails, the process ends, and the next start reads a copy that will never reach the disk
- **THEN** nothing leaves before both copies have been stored again

#### Scenario: Two crashes in a row
- **WHEN** the process ends between the write of one copy and its sync, and the power fails during the next start
- **THEN** one of the two copies is whole, and the program starts from it

#### Scenario: Both copies damaged
- **WHEN** neither copy has a valid checksum
- **THEN** the program refuses to start, and does not begin at `init_node(p)`

### Requirement: Planted bugs are found
For each of rules 1 to 5, at least one bug that breaks it SHALL be planted in the program, compiled only on request. The
exploration SHALL fail on each, and SHALL name the rule and a sequence of answers that replays the failure.

#### Scenario: Sending before the sync
- **WHEN** the program is compiled with `ultrastate_mutant="node_sends_early"`
- **THEN** the exploration reports rule 4 as broken, with a sequence that replays it

### Requirement: The result names its bounds
An exploration SHALL report the constants of the core, the faults allowed, the number of states, and whether it found
every state or stopped at a limit. It SHALL report for each fault and each event of the core whether the fault struck
during that event, and SHALL name the pairs that never occurred. It SHALL NOT report a run that stopped at a limit as
complete.

#### Scenario: A limit is reached
- **WHEN** an exploration stops after ten minutes
- **THEN** its report says that states are missing, and names the limit

### Requirement: No dependency on Longshore
No crate of UltraState's workspace SHALL depend on Longshore. A trial that uses Longshore SHALL be a workspace of its
own, with the commit pinned.

#### Scenario: The lock file
- **WHEN** the trial is built
- **THEN** UltraState's `Cargo.lock` does not change
