## ADDED Requirements

### Requirement: A check crate for a single state machine
For a root module that defines `Node`, `Event`, `Step` and `InitNode` but no cluster, the generator SHALL write with
`--check_crate` a check crate whose model starts at `InitNode` and applies `Step` for any event of `Event`. Its modes
`plain`, `steps`, `edges`, `obligation_steps`, `alpha` and `receipt` SHALL check what they check for a cluster, and the
receipt SHALL name the machine's model.

#### Scenario: A table of deadlines is checked
- **WHEN** the generator runs with `--check_crate` on a specification of a table of deadlines without a cluster
- **THEN** it writes `<name>_check`, and its modes `steps` and `edges` explore the table and pass

#### Scenario: A cluster is checked as before
- **WHEN** the generator runs with `--check_crate` on a cluster
- **THEN** the check crate is the same as before this change

### Requirement: The core for production sizes
With `--sizes=<configuration>` the generator SHALL load, type and check the model from its own configuration, and print
the core with the integer constants of the given one. It SHALL read a domain `a..b` over literals and integer constants as
an interval without listing its values, and SHALL refuse every other definition that depends on a resized constant,
naming the constant and the place. The given configuration SHALL hold an integer for each integer constant of the model
and nothing else. With `--check_crate` the generator SHALL refuse sizes other than the model's own, which
`--sizes=<the model's configuration>` gives. Without the option the generated code SHALL be what it is today.

#### Scenario: A table for production
- **WHEN** the core of the table is generated with 65,536 slots and times `0..2^63-1` as its production sizes
- **THEN** the generator finishes within its tests' memory and time limits, and the core's table holds 65,536 slots

#### Scenario: A set that a size filters
- **WHEN** a definition the core uses is `{t \in 0..MaxTime : t % 2 = 0}` and `--sizes` changes `MaxTime`
- **THEN** the generator refuses it and names `MaxTime`

#### Scenario: The checked core prints as the shipped one
- **WHEN** the generator runs with `--check_crate` and `--sizes` names the model's own configuration
- **THEN** it writes the core in the form of the production core at the model's sizes, and the check crate's modes pass

### Requirement: The same code at both sizes
`scripts/same-but-constants.py` SHALL compare the checked core with the shipped one, and refuse the pair unless both come
from the same specification, model and options and differ only in comments, layout, the type `Int` stores, and integer
literals that give the same constant, the same interval bound or the same interval's number of values in the two
configurations.

#### Scenario: Only the sizes differ
- **WHEN** the script runs on the table's two configurations
- **THEN** it passes

#### Scenario: A step arm differs
- **WHEN** a test plants a difference in a step arm of one core
- **THEN** the script fails and names the file and the line

#### Scenario: A literal of another constant
- **WHEN** two constants are equal in the model and a test plants the production value of one in the place of the other
- **THEN** the script fails and names both literals and those that the sizes give

### Requirement: Unsigned storage
With `--unsigned` the generator SHALL store integers in the narrowest unsigned type that holds every stored value, up to
`u64`, and compute in `i64`. It SHALL refuse a stored domain with a negative value and an expression that may leave
`i64`. Without the option the generated code SHALL be what it is today.

#### Scenario: A time in nanoseconds
- **WHEN** a field's domain is `0..2^63-1` and the generator runs with `--unsigned`
- **THEN** the field is a `u64`

#### Scenario: A negative sentinel
- **WHEN** a field's domain holds `-1` and the generator runs with `--unsigned`
- **THEN** the generator refuses the domain and names it

#### Scenario: The examples are unchanged
- **WHEN** every example is generated without `--unsigned`
- **THEN** its output equals the committed output byte for byte

### Requirement: The step in place
With `--in_place` the generator SHALL also write `step_in_place(&mut Node, Event) -> Out`, which changes the node where
it lies and gives the output `step` gives, and the check crate SHALL compare the two on every pair of node and event on
which it compares `step` with tla-rs.

#### Scenario: Both steps agree
- **WHEN** the check crate's tests run on a core generated with `--in_place`
- **THEN** for every pair of node and event they apply, `step_in_place` leaves the node `step` returns and gives the same output

#### Scenario: A step in place that differs
- **WHEN** a test plants a missing assignment in `step_in_place`
- **THEN** the check crate's modes `steps` and `obligation_steps` fail and name the node and the event

### Requirement: A manifest that stands alone
With `--manifest=standalone` the generator SHALL write manifests that inherit nothing from the host's workspace: they
SHALL take `edition`, `rust-version`, `version`, `license` and `publish` from `crate.toml` beside the specification's
`config.path`, and name UltraState's crates by git and the branch `main`. The core SHALL have no dependency. Neither a
check crate nor a core printed with `--sizes` and `--check_crate` SHALL be published, whatever `crate.toml` states. The
generator SHALL refuse a `crate.toml` that does not state each of the five keys once.

#### Scenario: Built in a workspace that declares nothing
- **WHEN** the core and its check crate are generated with `--manifest=standalone` into a workspace without
  `[workspace.package]`, `[workspace.lints]` or `[workspace.dependencies]`
- **THEN** both build, and the check crate's modes run
