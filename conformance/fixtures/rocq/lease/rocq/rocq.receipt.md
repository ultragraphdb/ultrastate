# Rocq proof record of `conformance/fixtures/rocq/lease`

The Rocq gate writes this file again after each claim that Rocq accepts. `ultrastate_receipts check` compares it with the checkout.

## Claims

proved: the theorem `safety`, 3 lemmas; the specification is the Rocq text, no TLA+ was compared; the executable form matches `Spec.v`.

The specification is the Rocq text. No TLA+ specification was compared. The theorem rests on `Witness.v` too, which shows that some constants satisfy the assumptions and that a state other than an initial one is reachable.

Rocq accepted each claim closed, or resting on listed axioms alone. A claim rests on the files it names, every file of the shared library, the version of Rocq, the listed axioms and the list of refused errors; the theorem and executable form also on `proof.txt`. It is known while none of them changes.

- Lemma `I_Invariant` by `hand/I_Invariant.v`: Proof `Inv.v`, `Spec.v`
- Lemma `L_Invariant` by `hand/L_Invariant.v`: Proof `Inv.v`, `Spec.v`
- Lemma `P_OneHolder` by `hand/P_OneHolder.v`: Proof `Inv.v`, `Spec.v`
- Theorem `safety` by `Safety.v`: Proof `Inv.v`, `Spec.v`, `Witness.v`, `hand/I_Invariant.v`, `hand/L_Invariant.v`, `hand/P_OneHolder.v`
- Executable by `Exec.v`: Proof `Spec.v`

## Sources

- Proof `Exec.v`: `e6a932b8aed5478b32f733386bd6d36765336596a9f08e479acb16ea3554742b`
- Proof `Inv.v`: `e3576b0e7d78c1b66ea1299db956be06b9f25961fb7759a071b0c72365bcf467`
- Proof `Safety.v`: `49f995dcfa7bc31b3fabb655c2744f5b1f44091c4e80c3a6500c1825c5b59393`
- Proof `Spec.v`: `cb540256ed9340640f7366c32822df1b3dab66c834bbd62bc64c83a6fa1daa82`
- Proof `Witness.v`: `3e0ea87578248c662bc54141833a2d801125e26e3c5be7668955b6dfbfb7aba6`
- Proof `hand/I_Invariant.v`: `0c5a6020b500d5c4ac332568ef06a24aaf2e116c138305db7f28eb568256af4e`
- Proof `hand/L_Invariant.v`: `b7de213546c189300eb02d8ec3cadc338e11de555df0a06d8b4e567e267d3ae3`
- Proof `hand/P_OneHolder.v`: `9fa1de4cfac48353be0e888737e95fab3ddb77114720a075d9bc9d6df0b8ec5e`
- Proof `proof.txt`: `13d789e7564abb887c795375382b9a57f132ab637750df1a00209d8fe8348d7a`
- Library `Cluster.v`: `ee4e0404e010594dc3f901643bdb800d245d8366120afcd21904ca3b1ae210d4`
- Library `Finite.v`: `13cba747edf9e7e46f83ceabe1ef153cfc38b4a9981493360243ce2bb13aa82a`
- Library `Majority.v`: `2476cafef0c68928d5851938034532c4dbd585abd28cf1655a24ff52485a2b4c`
- Library `Ranges.v`: `8eab7e549fab2dcdef987eaea19993aa4f3aae141bdb849ea34b977419ec3462`
- Library `Sequences.v`: `1486105c39287c773c6c5a45cdf18dc27651d2fecd1a21b73c956cad67f13005`
- Library `Tables.v`: `4ef61fb9ede0a9a6467634ebb1bc6060578c526d14cb1e5c9723b2b6147ee40c`
- Library `Tactic.v`: `af0a544b9ed577bd640aaf86daaebb943258080f3cae20ba3bc9890d1b5ae848`
- Library `Update.v`: `bf0e1fb66a49b1b3cef05861e82414e7ac8a39052ebab96bcb98906e289a6f14`
- Version `rocq`: `9.3.1`
- Axioms `rocq-axioms.txt`: `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`
- Refused errors `conformance/refused/rocq.txt`: `cb13227a895974392377d24c9eca0024df9ecb067ebb2f883dbbc4b9202df3e1`

Content: 136c69e7945256d4eb87c11f7c85b058e69a1ab6ca905d93ad5f0e50b271fb1a
