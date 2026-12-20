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
Hypothesis HN : 0 < N.
Hypothesis HM : 0 <= MaxTerm.
Hypothesis NoBug : Buggy = false.
(* Generic proof tactics. They know the shape every translated specification
   has (records, a Next that is an existential over a Take, next-state
   equations, decidable tests), and nothing about this specification beyond
   the names of its state fields, which a generator emits. *)
Ltac norm :=
  repeat match goal with
  | H : (_ =? _) = true |- _ => apply Z.eqb_eq in H
  | H : (_ =? _) = false |- _ => apply Z.eqb_neq in H
  | H : (_ && _)%bool = true |- _ => apply andb_true_iff in H
  | H : (_ && _)%bool = false |- _ => apply andb_false_iff in H
  | H : negb _ = true |- _ => apply negb_true_iff in H
  | H : negb _ = false |- _ => apply negb_false_iff in H
  | H : Bool.eqb _ _ = true |- _ => apply eqb_prop in H
  | H : Bool.eqb _ _ = false |- _ => apply eqb_false_iff in H
  | H : _ /\ _ |- _ => destruct H
  | H : _ <-> _ |- _ => destruct H
  | H : exists _, _ |- _ => destruct H
  | H : _ \/ _ |- _ => destruct H
  | H : True |- _ => clear H
  | H : False |- _ => contradiction
  | H : In _ [] |- _ => destruct H
  | H : In _ (_ :: _) |- _ => simpl in H
  | H : mkNode _ _ _ _ _ = mkNode _ _ _ _ _ |- _ => injection H as
  | H : TimeoutNow _ _ = TimeoutNow _ _ |- _ => injection H as
  | H : (_, _) = (_, _) |- _ => injection H as
  | e : Event |- _ => destruct e
  | m : Message |- _ => destruct m
  end; subst.

(* Forward chaining: instantiate a universal hypothesis on what the context
   already holds, once each. Nothing is consumed, so an instance added once
   stays visible and the set of instances is finite. *)
Ltac add_once P :=
  let T := type of P in
  lazymatch goal with
  | _ : T |- _ => fail
  | _ => pose proof P
  end.
Ltac saturate :=
  repeat match goal with
  | H : forall x, Server x -> _, Hx : Server ?y |- _ => add_once (H y Hx)
  | H : forall x, net ?s x -> _, Hx : net ?s ?y |- _ => add_once (H y Hx)
  | H : forall x, begun ?s x -> _, Hx : begun ?s ?y |- _ => add_once (H y Hx)
  | H : forall x, held ?s x -> _, Hx : held ?s ?y |- _ => add_once (H y Hx)
  | H : forall a b c, begun ?s (a, b, c) -> _, Hx : begun ?s (?a, ?b, ?c) |- _ => add_once (H a b c Hx)
  | H : forall a b, held ?s (a, b) -> _, Hx : held ?s (?a, ?b) |- _ => add_once (H a b Hx)
  | H : forall x, ~ net ?s x |- _ => fail
  | H : ?A -> ?B, HA : ?A |- _ => add_once (H HA)
  end.

Ltac next_state :=
  repeat match goal with
  | H : forall q, nodes ?s q = _ |- context [nodes ?s ?x] => rewrite (H x)
  | H : forall q, nodes ?s q = _, G : context [nodes ?s ?x] |- _ => rewrite (H x) in G
  | H : nodes ?s ?x = _ |- context [nodes ?s ?x] => rewrite H
  | H : nodes ?s ?x = _, G : context [nodes ?s ?x] |- _ => rewrite H in G
  | H : forall x, net ?s x <-> _, G : net ?s _ |- _ => apply H in G
  | H : forall x, begun ?s x <-> _, G : begun ?s _ |- _ => apply H in G
  | H : forall x, held ?s x <-> _, G : held ?s _ |- _ => apply H in G
  | H : forall x, net ?s x <-> _ |- net ?s _ => apply H
  | H : forall x, begun ?s x <-> _ |- begun ?s _ => apply H
  | H : forall x, held ?s x <-> _ |- held ?s _ => apply H
  | H : forall x, ~ net ?s x, G : net ?s ?y |- _ => destruct (H y G)
  | H : forall x, ~ begun ?s x, G : begun ?s ?y |- _ => destruct (H y G)
  | H : forall x, ~ held ?s x, G : held ?s ?y |- _ => destruct (H y G)
  end.

Ltac split_ifs :=
  repeat match goal with
  | |- context [if ?c then _ else _] => destruct c eqn:?
  | H : context [if ?c then _ else _] |- _ => destruct c eqn:?
  end.

Ltac goal_apart :=
  repeat match goal with
  | |- _ /\ _ => split
  | |- forall _, _ => intro
  | |- ~ _ => intro
  | |- _ -> _ => intro
  end.

(* A bounded closer: it takes the goal apart along its connectives only, so
   every branch ends in an atomic tactic; no unbounded proof search. *)
Ltac close :=
  solve [ assumption | reflexivity | discriminate | contradiction | lia | congruence
        | (split; close) | (left; close) | (right; close) | (eexists; close) ].

(* Discharge a hypothesis's premise when the closer proves it. *)
Ltac discharge :=
  repeat match goal with
  | H : ?A -> ?B |- _ =>
      let HA := fresh in assert (HA : A) by (unfold Server, Term, Nil in *; close);
      specialize (H HA)
  end.

Ltac finish :=
  unfold NodeOK, MessageOK, LocalEventOK in *; norm; discharge; norm;
  unfold Server, Term, Nil in *; simpl in *; close.

Ltac cases :=
  try rewrite NoBug in *;
  repeat progress (goal_apart; norm; next_state;
     unfold upd, Step, Quiet, Send, InitNode, Range, Nil, of_message, to_of, mterm_of in *;
     simpl in *; split_ifs; norm).

(* Instantiation runs in rounds of its own: within a round nothing is taken
   apart, so an instance once added is seen and not added again. *)
(* Cheap closers first: many cases contradict the Take guard outright. *)
Ltac crush := cases; try solve [contradiction | congruence | discriminate];
  saturate; norm; next_state; saturate; norm;
  try solve [assumption | contradiction | congruence]; finish.
Definition C_TypeOK (st : State) : Prop := TypeOK st.
Definition C_EndsWithItsTerm (st : State) : Prop := EndsWithItsTerm st.
Definition C_StandsWhenReady (st : State) : Prop := StandsWhenReady st.
Definition C_S3 (st : State) : Prop := forall x, net st x -> held st (mterm_of x, to_of x).
Definition C_S6 (st : State) : Prop := forall p, Server p -> stand (nodes st p) = true -> held st (term (nodes st p), me (nodes st p)).
Definition C_S7 (st : State) : Prop := forall p, Server p -> stand (nodes st p) = true -> held st (term (nodes st p), p).
Definition C_S8 (st : State) : Prop := forall p, Server p -> me (nodes st p) = p.
Definition Inv (st : State) : Prop := C_TypeOK st /\ C_EndsWithItsTerm st /\ C_StandsWhenReady st /\ C_S3 st /\ C_S6 st /\ C_S7 st /\ C_S8 st.
Lemma I_TypeOK : forall st, Init st -> C_TypeOK st.
Proof. intros st H. unfold Init, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_TypeOK_Raft : forall st st' p t l, Inv st -> Server p -> LocalEventOK (Raft t l) -> Take p (Raft t l) st st' -> C_TypeOK st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_TypeOK_Transfer : forall st st' p srv, Inv st -> Server p -> LocalEventOK (Transfer srv) -> Take p (Transfer srv) st st' -> C_TypeOK st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_TypeOK_Holds : forall st st' p srv, Inv st -> Server p -> LocalEventOK (Holds srv) -> Take p (Holds srv) st st' -> C_TypeOK st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_TypeOK_Abort : forall st st' p , Inv st -> Server p -> LocalEventOK Abort -> Take p Abort st st' -> C_TypeOK st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_TypeOK_Restart : forall st st' p , Inv st -> Server p -> LocalEventOK Restart -> Take p Restart st st' -> C_TypeOK st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_TypeOK_Deliver : forall st st' p m, Inv st -> Server p -> net st m /\ to_of m = p -> Take p (of_message m) st st' -> C_TypeOK st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma I_EndsWithItsTerm : forall st, Init st -> C_EndsWithItsTerm st.
Proof. intros st H. unfold Init, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_EndsWithItsTerm_Raft : forall st st' p t l, Inv st -> Server p -> LocalEventOK (Raft t l) -> Take p (Raft t l) st st' -> C_EndsWithItsTerm st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_EndsWithItsTerm_Transfer : forall st st' p srv, Inv st -> Server p -> LocalEventOK (Transfer srv) -> Take p (Transfer srv) st st' -> C_EndsWithItsTerm st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_EndsWithItsTerm_Holds : forall st st' p srv, Inv st -> Server p -> LocalEventOK (Holds srv) -> Take p (Holds srv) st st' -> C_EndsWithItsTerm st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_EndsWithItsTerm_Abort : forall st st' p , Inv st -> Server p -> LocalEventOK Abort -> Take p Abort st st' -> C_EndsWithItsTerm st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_EndsWithItsTerm_Restart : forall st st' p , Inv st -> Server p -> LocalEventOK Restart -> Take p Restart st st' -> C_EndsWithItsTerm st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_EndsWithItsTerm_Deliver : forall st st' p m, Inv st -> Server p -> net st m /\ to_of m = p -> Take p (of_message m) st st' -> C_EndsWithItsTerm st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma I_StandsWhenReady : forall st, Init st -> C_StandsWhenReady st.
Proof. intros st H. unfold Init, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_StandsWhenReady_Raft : forall st st' p t l, Inv st -> Server p -> LocalEventOK (Raft t l) -> Take p (Raft t l) st st' -> C_StandsWhenReady st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_StandsWhenReady_Transfer : forall st st' p srv, Inv st -> Server p -> LocalEventOK (Transfer srv) -> Take p (Transfer srv) st st' -> C_StandsWhenReady st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_StandsWhenReady_Holds : forall st st' p srv, Inv st -> Server p -> LocalEventOK (Holds srv) -> Take p (Holds srv) st st' -> C_StandsWhenReady st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_StandsWhenReady_Abort : forall st st' p , Inv st -> Server p -> LocalEventOK Abort -> Take p Abort st st' -> C_StandsWhenReady st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_StandsWhenReady_Restart : forall st st' p , Inv st -> Server p -> LocalEventOK Restart -> Take p Restart st st' -> C_StandsWhenReady st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_StandsWhenReady_Deliver : forall st st' p m, Inv st -> Server p -> net st m /\ to_of m = p -> Take p (of_message m) st st' -> C_StandsWhenReady st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma I_S3 : forall st, Init st -> C_S3 st.
Proof. intros st H. unfold Init, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_S3_Raft : forall st st' p t l, Inv st -> Server p -> LocalEventOK (Raft t l) -> Take p (Raft t l) st st' -> C_S3 st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_S3_Transfer : forall st st' p srv, Inv st -> Server p -> LocalEventOK (Transfer srv) -> Take p (Transfer srv) st st' -> C_S3 st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_S3_Holds : forall st st' p srv, Inv st -> Server p -> LocalEventOK (Holds srv) -> Take p (Holds srv) st st' -> C_S3 st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_S3_Abort : forall st st' p , Inv st -> Server p -> LocalEventOK Abort -> Take p Abort st st' -> C_S3 st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_S3_Restart : forall st st' p , Inv st -> Server p -> LocalEventOK Restart -> Take p Restart st st' -> C_S3 st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_S3_Deliver : forall st st' p m, Inv st -> Server p -> net st m /\ to_of m = p -> Take p (of_message m) st st' -> C_S3 st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma I_S6 : forall st, Init st -> C_S6 st.
Proof. intros st H. unfold Init, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_S6_Raft : forall st st' p t l, Inv st -> Server p -> LocalEventOK (Raft t l) -> Take p (Raft t l) st st' -> C_S6 st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_S6_Transfer : forall st st' p srv, Inv st -> Server p -> LocalEventOK (Transfer srv) -> Take p (Transfer srv) st st' -> C_S6 st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_S6_Holds : forall st st' p srv, Inv st -> Server p -> LocalEventOK (Holds srv) -> Take p (Holds srv) st st' -> C_S6 st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_S6_Abort : forall st st' p , Inv st -> Server p -> LocalEventOK Abort -> Take p Abort st st' -> C_S6 st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_S6_Restart : forall st st' p , Inv st -> Server p -> LocalEventOK Restart -> Take p Restart st st' -> C_S6 st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_S6_Deliver : forall st st' p m, Inv st -> Server p -> net st m /\ to_of m = p -> Take p (of_message m) st st' -> C_S6 st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma I_S7 : forall st, Init st -> C_S7 st.
Proof. intros st H. unfold Init, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_S7_Raft : forall st st' p t l, Inv st -> Server p -> LocalEventOK (Raft t l) -> Take p (Raft t l) st st' -> C_S7 st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_S7_Transfer : forall st st' p srv, Inv st -> Server p -> LocalEventOK (Transfer srv) -> Take p (Transfer srv) st st' -> C_S7 st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_S7_Holds : forall st st' p srv, Inv st -> Server p -> LocalEventOK (Holds srv) -> Take p (Holds srv) st st' -> C_S7 st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_S7_Abort : forall st st' p , Inv st -> Server p -> LocalEventOK Abort -> Take p Abort st st' -> C_S7 st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_S7_Restart : forall st st' p , Inv st -> Server p -> LocalEventOK Restart -> Take p Restart st st' -> C_S7 st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_S7_Deliver : forall st st' p m, Inv st -> Server p -> net st m /\ to_of m = p -> Take p (of_message m) st st' -> C_S7 st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma I_S8 : forall st, Init st -> C_S8 st.
Proof. intros st H. unfold Init, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_S8_Raft : forall st st' p t l, Inv st -> Server p -> LocalEventOK (Raft t l) -> Take p (Raft t l) st st' -> C_S8 st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_S8_Transfer : forall st st' p srv, Inv st -> Server p -> LocalEventOK (Transfer srv) -> Take p (Transfer srv) st st' -> C_S8 st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_S8_Holds : forall st st' p srv, Inv st -> Server p -> LocalEventOK (Holds srv) -> Take p (Holds srv) st st' -> C_S8 st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_S8_Abort : forall st st' p , Inv st -> Server p -> LocalEventOK Abort -> Take p Abort st st' -> C_S8 st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_S8_Restart : forall st st' p , Inv st -> Server p -> LocalEventOK Restart -> Take p Restart st st' -> C_S8 st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma L_S8_Deliver : forall st st' p m, Inv st -> Server p -> net st m /\ to_of m = p -> Take p (of_message m) st st' -> C_S8 st'.
Proof. intros. unfold Inv, Take, C_TypeOK, C_EndsWithItsTerm, C_StandsWhenReady, C_S3, C_S6, C_S7, C_S8, TypeOK, EndsWithItsTerm, StandsWhenReady in *. crush. Qed.
Lemma step_inv : forall st st', Inv st -> Next st st' -> Inv st'.
Proof.
  intros st st' HI HX. destruct HX as [p [Hp [[e [He HT]] | [m [Hm [Hto HT]]]]]].
  - unfold Inv. destruct e; [ (split; [ eapply (L_TypeOK_Raft st st' p); eassumption | split; [ eapply (L_EndsWithItsTerm_Raft st st' p); eassumption | split; [ eapply (L_StandsWhenReady_Raft st st' p); eassumption | split; [ eapply (L_S3_Raft st st' p); eassumption | split; [ eapply (L_S6_Raft st st' p); eassumption | split; [ eapply (L_S7_Raft st st' p); eassumption | eapply (L_S8_Raft st st' p); eassumption ] ] ] ] ] ]) | (split; [ eapply (L_TypeOK_Transfer st st' p); eassumption | split; [ eapply (L_EndsWithItsTerm_Transfer st st' p); eassumption | split; [ eapply (L_StandsWhenReady_Transfer st st' p); eassumption | split; [ eapply (L_S3_Transfer st st' p); eassumption | split; [ eapply (L_S6_Transfer st st' p); eassumption | split; [ eapply (L_S7_Transfer st st' p); eassumption | eapply (L_S8_Transfer st st' p); eassumption ] ] ] ] ] ]) | (split; [ eapply (L_TypeOK_Holds st st' p); eassumption | split; [ eapply (L_EndsWithItsTerm_Holds st st' p); eassumption | split; [ eapply (L_StandsWhenReady_Holds st st' p); eassumption | split; [ eapply (L_S3_Holds st st' p); eassumption | split; [ eapply (L_S6_Holds st st' p); eassumption | split; [ eapply (L_S7_Holds st st' p); eassumption | eapply (L_S8_Holds st st' p); eassumption ] ] ] ] ] ]) | (split; [ eapply (L_TypeOK_Abort st st' p); eassumption | split; [ eapply (L_EndsWithItsTerm_Abort st st' p); eassumption | split; [ eapply (L_StandsWhenReady_Abort st st' p); eassumption | split; [ eapply (L_S3_Abort st st' p); eassumption | split; [ eapply (L_S6_Abort st st' p); eassumption | split; [ eapply (L_S7_Abort st st' p); eassumption | eapply (L_S8_Abort st st' p); eassumption ] ] ] ] ] ]) | (split; [ eapply (L_TypeOK_Restart st st' p); eassumption | split; [ eapply (L_EndsWithItsTerm_Restart st st' p); eassumption | split; [ eapply (L_StandsWhenReady_Restart st st' p); eassumption | split; [ eapply (L_S3_Restart st st' p); eassumption | split; [ eapply (L_S6_Restart st st' p); eassumption | split; [ eapply (L_S7_Restart st st' p); eassumption | eapply (L_S8_Restart st st' p); eassumption ] ] ] ] ] ]) | simpl in He; contradiction ].
  - assert (Hd : net st m /\ to_of m = p) by (split; assumption). unfold Inv. split; [ eapply (L_TypeOK_Deliver st st' p); eassumption | split; [ eapply (L_EndsWithItsTerm_Deliver st st' p); eassumption | split; [ eapply (L_StandsWhenReady_Deliver st st' p); eassumption | split; [ eapply (L_S3_Deliver st st' p); eassumption | split; [ eapply (L_S6_Deliver st st' p); eassumption | split; [ eapply (L_S7_Deliver st st' p); eassumption | eapply (L_S8_Deliver st st' p); eassumption ] ] ] ] ] ].
Qed.
Lemma reach_inv : forall st, Reachable st -> Inv st.
Proof.
  induction 1 as [st H | st st' _ IH HX].
  - unfold Inv. split; [ eapply I_TypeOK; eassumption | split; [ eapply I_EndsWithItsTerm; eassumption | split; [ eapply I_StandsWhenReady; eassumption | split; [ eapply I_S3; eassumption | split; [ eapply I_S6; eassumption | split; [ eapply I_S7; eassumption | eapply I_S8; eassumption ] ] ] ] ] ].
  - eapply step_inv; eassumption.
Qed.
Theorem safety : forall st, Reachable st -> EndsWithItsTerm st /\ StandsWhenReady st.
Proof. intros st H. pose proof (reach_inv st H) as HI. unfold Inv, C_EndsWithItsTerm, C_StandsWhenReady in HI. tauto. Qed.
End Spec.
Check safety.
Print Assumptions safety.
