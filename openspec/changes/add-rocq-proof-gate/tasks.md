## 1. Prerequisites and the Rocq record

- [ ] 1.0 `add-receipt-binary` is archived (the record format, hashes and comparison)
- [ ] 1.1 The shared Rocq library is extracted from `experiments/rocq/lib/` and has its place in the repository
- [ ] 1.2 The Rocq record: one line per lemma file, one per shared library file, the Rocq version, the refused proofs
  list, sealed
- [ ] 1.3 `rocq-known FILE --library DIR` and `rocq-record FILE`, dropping lines of lemma files that no longer exist
- [ ] 1.4 Tests: an unchanged lemma known, a changed tactic makes every lemma new, a changed, added or removed library
  file makes every lemma new, another Rocq version, a stricter proofs list, nothing recorded for a failed or capped
  compile
- [ ] 1.5 `rocq-version` at the root (`9.3.1`) and an empty `rocq-axioms.txt`

## 2. Planning and skipping

- [ ] 2.1 Find the lemmas of a proof folder and their attempts in `attempt<n>` order
- [ ] 2.2 Hash the library once per run; skip each lemma with a current recorded attempt
- [ ] 2.3 `--only FILE…` restricts a run to named lemmas
- [ ] 2.4 Tests: nothing changed starts no Rocq; one changed lemma runs alone; a library change runs all; a recorded
      later attempt skips the earlier one

## 3. Capped runs

- [ ] 3.1 Run `rocq compile` in its own process group, output into the build folder, library compiled first
- [ ] 3.2 The monitor: memory of each group by one `ps` sample for all groups, time per job, kill of the group
- [ ] 3.3 Kill every running group on SIGINT and SIGTERM
- [ ] 3.4 `--jobs`, `--memory-mb`, `--seconds`, `--build`
- [ ] 3.5 Tests with a stand-in command for Rocq: memory cap, time cap, a child that forks, interruption leaves nothing

## 4. Acceptance and recording

- [ ] 4.1 The assumption probe: `Print Assumptions <lemma>`, closed or only listed axioms
- [ ] 4.2 Record after each accepted lemma; drop lines of vanished files at the end
- [ ] 4.3 The version check against `rocq-version`, exit 2 on mismatch
- [ ] 4.4 The report and the exit status (0, 1, 2)
- [ ] 4.5 Tests: Admitted is `open`; an axiom outside the list is `open`; a listed axiom is accepted; refused and capped
      lemmas leave the record unchanged

## 5. Planted errors

- [ ] 5.1 Fixtures in `conformance/fixtures/rocq/`: a false lemma, an `Admitted` lemma, an `Axiom`, a memory cap, a time
      cap
- [ ] 5.2 Their lines in `conformance/refused/proofs.txt`; `gate --self-test`
- [ ] 5.3 Plant each error against a weakened gate and see the self-test fail (CLAUDE.md, closing a hole in a check)

## 6. External repositories and wiring

- [ ] 6.1 `--root` and `--library`; a test that a run on another root writes only there and in the build folder
- [ ] 6.2 `scripts/rocq-gate.sh` and a make target; a CI workflow on proof folders whose record is not current
- [ ] 6.3 Docs: running the gate in UltraState and from a pinned install in another repository

## 7. Migration and verification

- [ ] 7.1 Copy the experiment's single-decree Paxos lemmas into `examples/paxos/paxos_single/proof/rocq/attempt1|2/` and
      compare the gate's outcomes with the experiment's driver; a second run skips every lemma
- [ ] 7.2 Coverage of the gate near 100%; `scripts/mutants.sh` on the skipping, the caps and the acceptance
- [ ] 7.3 `make format && make fix && make build`; `make test` left to CI
