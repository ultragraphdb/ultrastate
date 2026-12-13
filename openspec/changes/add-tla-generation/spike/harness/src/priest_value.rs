// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-13 08:10:51 UTC
// Generator:  generate-spike 0.0.0 (gen2)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 662ad9a19201, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Command:    gen2 --multiple_out_files --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out

//! α: each type of the generated core to its tla-rs value.
use crate::priest::*;
use tla_tools_value::{Symbol, Value};

fn sym(name: &str) -> Symbol {
    Symbol::intern(name)
}

pub fn v_int(x: i32) -> Value {
    Value::Int(x)
}

fn v_bits(x: Set, dom: &[i32]) -> Value {
    Value::set(dom.iter().filter(|d| (x >> **d) & 1 == 1).map(|d| v_int(*d)).collect()).expect("a set")
}

pub fn status_value(x: &Status) -> Value {
    match x {
        Status::Idle => Value::str("idle"),
        Status::Trying => Value::str("trying"),
        Status::Polling => Value::str("polling"),
    }
}

pub fn vote_slot_value(x: &VoteSlot) -> Value {
    Value::record(vec![
        (sym("got"), Value::Bool(x.got())),
        (sym("bal"), v_int(i32::from(x.bal()))),
        (sym("dec"), v_int(i32::from(x.dec()))),
    ])
}

pub fn node_value(x: &Node) -> Value {
    Value::record(vec![
        (sym("me"), v_int(i32::from(x.me()))),
        (sym("outcome"), v_int(i32::from(x.outcome()))),
        (sym("lastTried"), v_int(i32::from(x.last_tried()))),
        (sym("prevBal"), v_int(i32::from(x.prev_bal()))),
        (sym("prevDec"), v_int(i32::from(x.prev_dec()))),
        (sym("nextBal"), v_int(i32::from(x.next_bal()))),
        (sym("status"), status_value(&x.status())),
        (sym("prevVotes"), Value::function(PRIEST.iter().enumerate().map(|(i, d)| (v_int(*d), vote_slot_value(&x.prev_votes()[i]))).collect()).expect("a function")),
        (sym("quorum"), v_bits(x.quorum(), &PRIEST)),
        (sym("voters"), v_bits(x.voters(), &PRIEST)),
        (sym("decree"), v_int(i32::from(x.decree()))),
    ])
}

pub fn local_event_value(x: &LocalEvent) -> Value {
    match x {
        LocalEvent::TryNewBallot { b } => Value::record(vec![(sym("tag"), Value::str("TryNewBallot")), (sym("b"), v_int(i32::from((*b))))]),
        LocalEvent::SendNextBallot { to } => Value::record(vec![(sym("tag"), Value::str("SendNextBallot")), (sym("to"), v_int(i32::from((*to))))]),
        LocalEvent::SendBeginBallot { to } => Value::record(vec![(sym("tag"), Value::str("SendBeginBallot")), (sym("to"), v_int(i32::from((*to))))]),
        LocalEvent::SendSuccess { to } => Value::record(vec![(sym("tag"), Value::str("SendSuccess")), (sym("to"), v_int(i32::from((*to))))]),
        LocalEvent::StartPolling { q, d } => Value::record(vec![(sym("tag"), Value::str("StartPolling")), (sym("q"), v_bits((*q), &PRIEST)), (sym("d"), v_int(i32::from((*d))))]),
        LocalEvent::SendLastVote => Value::record(vec![(sym("tag"), Value::str("SendLastVote"))]),
        LocalEvent::SendVoted => Value::record(vec![(sym("tag"), Value::str("SendVoted"))]),
        LocalEvent::Succeed => Value::record(vec![(sym("tag"), Value::str("Succeed"))]),
        LocalEvent::Forget => Value::record(vec![(sym("tag"), Value::str("Forget"))]),
    }
}

pub fn message_value(x: &Message) -> Value {
    match x {
        Message::NextBallot { to, b } => Value::record(vec![(sym("tag"), Value::str("NextBallot")), (sym("to"), v_int(i32::from((*to)))), (sym("b"), v_int(i32::from((*b))))]),
        Message::LastVote { to, b, pst, vbal, vdec } => Value::record(vec![(sym("tag"), Value::str("LastVote")), (sym("to"), v_int(i32::from((*to)))), (sym("b"), v_int(i32::from((*b)))), (sym("pst"), v_int(i32::from((*pst)))), (sym("vbal"), v_int(i32::from((*vbal)))), (sym("vdec"), v_int(i32::from((*vdec))))]),
        Message::BeginBallot { to, b, d } => Value::record(vec![(sym("tag"), Value::str("BeginBallot")), (sym("to"), v_int(i32::from((*to)))), (sym("b"), v_int(i32::from((*b)))), (sym("d"), v_int(i32::from((*d))))]),
        Message::Voted { to, b, pst } => Value::record(vec![(sym("tag"), Value::str("Voted")), (sym("to"), v_int(i32::from((*to)))), (sym("b"), v_int(i32::from((*b)))), (sym("pst"), v_int(i32::from((*pst))))]),
        Message::Success { to, d } => Value::record(vec![(sym("tag"), Value::str("Success")), (sym("to"), v_int(i32::from((*to)))), (sym("d"), v_int(i32::from((*d))))]),
    }
}

pub fn event_value(x: &Event) -> Value {
    match x {
        Event::TryNewBallot { b } => Value::record(vec![(sym("tag"), Value::str("TryNewBallot")), (sym("b"), v_int(i32::from((*b))))]),
        Event::SendNextBallot { to } => Value::record(vec![(sym("tag"), Value::str("SendNextBallot")), (sym("to"), v_int(i32::from((*to))))]),
        Event::SendBeginBallot { to } => Value::record(vec![(sym("tag"), Value::str("SendBeginBallot")), (sym("to"), v_int(i32::from((*to))))]),
        Event::SendSuccess { to } => Value::record(vec![(sym("tag"), Value::str("SendSuccess")), (sym("to"), v_int(i32::from((*to))))]),
        Event::StartPolling { q, d } => Value::record(vec![(sym("tag"), Value::str("StartPolling")), (sym("q"), v_bits((*q), &PRIEST)), (sym("d"), v_int(i32::from((*d))))]),
        Event::SendLastVote => Value::record(vec![(sym("tag"), Value::str("SendLastVote"))]),
        Event::SendVoted => Value::record(vec![(sym("tag"), Value::str("SendVoted"))]),
        Event::Succeed => Value::record(vec![(sym("tag"), Value::str("Succeed"))]),
        Event::Forget => Value::record(vec![(sym("tag"), Value::str("Forget"))]),
        Event::NextBallot { to, b } => Value::record(vec![(sym("tag"), Value::str("NextBallot")), (sym("to"), v_int(i32::from((*to)))), (sym("b"), v_int(i32::from((*b))))]),
        Event::LastVote { to, b, pst, vbal, vdec } => Value::record(vec![(sym("tag"), Value::str("LastVote")), (sym("to"), v_int(i32::from((*to)))), (sym("b"), v_int(i32::from((*b)))), (sym("pst"), v_int(i32::from((*pst)))), (sym("vbal"), v_int(i32::from((*vbal)))), (sym("vdec"), v_int(i32::from((*vdec))))]),
        Event::BeginBallot { to, b, d } => Value::record(vec![(sym("tag"), Value::str("BeginBallot")), (sym("to"), v_int(i32::from((*to)))), (sym("b"), v_int(i32::from((*b)))), (sym("d"), v_int(i32::from((*d))))]),
        Event::Voted { to, b, pst } => Value::record(vec![(sym("tag"), Value::str("Voted")), (sym("to"), v_int(i32::from((*to)))), (sym("b"), v_int(i32::from((*b)))), (sym("pst"), v_int(i32::from((*pst))))]),
        Event::Success { to, d } => Value::record(vec![(sym("tag"), Value::str("Success")), (sym("to"), v_int(i32::from((*to)))), (sym("d"), v_int(i32::from((*d))))]),
    }
}

pub fn node_out_value(x: &NodeOut) -> Value {
    Value::record(vec![
        (sym("node"), node_value(&x.node())),
        (sym("out"), Value::tuple(x.out().iter().map(|y| message_value(&*y)).collect())),
    ])
}

