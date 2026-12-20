(* RaftReads.tla and RaftReadsCluster.tla in Rocq, by the rules R1-R10 of
   RaftTransfer.v and four more:
   R11 SUBSET S, S an integer range, as a field -> S -> bool; {x}, A \cup {x}
   R12 Cardinality(A), A such a field -> a count over the range;
       IsMajority over a set built from history variables (Prop) -> a
       duplicate-free list of more than N/2 members (sound for lower bounds)
   R13 [i \in 1..k |-> f(i)] -> map f over 1..k
   R14 a union of records told apart by tag -> one constructor per tag *)
From Stdlib Require Import ZArith Lia List Bool FinFun Setoid.
Import ListNotations.
Open Scope Z_scope.

Section Spec.
Variable N MaxTerm MaxIndex MaxRead : Z.
Variable Buggy : bool.

Definition Server (x : Z) : Prop := 0 <= x <= N - 1.
Definition Term (x : Z) : Prop := 0 <= x <= MaxTerm.
Definition Index (x : Z) : Prop := 0 <= x <= MaxIndex.
Definition Read (x : Z) : Prop := 0 <= x <= MaxRead.
Definition zr (lo hi : Z) : list Z := map (fun k => lo + Z.of_nat k) (seq 0 (Z.to_nat (hi - lo + 1))).
Definition servers : list Z := zr 0 (N - 1).

Record Node := mkNode { me : Z; term : Z; ready : Z; sent : Z; done : Z; index : Z; answers : Z -> bool }.
Definition NodeOK (s : Node) : Prop :=
  Server (me s) /\ Term (term s) /\ Index (ready s) /\ Read (sent s) /\ Read (done s) /\
  Index (index s) /\ (forall q, answers s q = true -> Server q).

Inductive Message := Check (to fr mt rd : Z) | Answer (to fr mt rd : Z).
Definition to_of (m : Message) : Z := match m with Check t _ _ _ | Answer t _ _ _ => t end.
Definition from_of (m : Message) : Z := match m with Check _ f _ _ | Answer _ f _ _ => f end.
Definition mterm_of (m : Message) : Z := match m with Check _ _ t _ | Answer _ _ t _ => t end.
Definition read_of (m : Message) : Z := match m with Check _ _ _ r | Answer _ _ _ r => r end.
Definition MessageOK (m : Message) : Prop :=
  Server (to_of m) /\ Server (from_of m) /\ Term (mterm_of m) /\ Read (read_of m).

Inductive Event := Raft (t r : Z) | Ask | Restart
| ECheck (to fr t r : Z) | EAnswer (to fr t r : Z).
Definition of_message (m : Message) : Event :=
  match m with Check a b c d => ECheck a b c d | Answer a b c d => EAnswer a b c d end.
Definition LocalEventOK (e : Event) : Prop :=
  match e with Raft t r => Term t /\ Index r | Ask | Restart => True | _ => False end.

Definition InitNode (p : Z) : Node := mkNode p 0 0 0 0 0 (fun _ => false).
Definition card (f : Z -> bool) : Z := Z.of_nat (length (filter f servers)).
Definition majb (f : Z -> bool) : bool := N <? 2 * card f.
Record Out := mkOut { node : Node; out : list Message }.
Definition Quiet (s : Node) : Out := mkOut s [].
Definition Send (s : Node) (m : Message) : Out := mkOut s [m].
Definition Other (p i : Z) : Z := if i <=? p then i - 1 else i.
Definition Confirm (s : Node) : Node :=
  if Buggy || majb (answers s)
  then mkNode (me s) (term s) (ready s) (sent s) (sent s) (index s) (answers s) else s.

Definition Step (s : Node) (e : Event) : Out :=
  match e with
  | Raft t r =>
      if (t =? term s) && (0 <? r)
      then Quiet (mkNode (me s) (term s) r (sent s) (done s) (index s) (answers s))
      else Quiet (mkNode (me s) t r 0 0 0 (fun _ => false))
  | Ask =>
      if (0 <? term s) && (0 <? ready s) && (sent s =? done s) && (sent s <? MaxRead)
      then mkOut (Confirm (mkNode (me s) (term s) (ready s) (sent s + 1) (done s) (ready s)
                                  (fun q => q =? me s)))
                 (map (fun i => Check (Other (me s) i) (me s) (term s) (sent s + 1)) (zr 1 (N - 1)))
      else Quiet s
  | ECheck _ fr t rd =>
      if t =? term s then Send s (Answer fr (me s) (term s) rd) else Quiet s
  | EAnswer _ fr t rd =>
      if (t =? term s) && (rd =? sent s) && (done s <? sent s)
      then Quiet (Confirm (mkNode (me s) (term s) (ready s) (sent s) (done s) (index s)
                                  (fun q => answers s q || (q =? fr))))
      else Quiet s
  | Restart => Quiet (InitNode (me s))
  end.

Record State := mkState {
  nodes : Z -> Node; net : Message -> Prop; asked : Z * Z * Z -> Prop;
  still : Z * Z * Z * Z -> Prop; answered : Z * Z * Z -> Prop }.

Definition upd (f : Z -> Node) (p : Z) (v : Node) (q : Z) : Node := if q =? p then v else f q.

Definition TypeOK (st : State) : Prop :=
  (forall p, Server p -> NodeOK (nodes st p)) /\
  (forall m, net st m -> MessageOK m) /\
  (forall a b c, asked st (a, b, c) -> Server a /\ Term b /\ Read c) /\
  (forall a b c d, still st (a, b, c, d) -> Server a /\ Term b /\ Read c /\ Server d) /\
  (forall a b c, answered st (a, b, c) -> Server a /\ Term b /\ Read c).

Definition Init (st : State) : Prop :=
  (forall p, Server p -> nodes st p = InitNode p) /\ (forall m, ~ net st m) /\
  (forall x, ~ asked st x) /\ (forall x, ~ still st x) /\ (forall x, ~ answered st x).

Definition Take (p : Z) (e : Event) (st st' : State) : Prop :=
  let s := nodes st p in
  let r := Step s e in
  (node r <> s \/ ~ (forall m, In m (out r) -> net st m)) /\
  (forall q, nodes st' q = upd (nodes st) p (node r) q) /\
  (forall m, net st' m <-> net st m \/ In m (out r)) /\
  (forall x, asked st' x <->
     if sent s <? sent (node r) then asked st x \/ x = (p, term (node r), sent (node r)) else asked st x) /\
  (forall x, still st' x <->
     match e with
     | ECheck _ fr t rd => if term s =? t then still st x \/ x = (fr, t, rd, p) else still st x
     | _ => still st x
     end) /\
  (forall x, answered st' x <->
     if done s <? done (node r) then answered st x \/ x = (p, term (node r), done (node r)) else answered st x).

Definition Next (st st' : State) : Prop :=
  exists p, Server p /\
    ((exists e, LocalEventOK e /\ Take p e st st') \/
     (exists m, net st m /\ to_of m = p /\ Take p (of_message m) st st')).

Definition MajP (P : Z -> Prop) : Prop :=
  exists l, NoDup l /\ (forall q, In q l -> Server q /\ P q) /\ N < 2 * Z.of_nat (length l).

Definition MajorityWasStillThere (st : State) : Prop :=
  forall p t n, Server p -> Term t -> Read n -> answered st (p, t, n) ->
    MajP (fun q => q = p \/ still st (p, t, n, q)).

Definition EndsWithItsTerm (st : State) : Prop :=
  forall p, Server p -> 0 < sent (nodes st p) -> asked st (p, term (nodes st p), sent (nodes st p)).

Inductive Reachable : State -> Prop :=
| RInit st : Init st -> Reachable st
| RNext st st' : Reachable st -> Next st st' -> Reachable st'.

(* The finite-set library, written once for every specification: a majority
   by count is a majority by witness list, and a superset of one is one. *)
Lemma maj_mono : forall P Q : Z -> Prop,
  (forall q, Server q -> P q -> Q q) -> MajP P -> MajP Q.
Proof.
  intros P Q H [l [Hd [Hm Hn]]]. exists l. split; [exact Hd|]. split; [|exact Hn].
  intros q Hq. destruct (Hm q Hq) as [Hs Hp]. split; [exact Hs| apply H; assumption].
Qed.

Lemma servers_in : forall q, In q servers -> Server q.
Proof.
  unfold servers, zr, Server. intros q Hq. apply in_map_iff in Hq.
  destruct Hq as [k [Hk Hin]]. apply in_seq in Hin. lia.
Qed.

Lemma servers_nodup : NoDup servers.
Proof.
  unfold servers, zr. apply Injective_map_NoDup; [|apply seq_NoDup].
  intros a b H. lia.
Qed.

Lemma zr_in : forall k lo hi, In k (zr lo hi) <-> lo <= k <= hi.
Proof.
  intros k lo hi. unfold zr. rewrite in_map_iff. split.
  - intros [j [Hj Hin]]. apply in_seq in Hin. lia.
  - intros H. exists (Z.to_nat (k - lo)). split; [lia|]. apply in_seq. lia.
Qed.

Lemma maj_b : forall f, majb f = true -> MajP (fun q => f q = true).
Proof.
  unfold majb, card. intros f H. apply Z.ltb_lt in H.
  exists (filter f servers). split; [apply NoDup_filter, servers_nodup|]. split; [|exact H].
  intros q Hq. apply filter_In in Hq. destruct Hq as [Hin Hf]. split; [apply servers_in; exact Hin|exact Hf].
Qed.
Arguments majb : simpl never.
Arguments zr : simpl never.
End Spec.
