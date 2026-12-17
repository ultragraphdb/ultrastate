## MODIFIED Requirements

### Requirement: Layout
By default the generator SHALL write one `src/lib.rs`. With `--multiple_out_files` it SHALL write
one module per type and per step arm, and the cluster, when the root module is one, to
`src/cluster/`: its state, one module per type and one per `impl` block. In that layout `src/lib.rs` re-exports the public items,
and each file imports exactly what it uses. With `--folder_out_name=<name>` it SHALL write the
crate to `<out>/<name>/` and name the package `<name>`; the name SHALL match `[a-z][a-z0-9_]*`.
The code it writes SHALL NOT depend on whether it checked the obligations.

#### Scenario: A core named as a module of its check crate
- **WHEN** the generator runs with `--check_crate --folder_out_name=message` on a cluster
- **THEN** `message_check`, which has a module `message`, builds and its checks pass

#### Scenario: One module per type
- **WHEN** the generator runs with `--multiple_out_files --folder_out_name=paxos_single`
- **THEN** `out/paxos_single/` holds a package named `paxos_single` with `src/types/`, `src/step/`, `src/constants.rs`, `src/operators.rs` and `src/utils.rs`, and the crate's public API equals the single-file layout's

#### Scenario: The check crate beside the core
- **WHEN** the generator runs with `--check_crate` on a cluster
- **THEN** it also writes the `std` package `<name>_check` to `<out>/<name>_check/`, with the same headers: α of each type and its inverse, every value of each type of at most 2¹⁶ values it can build, the cluster as an `ultrastate_sweep` model, the binary `<name>_check`, whose modes `plain`, `steps` and `edges` explore, check step agreement and compare successor sets, and whose modes `obligation_steps` and `alpha` check step agreement on the obligations' pairs and check α without exploring, and tests under `tests/` that run `alpha`, `obligation_steps`, and `steps` and `edges` on an exploration bounded at 1,000 states and, built with `--release`, on the complete exploration; on a root module that is not a cluster it writes nothing and says so

#### Scenario: A long check of the obligations' pairs
- **WHEN** the generator runs with `--check_crate`
- **THEN** the check crate's test that runs `obligation_steps` is ignored by default, its reason names the mode, and the mode itself still checks every pair

#### Scenario: The same code without the obligations
- **WHEN** the generator runs on one model with and without `--skip_obligations`
- **THEN** the code below every header is the same

### Requirement: The generated crate is committed and held fresh
Each generated crate SHALL be committed and SHALL be a workspace member, so the workspace's build,
tests and lints cover it without the generator. `make check-generated` SHALL check every
generated file against the hash in its header. When `ULTRASTATE_GENERATOR` names the generator
binary, it SHALL also replay each recorded command once into a temporary folder, with the obligations skipped,
and compare the files of each crate it writes:
- a crate it writes that is not committed SHALL fail the check;
- a committed crate whose header names another SHA-256 of the inputs SHALL fail the check;
- a committed crate with the same inputs and other code lags behind the generator: the check SHALL name the crate
  and the files that differ, and SHALL NOT fail.

Without the binary it SHALL report the regeneration as skipped.

#### Scenario: A model change nobody regenerated for
- **WHEN** `MaxDecree` is changed in `MCSynodCluster.cfg` and the crate is not regenerated
- **THEN** `make check-generated` with the generator fails and names the files that differ

#### Scenario: A comment nobody regenerated for
- **WHEN** only a comment of `SynodPriest.tla` changes and the crate is not regenerated
- **THEN** `make check-generated` with the generator fails and names the crate, whether or not its code differs

#### Scenario: A generator change nobody regenerated for
- **WHEN** the generator writes other code for a committed crate whose inputs did not change
- **THEN** `make check-generated` with the generator passes, and names the crate and the files that lag

#### Scenario: A hand edit in CI
- **WHEN** a committed generated file is edited
- **THEN** `make check-generated` fails without the generator, naming the file
