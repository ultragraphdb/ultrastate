## 1. The target, by hand

- [x] 1.1 The shared library from the experiment in `rocq/lib/`; `rocq-version` (`9.3.1`), an empty `rocq-axioms.txt`, the
  rules of translation in `rocq/README.md` (D3, D12)
- [x] 1.2 `raft_transfer` in the layout of D2, from the experiment's text: `RaftTransferInvariant.tla`, `proof.txt`,
  `Spec.v`, conjuncts, tactic, attempts, `Safety.v`; Rocq accepts the theorem as D8 states it
- [x] 1.3 `Exec.v` with its equivalences for `raft_transfer` and for single-decree Paxos, whose nodes hold functions and
  whose events hold sets (D5); the general part in the library; measure how many cases of `Step` and `Next` Rocq
  computes in a minute, and settle the limits

## 2. The generator: the translation

- [ ] 2.1 The crate `ultrastate_rocq`: reading the specification, the invariant and `proof.txt`; the refusal of a construct
  without a rule, with its place
- [ ] 2.2 Types, `InitNode` and `Step` by the rules `raft_transfer` needs, with symbolic constants
- [ ] 2.3 `Init`, `Next` with the history variables, the assumptions and the properties; the single machine
- [ ] 2.4 `Exec.v`

## 3. The generator: the proof

- [x] 3.1 The invariant split into conjuncts, reshaped as D4 says
- [x] 3.2 The tactic with the specification's names; the kinds of events; the two attempts; `Safety.v`
- [x] 3.3 `Facts.v` and `hand/`, and the refusal of a file there that names no lemma
- [x] 3.4 The invariant checked on the small models before anything is written
- [ ] 3.5 `rocq_gen` and `rocq_gen --check`; the output for `raft_transfer` proves what the target proves

## 4. The comparison

- [x] 4.1 Values as Rocq terms; cases of `InitNode`, `Step`, `Init`, the assumptions (D5)
- [x] 4.2 Successors of whole states, and the properties on chosen states
- [x] 4.3 The choice of cases by what is not yet covered, and the refusals of cases that tell nothing
- [x] 4.4 Tests that plant each error of the translation listed in D13 and see the comparison fail

## 5. The record

- [x] 5.1 The three kinds of claims, what each names, the sealing, and when a claim is known (D10)
- [x] 5.2 `check` and `stale` compare Rocq records, with `--library`
- [x] 5.3 Tests: each named thing changed, added or removed; which claims become stale and which do not

## 6. The gate

- [x] 6.1 A job as a process group led by a shell that ends it when the gate's pipe closes; the caps (D11)
- [x] 6.2 Tests with a stand-in for Rocq: each cap, a job that forks, the gate ended by SIGINT and by SIGKILL
- [ ] 6.3 Planning: the version check, shared files compiled once, attempts in order, known claims skipped, `--only`
- [ ] 6.4 Acceptance by `Print Assumptions`, the gate's statements, the record written claim by claim (D8, D9)
- [ ] 6.5 The report and the exit status: 0 proved, 1 not proved, 2 could not run
- [ ] 6.6 `conformance/fixtures/rocq/`, `conformance/refused/rocq.txt` and `gate --self-test`; each case passes a gate
  without its check (D13)

## 7. From end to end

- [ ] 7.1 `raft_transfer` generated, compared and proved by the gate; a second run starts no Rocq
- [ ] 7.2 The rules for sets, majorities, sequences, functions, strings, `CHOOSE`: `raft_reads`, `raft_sessions`,
  `paxos_single`, `paxos_multi` and `vsr` generated and compared; what has no rule is listed in `rocq/README.md`
- [ ] 7.3 Eight lemmas of single-decree Paxos, one for each kind of conjunct, prove from the generated text
- [ ] 7.4 A single machine in the shape of Longshore's deadline table, as a fixture, proved
- [ ] 7.5 A small component specified and proved in Rocq by hand, without TLA+, as a fixture (D14)
- [ ] 7.6 `--root` and `--library`, with a test on a scratch repository; `scripts/other_root.py` knows the new list
- [ ] 7.7 `scripts/rocq-gate.sh`, a make target, and a CI workflow for records that are not current

## 8. Finish

- [ ] 8.1 Documentation: writing the invariant and a lemma by hand, the gate, what a record claims and what it does not, the
  steps in `docs/another_repository.md`
- [ ] 8.2 Mutation testing of the rules, the choice of cases, the skipping, the caps and the acceptance
- [ ] 8.3 `make format && make fix && make build`; `make test` left to CI
