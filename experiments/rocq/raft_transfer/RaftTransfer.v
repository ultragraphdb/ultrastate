(* RaftTransfer.tla and RaftTransferCluster.tla in Rocq, by fixed rules:
   R1 CONSTANTS            -> section variables; ASSUMEs -> hypotheses
   R2 a..b                 -> Z with a membership predicate
   R3 [f : S, ...]         -> Record, with a membership predicate
   R4 tagged record unions -> one inductive, a constructor per tag; a subset
                              (Message) its own inductive with an injection
   R5 [S -> T], f[x], EXCEPT -> Z -> T, application, a point update
   R6 finite sets, {}, \cup, \in, \subseteq -> T -> Prop, False, \/, application, forall
   R7 <<>>, <<m>>, Range   -> list, In
   R8 CASE / IF on tags    -> match / if with decidable tests (Z.eqb, Bool.eqb)
   R9 Init, Next, x'       -> predicates on a state and the next one;
                              "x = e" for a set or function -> pointwise
   R10 Spec => []Inv       -> Inv holds on every state Init reaches by Next *)
From Stdlib Require Import ZArith Lia List Bool.
Import ListNotations.
Open Scope Z_scope.

Section Spec.
Variable N MaxTerm : Z.
Variable Buggy : bool.

Definition Server (x : Z) : Prop := 0 <= x <= N - 1.
Definition Term (x : Z) : Prop := 0 <= x <= MaxTerm.
Definition Nil : Z := -1.

Record Node := mkNode { me : Z; term : Z; leads : bool; target : Z; stand : bool }.
Definition NodeOK (s : Node) : Prop :=
  Server (me s) /\ Term (term s) /\ (Server (target s) \/ target s = Nil).

Inductive Message := TimeoutNow (to : Z) (mterm : Z).
Definition MessageOK (m : Message) : Prop :=
  match m with TimeoutNow to t => Server to /\ Term t end.
Definition to_of (m : Message) : Z := match m with TimeoutNow to _ => to end.
Definition mterm_of (m : Message) : Z := match m with TimeoutNow _ t => t end.

Inductive Event :=
| Raft (t : Z) (l : bool) | Transfer (srv : Z) | Holds (srv : Z) | Abort | Restart
| ETimeoutNow (to : Z) (t : Z).
Definition of_message (m : Message) : Event :=
  match m with TimeoutNow to t => ETimeoutNow to t end.
Definition LocalEventOK (e : Event) : Prop :=
  match e with
  | Raft t _ => Term t
  | Transfer srv | Holds srv => Server srv
  | Abort | Restart => True
  | ETimeoutNow _ _ => False
  end.

Definition InitNode (p : Z) : Node := mkNode p 0 false Nil false.
Record Out := mkOut { node : Node; out : list Message }.
Definition Quiet (s : Node) : Out := mkOut s [].
Definition Send (s : Node) (m : Message) : Out := mkOut s [m].

Definition Step (s : Node) (e : Event) : Out :=
  match e with
  | Raft t l =>
      if (t =? term s) && Bool.eqb l (leads s) then Quiet s
      else Quiet (mkNode (me s) t l (if Buggy then target s else Nil) false)
  | Transfer srv =>
      if leads s && (target s =? Nil) && negb (srv =? me s)
      then Quiet (mkNode (me s) (term s) (leads s) srv (stand s)) else Quiet s
  | Holds srv =>
      if leads s && (target s =? srv) then Send s (TimeoutNow srv (term s)) else Quiet s
  | Abort => Quiet (mkNode (me s) (term s) (leads s) Nil (stand s))
  | ETimeoutNow _ t =>
      if (t =? term s) && negb (leads s)
      then Quiet (mkNode (me s) (term s) (leads s) (target s) true) else Quiet s
  | Restart => Quiet (InitNode (me s))
  end.

Record State := mkState {
  nodes : Z -> Node; net : Message -> Prop;
  begun : Z * Z * Z -> Prop; held : Z * Z -> Prop }.

Definition Range (sq : list Message) (m : Message) : Prop := In m sq.
Definition upd (f : Z -> Node) (p : Z) (v : Node) (q : Z) : Node :=
  if q =? p then v else f q.

Definition TypeOK (st : State) : Prop :=
  (forall p, Server p -> NodeOK (nodes st p)) /\
  (forall m, net st m -> MessageOK m) /\
  (forall t p q, begun st (t, p, q) -> Term t /\ Server p /\ Server q) /\
  (forall t p, held st (t, p) -> Term t /\ Server p).

Definition Init (st : State) : Prop :=
  (forall p, Server p -> nodes st p = InitNode p) /\
  (forall m, ~ net st m) /\ (forall x, ~ begun st x) /\ (forall x, ~ held st x).

Definition Take (p : Z) (e : Event) (st st' : State) : Prop :=
  let s := nodes st p in
  let r := Step s e in
  (node r <> s \/ ~ (forall m, Range (out r) m -> net st m)) /\
  (forall q, nodes st' q = upd (nodes st) p (node r) q) /\
  (forall m, net st' m <-> net st m \/ Range (out r) m) /\
  (forall x, begun st' x <->
     match e with
     | Transfer _ => if negb (target (node r) =? target s)
                     then begun st x \/ x = (term (node r), p, target (node r))
                     else begun st x
     | _ => begun st x
     end) /\
  (forall x, held st' x <->
     match e with
     | Holds srv => if srv =? target s then held st x \/ x = (term s, srv) else held st x
     | _ => held st x
     end).

Definition Next (st st' : State) : Prop :=
  exists p, Server p /\
    ((exists e, LocalEventOK e /\ Take p e st st') \/
     (exists m, net st m /\ to_of m = p /\ Take p (of_message m) st st')).

Definition EndsWithItsTerm (st : State) : Prop :=
  forall p, Server p -> target (nodes st p) <> Nil ->
    leads (nodes st p) = true /\ begun st (term (nodes st p), p, target (nodes st p)).

Definition StandsWhenReady (st : State) : Prop :=
  forall p, Server p -> stand (nodes st p) = true -> held st (term (nodes st p), p).

Inductive Reachable : State -> Prop :=
| RInit st : Init st -> Reachable st
| RNext st st' : Reachable st -> Next st st' -> Reachable st'.
End Spec.
