# Rocq proof record of `conformance/fixtures/rocq/counter`

The Rocq gate writes this file again after each claim that Rocq accepts. `ultrastate_receipts check` compares it with the checkout.

## Claims

proved: the theorem `safety`, 30 lemmas; the translation agrees with the TLA+ specification on 4207 cases.

The specification is written in TLA+, and the Rocq text is its translation. The comparison shows that the two agree on the cases it counts, at the constants of the configurations it names, and claims nothing for other cases.

Rocq accepted each claim closed, or resting on listed axioms alone. A claim rests on the files it names, every file of the shared library, the version of Rocq, the listed axioms and the list of refused errors; the comparison also on the version of `tla-rs`. It is known while none of them changes.

- Comparison of 57 `start`, 4048 `states`, 102 `steps`: Module `Counter.tla`, `CounterCluster.tla`, `CounterInvariant.tla`; Proof `config/One.cfg`, `config/Two.cfg`, `out/Exec.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/TypeOK_full.v`, `out/inv/TypeOK_net.v`, `out/inv/TypeOK_nodes.v`, `proof.txt`
- Lemma `I_FullIsFull_all` by `out/attempt1/I_FullIsFull_all.v`: Proof `out/Crush.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/FullIsFull_all.v`
- Lemma `I_HeardOfFull_all` by `out/attempt1/I_HeardOfFull_all.v`: Proof `out/Crush.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/HeardOfFull_all.v`
- Lemma `I_Inv_2` by `out/attempt1/I_Inv_2.v`: Proof `out/Crush.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/Inv_2.v`
- Lemma `I_Inv_5` by `out/attempt1/I_Inv_5.v`: Proof `out/Crush.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/Inv_5.v`
- Lemma `I_TypeOK_full` by `out/attempt1/I_TypeOK_full.v`: Proof `out/Crush.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/TypeOK_full.v`
- Lemma `I_TypeOK_net` by `out/attempt1/I_TypeOK_net.v`: Proof `out/Crush.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/TypeOK_net.v`
- Lemma `I_TypeOK_nodes` by `out/attempt1/I_TypeOK_nodes.v`: Proof `out/Crush.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/TypeOK_nodes.v`
- Lemma `L_FullIsFull_all_Full` by `out/attempt1/L_FullIsFull_all_Full.v`: Proof `out/Crush.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/FullIsFull_all.v`, `out/inv/TypeOK_full.v`, `out/inv/TypeOK_net.v`, `out/inv/TypeOK_nodes.v`
- Lemma `L_FullIsFull_all_Tell` by `out/attempt1/L_FullIsFull_all_Tell.v`: Proof `out/Crush.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/FullIsFull_all.v`, `out/inv/TypeOK_full.v`, `out/inv/TypeOK_net.v`, `out/inv/TypeOK_nodes.v`
- Lemma `L_FullIsFull_all_Tick` by `out/attempt1/L_FullIsFull_all_Tick.v`: Proof `out/Crush.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/FullIsFull_all.v`, `out/inv/TypeOK_full.v`, `out/inv/TypeOK_net.v`, `out/inv/TypeOK_nodes.v`
- Lemma `L_HeardOfFull_all_Full` by `out/attempt2/L_HeardOfFull_all_Full.v`: Proof `out/Crush.v`, `out/Inv.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/FullIsFull_all.v`, `out/inv/HeardOfFull_all.v`, `out/inv/Inv_2.v`, `out/inv/Inv_5.v`, `out/inv/TypeOK_full.v`, `out/inv/TypeOK_net.v`, `out/inv/TypeOK_nodes.v`
- Lemma `L_HeardOfFull_all_Tell` by `out/attempt1/L_HeardOfFull_all_Tell.v`: Proof `out/Crush.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/HeardOfFull_all.v`, `out/inv/TypeOK_full.v`, `out/inv/TypeOK_net.v`, `out/inv/TypeOK_nodes.v`
- Lemma `L_HeardOfFull_all_Tick` by `hand/L_HeardOfFull_all_Tick.v`: Proof `out/Inv.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/FullIsFull_all.v`, `out/inv/HeardOfFull_all.v`, `out/inv/Inv_2.v`, `out/inv/Inv_5.v`, `out/inv/TypeOK_full.v`, `out/inv/TypeOK_net.v`, `out/inv/TypeOK_nodes.v`
- Lemma `L_Inv_2_Full` by `out/attempt1/L_Inv_2_Full.v`: Proof `out/Crush.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/Inv_2.v`, `out/inv/TypeOK_full.v`, `out/inv/TypeOK_net.v`, `out/inv/TypeOK_nodes.v`
- Lemma `L_Inv_2_Tell` by `out/attempt1/L_Inv_2_Tell.v`: Proof `out/Crush.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/Inv_2.v`, `out/inv/TypeOK_full.v`, `out/inv/TypeOK_net.v`, `out/inv/TypeOK_nodes.v`
- Lemma `L_Inv_2_Tick` by `out/attempt1/L_Inv_2_Tick.v`: Proof `out/Crush.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/Inv_2.v`, `out/inv/TypeOK_full.v`, `out/inv/TypeOK_net.v`, `out/inv/TypeOK_nodes.v`
- Lemma `L_Inv_5_Full` by `out/attempt1/L_Inv_5_Full.v`: Proof `out/Crush.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/Inv_5.v`, `out/inv/TypeOK_full.v`, `out/inv/TypeOK_net.v`, `out/inv/TypeOK_nodes.v`
- Lemma `L_Inv_5_Tell` by `out/attempt2/L_Inv_5_Tell.v`: Proof `out/Crush.v`, `out/Inv.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/FullIsFull_all.v`, `out/inv/HeardOfFull_all.v`, `out/inv/Inv_2.v`, `out/inv/Inv_5.v`, `out/inv/TypeOK_full.v`, `out/inv/TypeOK_net.v`, `out/inv/TypeOK_nodes.v`
- Lemma `L_Inv_5_Tick` by `out/attempt1/L_Inv_5_Tick.v`: Proof `out/Crush.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/Inv_5.v`, `out/inv/TypeOK_full.v`, `out/inv/TypeOK_net.v`, `out/inv/TypeOK_nodes.v`
- Lemma `L_TypeOK_full_Full` by `out/attempt1/L_TypeOK_full_Full.v`: Proof `out/Crush.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/TypeOK_full.v`, `out/inv/TypeOK_net.v`, `out/inv/TypeOK_nodes.v`
- Lemma `L_TypeOK_full_Tell` by `out/attempt1/L_TypeOK_full_Tell.v`: Proof `out/Crush.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/TypeOK_full.v`, `out/inv/TypeOK_net.v`, `out/inv/TypeOK_nodes.v`
- Lemma `L_TypeOK_full_Tick` by `out/attempt1/L_TypeOK_full_Tick.v`: Proof `out/Crush.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/TypeOK_full.v`, `out/inv/TypeOK_net.v`, `out/inv/TypeOK_nodes.v`
- Lemma `L_TypeOK_net_Full` by `out/attempt1/L_TypeOK_net_Full.v`: Proof `out/Crush.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/TypeOK_full.v`, `out/inv/TypeOK_net.v`, `out/inv/TypeOK_nodes.v`
- Lemma `L_TypeOK_net_Tell` by `out/attempt1/L_TypeOK_net_Tell.v`: Proof `out/Crush.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/TypeOK_full.v`, `out/inv/TypeOK_net.v`, `out/inv/TypeOK_nodes.v`
- Lemma `L_TypeOK_net_Tick` by `out/attempt1/L_TypeOK_net_Tick.v`: Proof `out/Crush.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/TypeOK_full.v`, `out/inv/TypeOK_net.v`, `out/inv/TypeOK_nodes.v`
- Lemma `L_TypeOK_nodes_Full` by `out/attempt1/L_TypeOK_nodes_Full.v`: Proof `out/Crush.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/TypeOK_full.v`, `out/inv/TypeOK_net.v`, `out/inv/TypeOK_nodes.v`
- Lemma `L_TypeOK_nodes_Tell` by `out/attempt1/L_TypeOK_nodes_Tell.v`: Proof `out/Crush.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/TypeOK_full.v`, `out/inv/TypeOK_net.v`, `out/inv/TypeOK_nodes.v`
- Lemma `L_TypeOK_nodes_Tick` by `out/attempt1/L_TypeOK_nodes_Tick.v`: Proof `out/Crush.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/TypeOK_full.v`, `out/inv/TypeOK_net.v`, `out/inv/TypeOK_nodes.v`
- Lemma `P_FullIsFull` by `out/attempt1/P_FullIsFull.v`: Proof `out/Crush.v`, `out/Inv.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/FullIsFull_all.v`, `out/inv/HeardOfFull_all.v`, `out/inv/Inv_2.v`, `out/inv/Inv_5.v`, `out/inv/TypeOK_full.v`, `out/inv/TypeOK_net.v`, `out/inv/TypeOK_nodes.v`
- Lemma `P_HeardOfFull` by `out/attempt1/P_HeardOfFull.v`: Proof `out/Crush.v`, `out/Inv.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/FullIsFull_all.v`, `out/inv/HeardOfFull_all.v`, `out/inv/Inv_2.v`, `out/inv/Inv_5.v`, `out/inv/TypeOK_full.v`, `out/inv/TypeOK_net.v`, `out/inv/TypeOK_nodes.v`
- Theorem `safety` by `out/Safety.v`: Proof `hand/L_HeardOfFull_all_Tick.v`, `out/Crush.v`, `out/Inv.v`, `out/Spec.v`, `out/Terms.v`, `out/attempt1/I_FullIsFull_all.v`, `out/attempt1/I_HeardOfFull_all.v`, `out/attempt1/I_Inv_2.v`, `out/attempt1/I_Inv_5.v`, `out/attempt1/I_TypeOK_full.v`, `out/attempt1/I_TypeOK_net.v`, `out/attempt1/I_TypeOK_nodes.v`, `out/attempt1/L_FullIsFull_all_Full.v`, `out/attempt1/L_FullIsFull_all_Tell.v`, `out/attempt1/L_FullIsFull_all_Tick.v`, `out/attempt1/L_HeardOfFull_all_Tell.v`, `out/attempt1/L_Inv_2_Full.v`, `out/attempt1/L_Inv_2_Tell.v`, `out/attempt1/L_Inv_2_Tick.v`, `out/attempt1/L_Inv_5_Full.v`, `out/attempt1/L_Inv_5_Tick.v`, `out/attempt1/L_TypeOK_full_Full.v`, `out/attempt1/L_TypeOK_full_Tell.v`, `out/attempt1/L_TypeOK_full_Tick.v`, `out/attempt1/L_TypeOK_net_Full.v`, `out/attempt1/L_TypeOK_net_Tell.v`, `out/attempt1/L_TypeOK_net_Tick.v`, `out/attempt1/L_TypeOK_nodes_Full.v`, `out/attempt1/L_TypeOK_nodes_Tell.v`, `out/attempt1/L_TypeOK_nodes_Tick.v`, `out/attempt1/P_FullIsFull.v`, `out/attempt1/P_HeardOfFull.v`, `out/attempt2/L_HeardOfFull_all_Full.v`, `out/attempt2/L_Inv_5_Tell.v`, `out/inv/FullIsFull_all.v`, `out/inv/HeardOfFull_all.v`, `out/inv/Inv_2.v`, `out/inv/Inv_5.v`, `out/inv/TypeOK_full.v`, `out/inv/TypeOK_net.v`, `out/inv/TypeOK_nodes.v`

## Sources

- Module `Counter.tla`: `1b2420ff88c355dfb231b020d135cbac2ecb2362aa8280683d6fff6a075264cf`
- Module `CounterCluster.tla`: `3d854de15a4f0054c25122ebc53fc7a931d2ac9bd42296aeceee046d585e2fb5`
- Module `CounterInvariant.tla`: `e7df589abc17571800ccf62f92881dd3ccdba37197ee28cd2d1c437739d2b323`
- Proof `config/One.cfg`: `1b7c86bb2437d890c7a278fe45f6a16c9013d349282dd3ebca54ed13640000a5`
- Proof `config/Two.cfg`: `305bd9f72596bd0f2e4a1de6642622bfdaeed9fc4873cf79ae4f7a7d3c5f2702`
- Proof `hand/L_HeardOfFull_all_Tick.v`: `6eba17c9821d775e3e81cad28b06cdc1007daac0cd08508048d3146a78644354`
- Proof `out/Crush.v`: `50cc95910900547f1caf89a9f04f49c7d1aabcd4a59eb066b48ca56e6ae792e2`
- Proof `out/Exec.v`: `55c87686ad21c0620d24912f5d31d14115dd1d70960064e9ec3226235477667d`
- Proof `out/Inv.v`: `2cd9e8ba15a60e3d9cacd1a5c6f820230ff9e4d792a79a39d1accee8c5202e40`
- Proof `out/Safety.v`: `9a33bb6c5d370f33fac9817c7ec2d3372b890fc9b1d107f9bbd1db8da260f5e2`
- Proof `out/Spec.v`: `a751f41d3aa9250bc61ed8dfc2bee5e3a8caf4b971667be05adb77301e09a210`
- Proof `out/Terms.v`: `a7143127d8ce8a4a9903f4dedec03bf3124645e4dc097f122c7e562d0f45780d`
- Proof `out/attempt1/I_FullIsFull_all.v`: `a91e8115d33754364e5f50ca9103a05ed82c0766c1e4400b460eebfac94f49d0`
- Proof `out/attempt1/I_HeardOfFull_all.v`: `29c8a4bc2dc32d4cfd7e5460310a2be3870d3a2e1d9066d46c34042671d786c8`
- Proof `out/attempt1/I_Inv_2.v`: `816466b6b8921bf2f0d4b50fa0f751bbf52d14ff958abf3a8f4065023a8ce282`
- Proof `out/attempt1/I_Inv_5.v`: `6514a10fcae2dd8335a77da05164f775509838cfae70d1b461b85f8d04ab7645`
- Proof `out/attempt1/I_TypeOK_full.v`: `17df3991cd877aba3c83adce1e7e105c1d6345eab42b6f3d52d65b4b3ce5562d`
- Proof `out/attempt1/I_TypeOK_net.v`: `841c13110b6a961f4a4b1dc32a8cad086fd883b067fd6817ed87490429a386e0`
- Proof `out/attempt1/I_TypeOK_nodes.v`: `53e31771ab4d8be166e51b04382daa36a7780b5c4191194670cb674929f07009`
- Proof `out/attempt1/L_FullIsFull_all_Full.v`: `c77dea7b5e222e8d74bda25bda58eb05ea1285526563b6a80bb82a5bec5399d4`
- Proof `out/attempt1/L_FullIsFull_all_Tell.v`: `5d06bd721e49576ea55c71a2d55d9521632382c1f6927450a47453fd3ac2e13b`
- Proof `out/attempt1/L_FullIsFull_all_Tick.v`: `d07dfca3054d2a7f77226bacc4dc0420706585a622cd112148ce753f8835e5ec`
- Proof `out/attempt1/L_HeardOfFull_all_Tell.v`: `344fb5c5e9eb03227ff697e0d6cf5f5ba7d13c0d271b248eb694f14f5bb215c9`
- Proof `out/attempt1/L_Inv_2_Full.v`: `3776be32b34123fe18ade9b582277fdb686d76dbb8dc95b840c3d73de032cc32`
- Proof `out/attempt1/L_Inv_2_Tell.v`: `81d3b2186dba9ef131119336e73bc4240d97175ed4d405f8c0163533e7011707`
- Proof `out/attempt1/L_Inv_2_Tick.v`: `2079d6b3ff8699423dfae13b564f62205ad6ad465e44e0a7f21178257e4239ce`
- Proof `out/attempt1/L_Inv_5_Full.v`: `ca052217b290124689e4c8e869e1f1837c608fe3066b638ee8d98143cc8c6596`
- Proof `out/attempt1/L_Inv_5_Tick.v`: `900348e796877af34d278158945e56124b348eedf41e99ae70b9b86b94def0a7`
- Proof `out/attempt1/L_TypeOK_full_Full.v`: `2e97c6088059230b0ddf1c556e72152e686bb715100c39df39d446e3142c389e`
- Proof `out/attempt1/L_TypeOK_full_Tell.v`: `b60f3165709d890222853ac452d29b00a0ccd832c480ce8ac9acca91ad42fa90`
- Proof `out/attempt1/L_TypeOK_full_Tick.v`: `df30fbc60b263f321fec2616444a3eed9a3eeb02ff757151da1f1ea30e3bcc67`
- Proof `out/attempt1/L_TypeOK_net_Full.v`: `a5f82e757604deb60a03c4161888362289d6167f12454e9fb08de2973ad9547b`
- Proof `out/attempt1/L_TypeOK_net_Tell.v`: `eaeaad00ddb814025292b8bc8accddef3f93b5639d1ad4f206488546b007847f`
- Proof `out/attempt1/L_TypeOK_net_Tick.v`: `5f409944a4ae2f58a8cd26b2b12eae2335bb53126456d5d6770d1e466e39f704`
- Proof `out/attempt1/L_TypeOK_nodes_Full.v`: `da203bf038f35b0156249ccf8b687df6e5a3292c7774a55e355317e25494d6c7`
- Proof `out/attempt1/L_TypeOK_nodes_Tell.v`: `adcbdeb95f6784c1ed1e668dc3c4c360b0c256218ea4bc3b5925d4e630839d8b`
- Proof `out/attempt1/L_TypeOK_nodes_Tick.v`: `ed6287880a3d5af67137ca74649d8a3e541eeb3d603f367e41e43b1a81e5632a`
- Proof `out/attempt1/P_FullIsFull.v`: `3bc267db633bb16646d76764fe46ab272151e831b1c4ee35d92c436217ca2701`
- Proof `out/attempt1/P_HeardOfFull.v`: `f8e88c7d592ef93e834b29dbea4ebfdd4abe56fb4e246a69b95f58a98b8ce57a`
- Proof `out/attempt2/L_HeardOfFull_all_Full.v`: `3cc845b50749ab2be5f3f54e28f3aad4a7468f1526a4400dad6d9ffb5dfd5696`
- Proof `out/attempt2/L_Inv_5_Tell.v`: `a2c04820931f82025aa44ed40490e5650bca31bb54c1fc10e5e0539b47c5554f`
- Proof `out/inv/FullIsFull_all.v`: `6d7bd229e7f8bf7e55cd52e466ee12879fcd1b779b527d17c075fe2aebf5ae0b`
- Proof `out/inv/HeardOfFull_all.v`: `c08c9547d195ecb30fc4824fd540488a75f16f6e6cc0398e31a050cee5467a60`
- Proof `out/inv/Inv_2.v`: `3dfb6cac89e78ec5e700d552588511037c1f54ff1683b35240abf84b1bc55a27`
- Proof `out/inv/Inv_5.v`: `b65da84466bd0fced06d4843ee1ac4742bce98f0d1e10de4be8a65803a0a1f62`
- Proof `out/inv/TypeOK_full.v`: `3afcd1e40db9279e05ad5c01e7152b02cc277b24611388b5713f208f3d5d7b24`
- Proof `out/inv/TypeOK_net.v`: `a471b8e8bae78f8fd3b89c7f64da28d688604624d56e975eff2386868d595280`
- Proof `out/inv/TypeOK_nodes.v`: `5b104a88486f2bcd0d643a83ec0b9dfebce590c7921220ddb3fe8d1bba0dd9b5`
- Proof `proof.txt`: `38a5377c139ec6f60916626ee5b8253e81f431483ed610b91a342167406c12d7`
- Library `Cluster.v`: `ee4e0404e010594dc3f901643bdb800d245d8366120afcd21904ca3b1ae210d4`
- Library `Finite.v`: `13cba747edf9e7e46f83ceabe1ef153cfc38b4a9981493360243ce2bb13aa82a`
- Library `Majority.v`: `2476cafef0c68928d5851938034532c4dbd585abd28cf1655a24ff52485a2b4c`
- Library `Ranges.v`: `8eab7e549fab2dcdef987eaea19993aa4f3aae141bdb849ea34b977419ec3462`
- Library `Sequences.v`: `1486105c39287c773c6c5a45cdf18dc27651d2fecd1a21b73c956cad67f13005`
- Library `Tables.v`: `4ef61fb9ede0a9a6467634ebb1bc6060578c526d14cb1e5c9723b2b6147ee40c`
- Library `Tactic.v`: `af0a544b9ed577bd640aaf86daaebb943258080f3cae20ba3bc9890d1b5ae848`
- Library `Update.v`: `bf0e1fb66a49b1b3cef05861e82414e7ac8a39052ebab96bcb98906e289a6f14`
- Version `rocq`: `9.3.1`
- Version `tla-rs`: `f1f6c668965d044d0e055e080f4ce932b3903b46`
- Axioms `rocq-axioms.txt`: `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`
- Refused errors `conformance/refused/rocq.txt`: `cb13227a895974392377d24c9eca0024df9ecb067ebb2f883dbbc4b9202df3e1`

Content: 17cd6c97fb03e5931d6ba45cbb82c8feb780a2b638426b6f3f73934630f2d32d
