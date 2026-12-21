## 1. The library and the measurement

- [ ] 1.1 The shared library from the experiment in `rocq/lib/`; `rocq-version` (`9.3.1`), an empty `rocq-axioms.txt`, and
  the rules of translation in `rocq/README.md` (D2, D10)
- [ ] 1.2 `raft_transfer`'s `Spec.v` and a first `Exec.v` with its equivalence lemmas, the general part in the library (D2)
- [ ] 1.3 Measure how many cases of `Step` and `Next` Rocq computes in a minute; settle the limits in the design

## 2. The translation check

- [ ] 2.1 `rocq_cases`: types to Rocq terms by the rules, `InitNode` and `Step` cases (D2)
- [ ] 2.2 `Init`, `Next` with the network and the history variables, and the properties on chosen states
- [ ] 2.3 The refusals of cases that tell nothing: arms, actions, properties, conjuncts, one value of a constant
- [ ] 2.4 Tests that plant each error of the translation listed in D11 and see the comparison fail

## 3. The record

- [ ] 3.1 The Rocq record: its named lines, its sealing, and what makes a lemma known (D6)
- [ ] 3.2 `check` and `stale` compare Rocq records, with `--library`; a specification is proved only when all parts are
  current
- [ ] 3.3 Tests: each named thing changed, added or removed; a changed specification reruns the comparison and no lemma

## 4. Capped runs

- [ ] 4.1 A job as a process group led by a shell that ends it when the gate's pipe closes (D8)
- [ ] 4.2 The monitor: memory of all groups by one `ps`, time per job, `--jobs`, `--memory-mb`, `--seconds`, `--build`
- [ ] 4.3 Tests with a stand-in for Rocq: each cap, a job that forks, the gate ended by SIGINT and by SIGKILL

## 5. The gate

- [ ] 5.1 Planning: the version check, the library compiled once, attempts in order, known lemmas skipped, `--only`
- [ ] 5.2 Acceptance by `Print Assumptions`, and the record written after each accepted lemma (D5)
- [ ] 5.3 The gate's statements for `Exec.v` and the theorem, and `spec.txt` (D2, D4)
- [ ] 5.4 The report and the exit status: 0 proved, 1 not proved, 2 could not run
- [ ] 5.5 `conformance/fixtures/rocq/`, `conformance/refused/rocq.txt` and `gate --self-test`; each case passes a gate
  without its check (D11)

## 6. The first specification, other repositories, wiring

- [ ] 6.1 `raft_transfer` proved by the gate: comparison, lemmas, theorem, record; a second run starts no Rocq
- [ ] 6.2 `--root` and `--library`, with a test on a scratch repository; `scripts/other_root.py` knows the new list
- [ ] 6.3 `scripts/rocq-gate.sh`, a make target, and a CI workflow for records that are not current
- [ ] 6.4 Documentation: the gate, what a record claims and what it does not, and the steps in
  `docs/another_repository.md`

## 7. Finish

- [ ] 7.1 Mutation testing of the skipping, the caps, the acceptance and the choice of cases
- [ ] 7.2 `make format && make fix && make build`; `make test` left to CI
