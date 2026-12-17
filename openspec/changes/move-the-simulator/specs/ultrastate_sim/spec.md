## ADDED Requirements

### Requirement: A crate for tests alone
The crate `ultrastate_sim` SHALL have no dependencies and SHALL name no I/O interface. It SHALL NOT be published. No
crate that is published SHALL name it outside `[dev-dependencies]`.

#### Scenario: The dependencies
- **WHEN** `cargo tree -p ultrastate_sim -e normal` runs
- **THEN** it lists the crate alone

#### Scenario: A published crate tests with it
- **WHEN** a crate that names `ultrastate_sim` under `[dev-dependencies]` is packaged
- **THEN** the packaged manifest does not name it, and packaging succeeds without `ultrastate_sim` on crates.io

### Requirement: One chooser for every decision
Every random decision of the disk SHALL be asked of a chooser that the caller hands in with the call. The chooser SHALL
draw from a seed, or take its answers from a list. `ultrastate_sweep` SHALL use the same chooser, so that a list of
answers means the same to the explorer and to the disk.

#### Scenario: A seed repeats a run
- **WHEN** the same calls are made twice with choosers of the same seed
- **THEN** every result, every byte and the digest are the same

#### Scenario: One chooser for disk and network
- **WHEN** a program hands the same chooser to the disk and to its own simulated network
- **THEN** one list of answers decides both, in the order of the calls

#### Scenario: A list from another run
- **WHEN** an answer of the list is out of range for the decision asked
- **THEN** the chooser says at which place the run departed from the list

### Requirement: Written is not durable
The disk SHALL keep, for each file and each directory, what is written apart from what is durable. A sync of a file
SHALL make its earlier writes durable, and a sync of a directory its entries. A sync of one SHALL NOT make the other
durable.

After a power loss, the chooser SHALL decide for each write that no sync covers whether it is kept, lost, or cut at a
sector. The end of the process alone SHALL keep everything that was written.

#### Scenario: A file synced, its directory not
- **WHEN** a file is created, written and synced, its directory is not, and the power fails
- **THEN** there is an answer after which the file is gone

#### Scenario: Two writes without a sync
- **WHEN** two writes are not synced and the power fails
- **THEN** there is an answer after which the later one is on the disk and the earlier one is not

#### Scenario: The process ends
- **WHEN** a write is not synced and the process ends
- **THEN** the next start reads what was written

### Requirement: Faults by rate and by place
The disk SHALL inject each of its faults at a given rate, and SHALL inject one at exactly the n-th operation on request.
The faults SHALL include: a write that is short, torn, lost or misdirected, reported or not; a sector that cannot be
read; a flipped bit; a misdirected read; a failed sync; a refused reservation; a refused punch. The documentation of
each SHALL name the real failure it stands for.

The caller SHALL number the operations, so that an operation submitted first and finished later keeps its number.

#### Scenario: A failed sync
- **WHEN** a sync fails
- **THEN** it reports an error, and the writes it should have covered are not durable, also after a later sync succeeds

#### Scenario: A placed fault
- **WHEN** a fault is placed on operation 3 and operations 1 to 5 run
- **THEN** it strikes operation 3 and no other

### Requirement: Contents without history
The disk SHALL give what its files and directories hold, as a read would show it, as a value, and SHALL say whether all
of it is durable. It SHALL start from such a value, with all of it durable. The value SHALL hold nothing of how the
contents came about: no clock, no counter, no number of an operation.

#### Scenario: A crash and a start
- **WHEN** a program starts, writes again what is there already, syncs it, crashes, and starts again
- **THEN** the contents equal those after the first start

#### Scenario: A start from contents
- **WHEN** all contents of a disk are durable, another disk is started from them, and both get the same calls and
  answers
- **THEN** both give the same results

#### Scenario: Something is not durable
- **WHEN** the contents are taken while a write is not synced
- **THEN** the disk says that not all of them are durable

### Requirement: A digest that merges only what is alike
The digest of a disk SHALL take in everything that can change what the disk does next. It SHALL leave out what only
records the past, such as counters. A digest kept from an earlier call SHALL be dropped when the contents change, and a
test mode SHALL compare every kept digest with a fresh one.

#### Scenario: The same contents by another way
- **WHEN** two disks reach the same contents by different operations
- **THEN** their digests are equal

#### Scenario: One durable bit
- **WHEN** two disks differ in one durable bit that a read can reach
- **THEN** their digests differ

### Requirement: Memory at construction only
The disk SHALL allocate when it is built, from stated sizes, and not in a call. A write past the size of a file SHALL be
refused as on a full disk.

#### Scenario: A sealed run
- **WHEN** a run of every operation, every fault, a power loss and a digest takes place under an allocator that aborts
- **THEN** it ends without an abort

### Requirement: A full list of unsynced writes is reported
The disk SHALL count, in every build, the writes and the changes to directories that it made durable for want of room,
so that a check can refuse to call such a run complete. It keeps those that no sync covers in lists of stated size. When
a list is full, its oldest entry becomes durable, and no power loss can undo it any more.

#### Scenario: One write too many
- **WHEN** the list holds two writes and a third is made without a sync
- **THEN** the disk reports one write made durable for want of room

#### Scenario: Enough room
- **WHEN** no list was ever full
- **THEN** the disk reports none, and every unsynced write can still be lost
