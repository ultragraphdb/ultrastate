## 1. A single state machine

- [x] 1.1 The check crate for a root module without a cluster: the machine's model, its modes and its receipt (D1)
- [x] 1.2 A small machine among the generator's test fixtures, with its check crate built and its modes run in tests

## 2. Production sizes

- [x] 2.1 Integer domains as intervals or lists in `ultrastate_tla`, the examples' output unchanged (D2)
- [x] 2.2 `--unsigned`: one unsigned storage type up to `u64`, computed in `i64`; a negative domain refused (D3)
- [x] 2.3 `--sizes`: the production constants in the printed core; every other use of a resized constant refused (D2)
- [x] 2.4 `--in_place`: `step_in_place` and the generated test that compares it with `step` (D4)
- [x] 2.5 `scripts/same-but-constants.py`, with planted differences that it refuses (D2)

## 3. Another repository

- [x] 3.1 `--manifest=standalone` and `crate.toml` (D5)
- [x] 3.2 `conformance/pins` in `ultrastate_receipts` (D6)
- [x] 3.3 `--root` for `check-generated.py` and `proof-gate.py`, which refuse a root whose lists or pins differ (D6)
- [x] 3.4 A test that generates and checks the machine of 1.2 in a scratch repository outside UltraState's tree

## 4. Finish

- [ ] 4.1 CI's regeneration check: the examples' output unchanged
- [ ] 4.2 `docs/`: how another repository generates, checks and proves a component
- [ ] 4.3 `make format && make fix && make build`; `make test` left to CI
