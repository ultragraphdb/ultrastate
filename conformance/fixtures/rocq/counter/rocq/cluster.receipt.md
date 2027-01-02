# Rocq cluster receipt of `conformance/fixtures/rocq/counter`

The Rocq cluster gate writes this file after verifying the generated Rust cluster against `Spec.v` and `Exec.v`. `ultrastate_receipts check` compares it with the checkout.

## Result

- Search: `covering`
- Crate: `counter_core`
- Instance: `mkConstants 2 2`
- StatesKept: `42`
- StateFiles: `1`
- Successors: `92`
- Sweep: `kept=42, visited=65, expanded=50, controls=42, events=400, steps=115, depth=10`
- Conditions: `Next_covers`

## Properties

- HeardOfFull: `not covered`
- FullIsFull: `covered by FullIsFull_covered`

## Sources

- Core `counter_core`: `cb9c460b6d3d21222ad23a659cecba79e9619283b012e7111523e7e5f2610456`
- Proof `core.txt`: `4f614d01ea187e3555b338b2c29a9fd9c906cd4f61636380c3bcd562c0782cb4`
- Proof `out/Exec.v`: `55c87686ad21c0620d24912f5d31d14115dd1d70960064e9ec3226235477667d`
- Proof `out/Spec.v`: `a751f41d3aa9250bc61ed8dfc2bee5e3a8caf4b971667be05adb77301e09a210`
- Proof `proof.txt`: `38a5377c139ec6f60916626ee5b8253e81f431483ed610b91a342167406c12d7`
- Library `cluster/Compare.v`: `58afb36a9b4bf637eb1c61870711e0f0f7389f0415220ca3cadd9405afdb5a08`
- Library `cluster/Covering.v`: `ac85fafce5f0e3b447f7e559098234d241f5d60cbf012a76d34ccbfc4cd55589`
- Library `cluster/Equal.v`: `abc9ff73c2b66e099251c8091e678f17f1f54b69aaa02c3b1b91b763dbbb49d7`
- Library `cluster/Written.v`: `77875a170ec406d44d07d0ba4c98a85685d94cf26b246825b5995a5306ae4244`
- Library `lib/Cluster.v`: `ee4e0404e010594dc3f901643bdb800d245d8366120afcd21904ca3b1ae210d4`
- Library `lib/Finite.v`: `13cba747edf9e7e46f83ceabe1ef153cfc38b4a9981493360243ce2bb13aa82a`
- Library `lib/Majority.v`: `2476cafef0c68928d5851938034532c4dbd585abd28cf1655a24ff52485a2b4c`
- Library `lib/Ranges.v`: `8eab7e549fab2dcdef987eaea19993aa4f3aae141bdb849ea34b977419ec3462`
- Library `lib/Sequences.v`: `1486105c39287c773c6c5a45cdf18dc27651d2fecd1a21b73c956cad67f13005`
- Library `lib/Tables.v`: `4ef61fb9ede0a9a6467634ebb1bc6060578c526d14cb1e5c9723b2b6147ee40c`
- Library `lib/Tactic.v`: `af0a544b9ed577bd640aaf86daaebb943258080f3cae20ba3bc9890d1b5ae848`
- Library `lib/Update.v`: `bf0e1fb66a49b1b3cef05861e82414e7ac8a39052ebab96bcb98906e289a6f14`
- Library `step/Cover.v`: `80317cf24693ac4e3a5cedcb58b109d435fff7d01242b951c1c7abfec2fed320`
- Library `step/Step.v`: `8eea5c164141ea8a80d09dc380557d202857b56ec9bca6275dbf3980a30f3549`
- Version `rocq`: `9.3.1`
- Axioms `rocq-axioms.txt`: `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`
- Refused errors `conformance/refused/cluster.txt`: `63cd8af42afcdfd6aac7352afef3d64a082bcc0ea341a487cbb404357cc5238d`

Content: bc8f361958c259133d89d7ba9c9aa6883d5535962ec8673ea5875d575a4d2756
