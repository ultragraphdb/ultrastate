# node_program Specification

## Purpose
What a program around a generated core must keep, and how an exploration of one machine with a simulated disk checks it.

## Requirements
### Requirement: One machine checked against the rules
An exploration of a program around a generated core SHALL run the program itself, with the committed core, on a
simulated disk. It SHALL check rules 1 to 5 of `docs/PROOF_TRANSFER.md`, "What the calling program must do", in every
state it reaches. It SHALL compute the expected node by its own calls of `step`, and SHALL NOT take it from the program.

#### Scenario: Power fails after a message has left
- **WHEN** a message leaves the machine and the power fails directly afterwards
- **THEN** the node restored is the one from which the message left, or a later one

#### Scenario: The process ends during a store
- **WHEN** the process ends after the new record has taken its name and before the directory is synced
- **THEN** the program starts again from the old record or the new one, and sends nothing before it has stored that one
  again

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
The exploration SHALL allow a power loss or the end of the process between any two calls to the system, without a limit
on their number, and at most one call that fails in a run. It MAY limit how often the process ends in a row without a
power loss or a quiet point between; its result SHALL then name the limit. The program SHALL go on from a node that the
rules allow; it SHALL NOT start from an older one. Once its record was made, no start SHALL be refused. A disk that
loses or changes what it has confirmed is out of scope, and the documentation SHALL name the file system as responsible
for it.

#### Scenario: A failed sync, then a new start
- **WHEN** a sync fails, the process ends, and the next start reads a record that will never reach the disk
- **THEN** nothing leaves before the record has been stored again

#### Scenario: Two crashes in a row
- **WHEN** the process ends at any moment of a store, and the power fails at any moment of the next start
- **THEN** the old record or the new one is there, whole, and the program starts from it

#### Scenario: No record
- **WHEN** a start finds no record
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

