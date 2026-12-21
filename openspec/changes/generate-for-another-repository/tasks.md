## 1. A single state machine

- [ ] 1.1 The check crate for a root module without a cluster: the machine's model, its modes and its receipt (D1)
- [ ] 1.2 A small machine among the generator's test fixtures, with its check crate built and its modes run in tests

## 2. Production sizes

- [ ] 2.1 `--unsigned`: storage in the narrowest unsigned type for domains that start at 0, up to `u64` (D3)
- [ ] 2.2 `--in_place`: `step_in_place` and the generated test that compares it with `step` (D4)
- [ ] 2.3 `same-but-constants`: generate from `Model.cfg` and `Production.cfg`, and refuse any difference outside the
  constants and the types they size (D2)

## 3. Another repository

- [ ] 3.1 `--manifest=standalone` and `crate.toml` (D5)
- [ ] 3.2 `--root` for `check-generated.py` and `proof-gate.py` (D6); `check-receipts.py` and the records the gate
  writes take the `--root` of the binary `ultrastate_receipts` (change `add-receipt-binary`)
- [ ] 3.3 A test that generates, checks and proves the fixture of 1.2 in a scratch repository outside UltraState's tree

## 4. Finish

- [ ] 4.1 CI's regeneration check: the examples' output unchanged
- [ ] 4.2 `docs/`: how another repository generates, checks and proves a component
- [ ] 4.3 `make format && make fix && make build`; `make test` left to CI
