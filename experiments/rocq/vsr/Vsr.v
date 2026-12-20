(* VsrReplica.tla in Rocq, by the rules of the earlier translations
   (R1-R20); no new rule was needed. *)
From Stdlib Require Import ZArith Lia List Bool FinFun Setoid.
Import ListNotations.
Open Scope Z_scope.

Section Spec.
Variable N MaxView MaxLog MaxOp MaxNonce FirstFaulty LastFaulty : Z.
Variable DiskView Buggy : bool.

Definition zr (lo hi : Z) : list Z := map (fun k => lo + Z.of_nat k) (seq 0 (Z.to_nat (hi - lo + 1))).
Definition replicas : list Z := zr 0 (N - 1).
Definition opnums : list Z := zr 0 MaxLog.
Definition len (l : list Z) : Z := Z.of_nat (length l).

Inductive Status := Normal | ViewChange | Recovering.
Definition st_eqb (a b : Status) : bool :=
  match a, b with Normal, Normal | ViewChange, ViewChange | Recovering, Recovering => true | _, _ => false end.
Definition updf {A : Type} (f : Z -> A) (k : Z) (v : A) : Z -> A := fun x => if x =? k then v else f x.

Record Node := mkNode {
  me : Z; nonce : Z; view : Z; status : Status; log : list Z; commit : Z; lastNormal : Z; acked : Z -> Z;
  svcFrom : Z -> bool; dvcFrom : Z -> bool; dvcLog : list Z; dvcNormal : Z; dvcCommit : Z;
  recFrom : Z -> bool; recView : Z; recLog : list Z; recCommit : Z }.

Inductive Message :=
| Prepare (to v op n k : Z) | PrepareOk (to v n i : Z) | Commit (to v k : Z) | StartViewChange (to v i : Z)
| DoViewChange (to v : Z) (l : list Z) (vn k i : Z) | StartView (to v : Z) (l : list Z) (k : Z)
| Recovery (to i x : Z) | RecoveryResponse (to v x : Z) (l : list Z) (k j : Z).

Inductive Event :=
| ClientRequest (op : Z) | Timeout | SendCommit | SendDoViewChange | Crash
| Msg (m : Message).

Definition F : Z := (N - 1) / 2.
Definition Primary (v : Z) : Z := v mod N.
Definition IsPrimary (s : Node) : bool := Primary (view s) =? me s.
Definition Peer (me t : Z) : Z := (me + t) mod N.
Definition Active (s : Node) : bool := negb (st_eqb (status s) Recovering) || Buggy.
Definition card (f : Z -> bool) : Z := Z.of_nat (length (filter f replicas)).
Definition Acked (me : Z) (a : Z -> Z) (ln n : Z) : bool :=
  (n <=? ln) && (F <=? card (fun j => negb (j =? me) && (n <=? a j))).
Definition choose (l : list Z) (P : Z -> bool) : Z := match find P l with Some x => x | None => 0 end.
Definition CommitPoint (me : Z) (a : Z -> Z) (ln : Z) : Z :=
  choose opnums (fun n => Acked me a ln n && forallb (fun x => negb (Acked me a ln x)) (zr (n + 1) MaxLog)).

Record Out := mkOut { node : Node; out : list Message }.
Definition Quiet (s : Node) : Out := mkOut s [].
Definition Send (s : Node) (m : Message) : Out := mkOut s [m].
Definition peers : list Z := zr 1 (N - 1).

(* Settled(s) with the fields a step sets: status, view, log, commit, lastNormal. *)
Definition settled (s : Node) (st : Status) (v : Z) (l : list Z) (c ln : Z) : Node :=
  mkNode (me s) (nonce s) v st l c ln (fun _ => 0) (fun _ => false) (fun _ => false) [] (-1) 0
         (fun _ => false) (-1) [] (-1).
Definition SVCs (me v : Z) : list Message := map (fun t => StartViewChange (Peer me t) v me) peers.
Definition Join (s : Node) (v : Z) (from : Z -> bool) : Out :=
  let t := settled s ViewChange v (log s) (commit s) (lastNormal s) in
  mkOut (mkNode (me t) (nonce t) (view t) (status t) (log t) (commit t) (lastNormal t) (acked t) from
                (dvcFrom t) (dvcLog t) (dvcNormal t) (dvcCommit t) (recFrom t) (recView t) (recLog t) (recCommit t))
        (SVCs (me s) v).
Definition DVC (s : Node) : Message :=
  DoViewChange (Primary (view s)) (view s) (log s) (lastNormal s) (commit s) (me s).
Definition StartViews (me v : Z) (l : list Z) (k : Z) : list Message := map (fun t => StartView (Peer me t) v l k) peers.
Definition with_log_commit (s : Node) (l : list Z) (c : Z) : Node :=
  mkNode (me s) (nonce s) (view s) (status s) l c (lastNormal s) (acked s) (svcFrom s) (dvcFrom s) (dvcLog s)
         (dvcNormal s) (dvcCommit s) (recFrom s) (recView s) (recLog s) (recCommit s).

Definition Step (s : Node) (e : Event) : Out :=
  match e with
  | ClientRequest op =>
      if st_eqb (status s) Normal && IsPrimary s && (len (log s) <? MaxLog)
      then mkOut (with_log_commit s (log s ++ [op]) (commit s))
                 (map (fun t => Prepare (Peer (me s) t) (view s) op (len (log s) + 1) (commit s)) peers)
      else Quiet s
  | Msg (Prepare _ v op n k) =>
      if st_eqb (status s) Normal && (v =? view s) && negb (IsPrimary s) && (n =? len (log s) + 1)
      then Send (with_log_commit s (log s ++ [op]) (Z.max (commit s) (Z.min k n)))
                (PrepareOk (Primary (view s)) (view s) n (me s))
      else Quiet s
  | Msg (PrepareOk _ v n i) =>
      if st_eqb (status s) Normal && (v =? view s) && IsPrimary s && (n <=? len (log s))
      then let a := updf (acked s) i (Z.max (acked s i) n) in
           Quiet (mkNode (me s) (nonce s) (view s) (status s) (log s)
                         (Z.max (commit s) (CommitPoint (me s) a (len (log s)))) (lastNormal s) a (svcFrom s)
                         (dvcFrom s) (dvcLog s) (dvcNormal s) (dvcCommit s) (recFrom s) (recView s) (recLog s) (recCommit s))
      else Quiet s
  | SendCommit =>
      if st_eqb (status s) Normal && IsPrimary s && (commit s =? len (log s))
      then mkOut s (map (fun t => Commit (Peer (me s) t) (view s) (commit s)) peers)
      else Quiet s
  | Msg (Commit _ v k) =>
      if st_eqb (status s) Normal && (v =? view s) && negb (IsPrimary s)
      then Quiet (with_log_commit s (log s) (Z.max (commit s) (Z.min k (len (log s)))))
      else Quiet s
  | Timeout =>
      if Active s && (view s <? MaxView) && (st_eqb (status s) ViewChange || negb (IsPrimary s))
      then Join s (view s + 1) (fun _ => false)
      else Quiet s
  | Msg (StartViewChange _ v i) =>
      if negb (Active s) || (v <? view s) then Quiet s
      else if view s <? v then Join s v (fun x => x =? i)
      else if st_eqb (status s) ViewChange
      then Quiet (mkNode (me s) (nonce s) (view s) (status s) (log s) (commit s) (lastNormal s) (acked s)
                         (fun x => svcFrom s x || (x =? i)) (dvcFrom s) (dvcLog s) (dvcNormal s) (dvcCommit s)
                         (recFrom s) (recView s) (recLog s) (recCommit s))
      else Quiet s
  | SendDoViewChange =>
      if st_eqb (status s) ViewChange && (F <=? card (svcFrom s)) then Send s (DVC s) else Quiet s
  | Msg (DoViewChange _ v l vn k i) =>
      if negb (Active s) || negb (Primary v =? me s) || (v <? view s)
         || ((v =? view s) && (negb (st_eqb (status s) ViewChange) || dvcFrom s i))
      then Quiet s
      else if view s <? v
      then let t := settled s ViewChange v (log s) (commit s) (lastNormal s) in
           mkOut (mkNode (me t) (nonce t) (view t) (status t) (log t) (commit t) (lastNormal t) (acked t) (svcFrom t)
                         (fun x => x =? i) l vn k (recFrom t) (recView t) (recLog t) (recCommit t))
                 (SVCs (me s) v)
      else let from := fun x => dvcFrom s x || (x =? i) in
           let newer := (dvcNormal s <? vn) || ((vn =? dvcNormal s) && (len (dvcLog s) <? len l)) in
           let l' := if newer then l else dvcLog s in
           let vn' := if newer then vn else dvcNormal s in
           let k' := Z.max (dvcCommit s) k in
           if (F + 1 <=? card from) && from (me s)
           then mkOut (settled s Normal (view s) l' k' (view s)) (StartViews (me s) (view s) l' k')
           else Quiet (mkNode (me s) (nonce s) (view s) (status s) (log s) (commit s) (lastNormal s) (acked s)
                              (svcFrom s) from l' vn' k' (recFrom s) (recView s) (recLog s) (recCommit s))
  | Msg (StartView _ v l k) =>
      if Active s && ((view s <? v) || ((v =? view s) && st_eqb (status s) ViewChange))
      then let k' := Z.max (commit s) k in
           let b := settled s Normal v l k' v in
           if k' <? len l then Send b (PrepareOk (Primary v) v (len l) (me s)) else Quiet b
      else Quiet s
  | Crash =>
      if (nonce s <? MaxNonce) && (FirstFaulty <=? me s) && (me s <=? LastFaulty)
      then let t := settled s Recovering (if DiskView then view s else 0) [] 0 0 in
           mkOut (mkNode (me t) (nonce s + 1) (view t) (status t) (log t) (commit t) (lastNormal t) (acked t) (svcFrom t)
                         (dvcFrom t) (dvcLog t) (dvcNormal t) (dvcCommit t) (recFrom t) (recView t) (recLog t) (recCommit t))
                 (map (fun t => Recovery (Peer (me s) t) (me s) (nonce s + 1)) peers)
      else Quiet s
  | Msg (Recovery _ i x) =>
      if st_eqb (status s) Normal
      then Send s (RecoveryResponse i (view s) x (if IsPrimary s then log s else [])
                                    (if IsPrimary s then commit s else -1) (me s))
      else Quiet s
  | Msg (RecoveryResponse _ v x l k j) =>
      if st_eqb (status s) Recovering && (x =? nonce s) && (view s <=? v)
      then let from := fun y => recFrom s y || (y =? j) in
           let later := recView s <? v in
           let fromPrimary := (recView s <=? v) && negb (k =? -1) in
           let w := if later then v else recView s in
           let l' := if fromPrimary then l else if later then [] else recLog s in
           let k' := if fromPrimary then k else if later then -1 else recCommit s in
           if (F + 1 <=? card from) && negb (w =? -1) && negb (k' =? -1)
           then Quiet (settled s Normal w l' k' w)
           else Quiet (mkNode (me s) (nonce s) (view s) (status s) (log s) (commit s) (lastNormal s) (acked s)
                              (svcFrom s) (dvcFrom s) (dvcLog s) (dvcNormal s) (dvcCommit s) from w l' k')
      else Quiet s
  end.
End Spec.
