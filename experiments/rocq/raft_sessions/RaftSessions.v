(* RaftSessions.tla and RaftSessionsCluster.tla in Rocq, by the rules of
   RaftTransfer.v and RaftReads.v and two more:
   R15 [Client -> 0..MaxSerial] as a field -> Z -> Z; [t EXCEPT ![c] = v] ->
       fun x => if x =? c then v else t x
   R16 a sequence variable -> a list; Len -> length; Append -> ++ [_];
       a[i] (1-based) -> nth_error a (i - 1) *)
From Stdlib Require Import ZArith Lia List Bool FinFun Setoid.
Import ListNotations.
Open Scope Z_scope.

Section Spec.
Variable N MaxClient MaxSerial MaxIndex : Z.
Variable Buggy : bool.

Definition Server (x : Z) : Prop := 0 <= x <= N - 1.
Definition Client (x : Z) : Prop := 0 <= x <= MaxClient.
Definition Index (x : Z) : Prop := 0 <= x <= MaxIndex.
Definition Serial (x : Z) : Prop := 1 <= x <= MaxSerial.
Definition TableOK (t : Z -> Z) : Prop := forall c, Client c -> 0 <= t c <= MaxSerial.

Record Node := mkNode { me : Z; pos : Z; last : Z -> Z; run : bool }.
Definition NodeOK (s : Node) : Prop := Server (me s) /\ Index (pos s) /\ TableOK (last s).

Inductive Message := Snapshot (to a : Z) (l : Z -> Z).
Definition to_of (m : Message) : Z := match m with Snapshot t _ _ => t end.
Definition MessageOK (m : Message) : Prop :=
  match m with Snapshot t a l => Server t /\ Index a /\ TableOK l end.

Inductive Event := Apply (c sr : Z) | Ship (to : Z) | Restart | ESnapshot (to a : Z) (l : Z -> Z).
Definition of_message (m : Message) : Event := match m with Snapshot t a l => ESnapshot t a l end.
Definition LocalEventOK (e : Event) : Prop :=
  match e with Apply c sr => Client c /\ Serial sr | Ship t => Server t | Restart => True | _ => False end.

Definition InitNode (p : Z) : Node := mkNode p 0 (fun _ => 0) false.
Record Out := mkOut { node : Node; out : list Message }.
Definition Quiet (s : Node) : Out := mkOut s [].
Definition Send (s : Node) (m : Message) : Out := mkOut s [m].

Definition Step (s : Node) (e : Event) : Out :=
  match e with
  | Apply c sr =>
      if pos s =? MaxIndex then Quiet s
      else if last s c <? sr
      then Quiet (mkNode (me s) (pos s + 1) (fun x => if x =? c then sr else last s x) true)
      else Quiet (mkNode (me s) (pos s + 1) (last s) false)
  | Ship t => Send s (Snapshot t (pos s) (last s))
  | ESnapshot _ a l =>
      if pos s <? a then Quiet (mkNode (me s) a (if Buggy then last s else l) false) else Quiet s
  | Restart => Quiet (InitNode (me s))
  end.

Record State := mkState {
  nodes : Z -> Node; net : Message -> Prop; log : list (Z * Z);
  ran : Z -> Prop; skipped : Z -> Prop; agreed : Prop }.

Definition upd (f : Z -> Node) (p : Z) (v : Node) (q : Z) : Node := if q =? p then v else f q.
Definition len (a : list (Z * Z)) : Z := Z.of_nat (length a).
Definition entry (a : list (Z * Z)) (i : Z) : option (Z * Z) := if i <? 1 then None else nth_error a (Z.to_nat (i - 1)).

Definition TypeOK (st : State) : Prop :=
  (forall p, Server p -> NodeOK (nodes st p)) /\ (forall m, net st m -> MessageOK m) /\
  (len (log st) <= MaxIndex /\ forall c sr, In (c, sr) (log st) -> Client c /\ Serial sr) /\
  (forall i, ran st i -> 1 <= i <= MaxIndex) /\ (forall i, skipped st i -> 1 <= i <= MaxIndex).

Definition Init (st : State) : Prop :=
  (forall p, Server p -> nodes st p = InitNode p) /\ (forall m, ~ net st m) /\ log st = [] /\
  (forall i, ~ ran st i) /\ (forall i, ~ skipped st i) /\ agreed st.

Definition Take (p : Z) (e : Event) (st st' : State) : Prop :=
  let s := nodes st p in
  let r := Step s e in
  (node r <> s \/ ~ (forall m, In m (out r) -> net st m)) /\
  (forall q, nodes st' q = upd (nodes st) p (node r) q) /\
  (forall m, net st' m <-> net st m \/ In m (out r)) /\
  log st' = (match e with
             | Apply c sr => if (pos s =? len (log st)) && (len (log st) <? MaxIndex)
                             then log st ++ [(c, sr)] else log st
             | _ => log st end) /\
  (forall i, ran st' i <-> if (pos s <? pos (node r)) && run (node r) then ran st i \/ i = pos (node r) else ran st i) /\
  (forall i, skipped st' i <->
     match e with
     | Apply _ _ => if (pos s <? pos (node r)) && negb (run (node r)) then skipped st i \/ i = pos (node r) else skipped st i
     | _ => skipped st i end) /\
  (agreed st' <->
     match e with
     | Apply c sr => agreed st /\ (pos s < len (log st) -> entry (log st) (pos s + 1) = Some (c, sr))
     | _ => agreed st end).

Definition Next (st st' : State) : Prop :=
  exists p, Server p /\
    ((exists e, LocalEventOK e /\ Take p e st st') \/
     (exists m, net st m /\ to_of m = p /\ Take p (of_message m) st st')).

Definition RunsOnce (st : State) : Prop :=
  agreed st -> forall i j, ran st i -> ran st j -> entry (log st) i = entry (log st) j -> i = j.
Definition SameEffect (st : State) : Prop := agreed st -> forall i, ~ (ran st i /\ skipped st i).
Definition NothingLost (st : State) : Prop :=
  agreed st -> forall i, skipped st i -> exists j c sr c' sr', ran st j /\ j < i /\
    entry (log st) j = Some (c, sr) /\ entry (log st) i = Some (c', sr') /\ c = c' /\ sr >= sr'.


(* The library for append-only sequences, written once for the construct. *)
Lemma len_app : forall a x, len (a ++ [x]) = len a + 1.
Proof. intros. unfold len. rewrite length_app. simpl. lia. Qed.
Lemma entry_range : forall a i v, entry a i = Some v -> 1 <= i <= len a.
Proof.
  intros a i v H. unfold entry, len in *. destruct (i <? 1) eqn:E; [discriminate|].
  apply Z.ltb_ge in E. pose proof (nth_error_Some a (Z.to_nat (i - 1))) as Hs. rewrite H in Hs.
  assert (Z.to_nat (i - 1) < length a)%nat by (apply Hs; discriminate). lia.
Qed.
Lemma entry_app_old : forall a x i, i <= len a -> entry (a ++ [x]) i = entry a i.
Proof.
  intros. unfold entry, len in *. destruct (i <? 1) eqn:E; [reflexivity|].
  apply Z.ltb_ge in E. apply nth_error_app1. lia.
Qed.
Lemma entry_app_new : forall a x, entry (a ++ [x]) (len a + 1) = Some x.
Proof.
  intros. unfold entry, len. destruct (Z.of_nat (length a) + 1 <? 1) eqn:E; [apply Z.ltb_lt in E; lia|].
  replace (Z.to_nat (Z.of_nat (length a) + 1 - 1)) with (length a) by lia.
  rewrite nth_error_app2 by lia. rewrite Nat.sub_diag. reflexivity.
Qed.
Lemma entry_app_none : forall a x i, len a + 1 < i -> entry (a ++ [x]) i = None.
Proof.
  intros. unfold entry, len in *. destruct (i <? 1) eqn:E; [reflexivity|].
  apply nth_error_None. rewrite length_app. simpl. lia.
Qed.
Lemma entry_nil : forall i, entry [] i = None.
Proof. intros. unfold entry. destruct (i <? 1); [reflexivity|]. destruct (Z.to_nat (i - 1)); reflexivity. Qed.


Inductive Reachable : State -> Prop :=
| RInit st : Init st -> Reachable st
| RNext st st' : Reachable st -> Next st st' -> Reachable st'.
Arguments entry : simpl never.
Arguments len : simpl never.
End Spec.
