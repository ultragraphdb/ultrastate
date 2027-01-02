# rocq_cluster_gate Specification

## Purpose
Verifies `UltraCluster` covering lemmas, exploration state-comparison files, and explorer read-back via `ultrastate_receipts` (`gate --covering`, `gate --states`, `gate --cluster`), sealing `rocq/cluster.receipt.md` without Python scripts or `ultrastate_rust` dependencies.

## Requirements

### Requirement: Gate-owned covering search verification
`ultrastate_receipts gate --covering <folder> --files <dir>` SHALL verify `UltraCluster` covering lemmas for a
specification folder (`rocq/core.txt`, `Spec.v`/`out/Spec.v`, `Exec.v`/`out/Exec.v`, `rocq/cluster/hand/`, and
`<dir>/covering/`) or a `fixture.txt` folder without writing a receipt and without depending on `ultrastate_rust` or
invoking `rust_gen`. It SHALL print `State`, `Init`, and `Exec.StateXOK` via pinned `rocq`, construct `Covers` and
`StateOK` itself, and compile gate-owned probes before loading generated modules under `Caps` (deriving sibling
`step/` and `cluster/` beside `--library`):
- `Covers` (`reflexivity` tying `Proof.Covers.{Covers, StateOK}` to gate definitions);
- `Covers_refl` and `Covers_trans` (`Order.v`);
- `Next_covers` (`Next.v`);
- `Still` (`Still.v` + `Next.v`, proving `StateXOK sx -> StateOK (den sx)` and decided network via `Message_eqb_ok`
  inside the gate, refusing `still invariant` or a missing `still` line while still checking the other claims);
- `<Property>_covered` (`Covered_<Property>.v`) for every declared `covered` property.

Every probe and `rocq/cluster/hand/<File>.v` override SHALL be closed or rest only on axioms listed in
`rocq-axioms.txt`.

#### Scenario: Covering search proved for still proved and still computed
- **WHEN** `gate --covering` runs on `paxos_single` (`still proved`), `paxos_multi` (`still proved`), or `still-computed` (`still computed`)
- **THEN** Rocq proves `Covers`, `Covers_refl`, `Covers_trans`, `Next_covers`, `Still`, and every declared `<Property>_covered` with no unlisted axioms and exits 0

#### Scenario: still invariant or weakened Still_computed refused
- **WHEN** `core.txt` declares `still invariant <Name>`, omits `still`, or `Still.v` fails to establish `Still`
- **THEN** the gate refuses the `Still` claim (while still trying the other claims) and exits 1

#### Scenario: History reads network or property asks for message
- **WHEN** a covering lemma file contains a history reading `net` or a `covered` property requiring a message in `net`
- **THEN** Rocq rejects the gate-owned `Still`/`Next_covers` or `<Property>_covered` probe and the gate exits 1

### Requirement: Gate-owned exploration state comparison
`ultrastate_receipts gate --states <folder> --files <dir> [--explorer PROG | --cargo PROG]` SHALL verify kept
exploration states in Rocq under `Caps` without writing inside `out/<crate>/` or `--files <dir>`. Unless reading
pre-written `states/` from a `fixture.txt`, it SHALL run `--explorer PROG` or stage a copy of `out/<crate>/` under
`<build>/explorer_src/` (rewriting any validated relative `ultrastate_sweep` `path` resolving to
`<library_parent>/crates/ultrastate_sweep` to its canonical path, and rejecting arbitrary paths) and invoke
`--cargo PROG` (default `cargo`) with `run --release --features explore --target-dir <build>/cargo-target
--manifest-path <staged>/Cargo.toml -- <ws_states_dir> states`, where `<ws_states_dir>` holds a copy of
`<files>/states/Text.v`. Before running Rocq, it SHALL verify that `states/` holds `Text.v`, `Start.v`, exact `States_1.v..States_N.v` matching
`states.txt`, and no extra `.v` file; that summed file lemma counts match `states.txt` and `sweep.txt`; and that
`states.txt` names no `violated` property. It SHALL then compile gate-owned probes checking:
- `Text.v`: `sizes'` equals `core.txt`'s `instance`, `compare'` matches the gate's property list in `proof.txt` order
  (using `Proof.Exec.stillX` when `still computed` and `fun _ => true` otherwise), plus `agree_means`, `inside_ok`, and
  `agree_inside`;
- `Start.v`: `init_agrees`;
- each `States_<k>.v`: `states_agree` with the exact counts read from the file text.

Every probe SHALL rest only on axioms in `rocq-axioms.txt`.

#### Scenario: Valid states folder passes comparison
- **WHEN** `gate --states` runs on a valid `states-paxos_single` fixture
- **THEN** directory hygiene, count sums, and all gate-owned `Text`, `Start`, and `States_<k>` probes pass with zero unlisted axioms

#### Scenario: Tampered state, count mismatch, or missing property refused
- **WHEN** a `States_<k>.v` holds a state outside domains, a non-`Still` state, a wrong property truth, an extra or missing successor, a wrong count, an `Admitted`/axiomatized lemma, or a `Text.v` omitting a property
- **THEN** `gate --states` refuses the file with the specific failing verdict and exits 1

#### Scenario: Missing, extra, or violated states refused before Rocq
- **WHEN** `states/` is missing a `States_<k>.v`, holds an unexpected `.v` file, disagrees with `states.txt`/`sweep.txt` counts, or names a `violated` property
- **THEN** `gate --states` refuses the folder before compiling state files in Rocq

### Requirement: Cluster gate orchestration and external-repo portability
`ultrastate_receipts gate --cluster <folder> --files <dir> [--cargo PROG]` SHALL forbid `--explorer` (always
compiling and running the committed `out/<crate>/` from `<build>/explorer_src/` via `--cargo`, matching `CoreGate`'s
trust model) and SHALL:
1. skip all work when `rocq/cluster.receipt.md` is current;
2. refuse to run while sibling `rocq/core.receipt.md` is not current;
3. run covering verification when `core.txt` declares `search covering`;
4. run state exploration, read-back, and Rocq state comparison in `<build>` (leaving `out/<crate>/` and `--files <dir>` strictly read-only);
5. confirm `states.txt`'s `search` matches `core.txt` and that `conditions Next_covers` and every
   `covered <Property> <Property>_covered` line were proved in step 3;
6. re-snapshot all sealed inputs and sibling `core.receipt.md` currency, writing `rocq/cluster.receipt.md` only if
   unchanged and every claim holds.

All three commands (`--covering`, `--states`, `--cluster`) SHALL support `--root DIR`, `--library DIR` (requiring
sibling `step/` and `cluster/` directories beside `lib/`), `--build DIR`, `--rocq PROG`, `--jobs`, `--memory-mb`, and
`--seconds`, and SHALL operate purely as installable Rust binaries with no Python scripts required for external repos
or CI.

#### Scenario: --explorer refused on gate --cluster
- **WHEN** `gate --cluster` is invoked with `--explorer <prog>`
- **THEN** the CLI refuses the flag with exit code 2 without starting Cargo or Rocq

#### Scenario: Current cluster.receipt.md skips execution
- **WHEN** `gate --cluster` runs on a folder whose `rocq/cluster.receipt.md` is current
- **THEN** no explorer, `cargo`, or `rocq` process starts and the command exits 0

#### Scenario: Stale core.receipt.md blocks cluster verification
- **WHEN** `rocq/core.receipt.md` is missing, edited, or stale
- **THEN** `gate --cluster` refuses to run and writes no `cluster.receipt.md`

#### Scenario: External repo runs full pipeline with Rust binaries alone
- **WHEN** an external checkout installs `rocq_gen`, `rust_gen`, and `ultrastate_receipts` and invokes them with `--root` and `--library`
- **THEN** the checkout seals `rocq.receipt.md`, `core.receipt.md`, and `cluster.receipt.md` without copying any Python or shell scripts from UltraState

### Requirement: Cluster gate self-test and refused-error list
`conformance/refused/cluster.txt` SHALL list every planted cluster, covering, state-comparison, and read-back error
that `ClusterGate` must refuse (3-column tab-separated, sorted alphabetically). Pre-generated self-test fixtures under
`conformance/fixtures/cluster/` SHALL be verified purely in Rust by `ultrastate_receipts gate --covering --self-test`,
`gate --states --self-test`, and `gate --cluster --self-test` (no Python fixture generators or shell test runners).
The self-tests SHALL enforce 1:1 agreement across `conformance/refused/cluster.txt`, fixture folders, and the
compiled `CLUSTER_CASES` table, strip any preexisting `rocq.receipt.md`, `core.receipt.md`, and `cluster.receipt.md`
inside temporary copies, prove clean base fixtures pass, and verify every planted error ends in its exact expected
outcome (including an `unseen-state-read-back` case verified against committed
`conformance/fixtures/rocq/counter/out/counter_core`, built once into `<build>/cargo-target`, asserting Rocq accepts
the tampered `States_1.v` while `counter_core`'s `read` subcommand rejects it—zero Python, zero `rust_gen`).

#### Scenario: All planted cluster errors end as listed
- **WHEN** `gate --covering --self-test`, `gate --states --self-test`, and `gate --cluster --self-test` run
- **THEN** all clean bases pass and every planted error under `conformance/fixtures/cluster/` ends in the exact outcome listed in `conformance/refused/cluster.txt`

#### Scenario: Drift between cluster.txt and fixtures fails self-test
- **WHEN** `conformance/refused/cluster.txt` disagrees with `conformance/fixtures/cluster/` or `CLUSTER_CASES`
- **THEN** the self-test fails and names the mismatched case
