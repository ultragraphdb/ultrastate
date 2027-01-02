# Rocq core receipt of `conformance/fixtures/rocq/counter`

The Rocq core gate writes this file after verifying the generated Rust core against `Spec.v`. `ultrastate_receipts check` compares it with the checkout.

## Result

- Crate: `counter_core`
- Instance: `mkConstants 2 2`
- Cases: `965`
- Lemmas: `18`

## Sources

- Core `counter_core`: `cb9c460b6d3d21222ad23a659cecba79e9619283b012e7111523e7e5f2610456`
- Proof `core.txt`: `4f614d01ea187e3555b338b2c29a9fd9c906cd4f61636380c3bcd562c0782cb4`
- Proof `out/Spec.v`: `a751f41d3aa9250bc61ed8dfc2bee5e3a8caf4b971667be05adb77301e09a210`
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
- Refused errors `conformance/refused/rust.txt`: `27d940ce2c6b8a03673bdf57245ff487c4ce04f0e4039435432d23bd7a7ae53c`

Content: 8887365554d3e98313c56b2fb80fb61596f0090a7d1d2cfd64132f927e1063c6
