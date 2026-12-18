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
The generator SHALL write the core from a specification's production configuration as from its checked configuration.
A check SHALL generate both and refuse the pair when the two cores differ anywhere but in `constants.rs` and in the type
aliases that the constants size.

#### Scenario: Only the sizes differ
- **WHEN** the core is generated from `Model.cfg` and from `Production.cfg` of the same specification
- **THEN** the check passes, and the production core's table holds as many slots as `Production.cfg` declares

#### Scenario: A specification that branches on a size
- **WHEN** a test plants a change that makes the two cores differ in a step arm
- **THEN** the check fails and names the file and the line

### Requirement: Unsigned storage
With `--unsigned` the generator SHALL store a domain whose least value is 0 in the narrowest unsigned type that holds
it, up to `u64`, and keep intermediates in signed types wide enough for every value they reach. Without the option the
generated code SHALL be what it is today.

#### Scenario: A time in nanoseconds
- **WHEN** a field's domain is `0..2^63-1` and the generator runs with `--unsigned`
- **THEN** the field is a `u64`

#### Scenario: The examples are unchanged
- **WHEN** every example is generated without `--unsigned`
- **THEN** its output equals the committed output byte for byte

### Requirement: The step in place
With `--in_place` the generator SHALL also write `step_in_place(&mut Node, Event) -> Out`, which changes the node where
it lies and gives the output `step` gives, and a test in the check crate SHALL compare the two on every node and event
it builds.

#### Scenario: Both steps agree
- **WHEN** the check crate's tests run on a core generated with `--in_place`
- **THEN** for every node and event, `step_in_place` leaves the node `step` returns and gives the same output

### Requirement: A manifest that stands alone
With `--manifest=standalone` the generator SHALL write manifests that inherit nothing from the host's workspace: they
SHALL take `edition`, `rust-version`, `version`, `license` and `publish` from `crate.toml` beside the specification's
`config.path`, and name UltraState's crates by git and the branch `main`. The core SHALL have no dependency.

#### Scenario: Built in a workspace that declares nothing
- **WHEN** the core and its check crate are generated with `--manifest=standalone` into a workspace without
  `[workspace.package]`, `[workspace.lints]` or `[workspace.dependencies]`
- **THEN** both build, and the check crate's modes run
