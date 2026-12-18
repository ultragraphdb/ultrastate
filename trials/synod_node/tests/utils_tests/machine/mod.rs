// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! One machine: the program on its disk, the checker beside it, and a chooser that decides what
//! happens next.

mod checker;
mod layer;
mod machine_scenario;
mod offers;
mod root;
mod rule;

pub use layer::{Found, Layer};
pub use machine_scenario::MachineScenario;
pub use root::{At, Root};
pub use rule::Rule;

use self::checker::Checker;
use super::deliver::deliver;
use super::{identity, Crash, Disk, Happened, SimNodeIo};
use longshore_common::digest::{Digest, Digester};
use paxos_single::Event;
use synod_node::{Identity, Status, SynodProgram};
use ultrastate_sim::{Chooser, Kind};

/// What the program is doing: the name of an event, or one of these.
pub type Doing = &'static str;
const TO_CREATE: Doing = "to create";
const TO_START: Doing = "to start";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Phase {
    Off,
    /// The program makes its record, starts, or stores.
    Working,
    /// The program waits for an event.
    Resting,
    /// The program has ended, and the process has not.
    Done,
    /// This piece of the exploration is over.
    Over,
}

/// What can happen next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Move {
    Create,
    Start,
    Poll,
    Cut(Crash),
    /// Everything that may arrive is offered to the program while it stores.
    OfferAll,
    /// Bytes that are no message for this node arrive.
    BadBytes,
    Take(Event),
    /// The piece ends here, and another begins.
    Leave,
}

/// A machine in one run.
pub struct Machine {
    identity: Identity,
    io: SimNodeIo,
    program: Option<SynodProgram>,
    checker: Checker,
    phase: Phase,
    doing: Doing,
    /// What the disk showed when the machine was last cut off.
    disk: Disk,
    /// How many more events, and ends of the process in a row, this run may have.
    events: u32,
    exits: u32,
    /// Whether a call has failed since the program was started or took its last event.
    struck: bool,
    /// The moves made, if somebody wants to read them.
    story: Option<Vec<String>>,
}

impl Machine {
    /// The machine of `layer` at `root`.
    pub fn at(root: &Root, layer: &Layer, chooser: Chooser, tell: bool) -> Self {
        let identity = identity(layer.me);
        let disk = root.disk().clone();
        let made = !matches!(root.at, At::Unmade(_));
        let mut machine = Self {
            identity,
            io: SimNodeIo::on(&disk, layer.disk, chooser, root.may_fail),
            program: None,
            checker: Checker::new(identity, made, &disk),
            phase: Phase::Off,
            doing: "nothing",
            disk,
            events: 0,
            exits: layer.exits,
            struck: false,
            story: tell.then(Vec::new),
        };
        if let At::Resting(program, _) = &root.at {
            machine.io.open_directory();
            machine.checker.resumes(*program.node().unwrap());
            machine.program = Some(program.clone());
            machine.phase = Phase::Resting;
            machine.events = layer.events;
        }
        machine
    }

    pub const fn is_over(&self) -> bool {
        matches!(self.phase, Phase::Over)
    }

    pub const fn broken(&self) -> Option<Rule> {
        self.checker.broken()
    }

    pub fn chooser(&self) -> &Chooser {
        self.io.chooser()
    }

    pub fn story(&self) -> &[String] {
        self.story.as_deref().unwrap_or_default()
    }

    /// The chooser picks one of the moves there are, and it is made.
    pub fn step(&mut self, layer: &Layer) {
        let moves = self.moves(layer);
        let pick = self.io.chooser_mut().below(Kind::Act, moves.len() as u64);
        let picked = moves[usize::try_from(pick).unwrap()];
        self.make(picked, layer);
        let kept = self.io.forced() == 0;
        self.checker.require(kept, Rule::Room);
        let strike = self.io.strike();
        if let Some(strike) = strike {
            self.struck = true;
            layer.struck(&self.io, self.doing, strike);
        }
        if let Some(story) = &mut self.story {
            let failed = strike.map(|strike| format!(", and {strike:?}"));
            let shows = matches!(picked, Move::Cut(_)).then(|| format!(": {:?}", self.disk));
            let more = [failed, shows].map(Option::unwrap_or_default).concat();
            story.push(format!("{picked:?}{more}"));
        }
    }

    fn moves(&self, layer: &Layer) -> Vec<Move> {
        let mut moves = match self.phase {
            Phase::Off if self.checker.made() => vec![Move::Start],
            Phase::Off => vec![Move::Create, Move::Start],
            Phase::Working => vec![Move::Poll, Move::Cut(Crash::Power)],
            Phase::Resting => vec![Move::Leave, Move::Cut(Crash::Power)],
            Phase::Done => vec![Move::Cut(Crash::Power), Move::Cut(Crash::Process)],
            Phase::Over => vec![Move::Leave],
        };
        if matches!(self.phase, Phase::Working | Phase::Resting) && self.exits > 0 {
            moves.push(Move::Cut(Crash::Process));
        }
        match self.checker.node() {
            Some(_) if self.phase == Phase::Working => moves.push(Move::OfferAll),
            Some(node) if self.phase == Phase::Resting && self.events > 0 => {
                moves.push(Move::BadBytes);
                moves.extend(layer.arrivals.at(&node).iter().copied().map(Move::Take));
            }
            _ => {}
        }
        moves
    }

    fn make(&mut self, picked: Move, layer: &Layer) {
        match picked {
            Move::Create => {
                self.doing = TO_CREATE;
                self.checker.creates();
                self.program = Some(SynodProgram::create(self.identity, &mut self.io));
                self.begin();
            }
            Move::Start => {
                self.doing = TO_START;
                self.checker.starts(&self.disk);
                self.program = Some(SynodProgram::start(self.identity, &mut self.io));
                self.begin();
            }
            Move::Poll => self.poll(layer),
            Move::Cut(crash) => self.cut(crash, layer),
            Move::OfferAll => {
                let events = self.checker.node().map(|node| layer.arrivals.at(&node));
                let program = self.program.as_ref().unwrap();
                let takes = offers::takes_any(program, events.unwrap_or_default());
                self.checker.require(!takes, Rule::StoredFirst);
                self.phase = Phase::Over;
            }
            Move::BadBytes => {
                let program = self.program.as_ref().unwrap();
                let reacts = offers::reacts_to_bad_bytes(program, self.identity.me());
                self.checker.require(!reacts, Rule::OnlyOurMessages);
                self.phase = Phase::Over;
            }
            Move::Take(event) => self.take(event, layer),
            Move::Leave => self.leave(layer),
        }
    }

    /// A program was started, or has taken an event.
    fn begin(&mut self) {
        self.struck = false;
        self.phase = Phase::Working;
        self.hear();
    }

    fn take(&mut self, event: Event, layer: &Layer) {
        self.events -= 1;
        self.doing = self.checker.takes(event);
        let taken = deliver(self.program.as_mut().unwrap(), event, &mut self.io);
        self.checker.require(taken, Rule::Works);
        self.begin();
        if !self.io.is_busy() {
            // Nothing to store: the program is at rest again.
            self.poll(layer);
        }
    }

    fn poll(&mut self, layer: &Layer) {
        let program = self.program.as_mut().unwrap();
        let status = program.poll(&mut self.io);
        self.hear();
        match status {
            Status::Working => {}
            Status::Ready => self.come_to_rest(layer),
            Status::Made => {
                self.checker.has_made();
                self.phase = Phase::Done;
            }
            Status::Refused => {
                let rightly = self.disk.stored(&self.identity).is_none();
                self.checker.require(rightly, Rule::Works);
                self.phase = Phase::Over;
            }
            Status::Stopped => {
                self.checker.require(self.struck, Rule::Works);
                self.phase = Phase::Done;
            }
        }
    }

    fn come_to_rest(&mut self, layer: &Layer) {
        let rule = match self.doing {
            TO_START => Rule::FromLastStored,
            _ => Rule::OnlyStep,
        };
        let node = self.program.as_ref().unwrap().node();
        self.checker.rests(node, rule);
        let known = node.is_some_and(|node| layer.cluster.nodes().contains(node));
        self.checker.require(known, Rule::InCluster);
        self.phase = Phase::Resting;
    }

    /// What the program has sent and told since this was last called.
    fn hear(&mut self) {
        for happened in self.io.happened() {
            match happened {
                Happened::Sent(to, bytes) => self.checker.sent(to, bytes),
                Happened::Told(decree) => self.checker.told(decree),
                Happened::Started(_) | Happened::Finished(..) => {}
            }
        }
    }

    fn cut(&mut self, crash: Crash, layer: &Layer) {
        self.program = None;
        self.io.crash(crash);
        self.disk = self.io.observe();
        self.checker.crashed(&self.disk);
        if crash == Crash::Process {
            self.exits = self.exits.saturating_sub(1);
            self.phase = Phase::Off;
        } else {
            self.leave(layer);
        }
    }

    fn leave(&mut self, layer: &Layer) {
        if self.phase != Phase::Over && self.checker.broken().is_none() {
            let disk = self.io.observe();
            let at = match &self.program {
                Some(program) => At::Resting(program.clone(), disk),
                None if self.checker.made() => At::Off(disk),
                None => At::Unmade(disk),
            };
            let may_fail = self.io.may_fail();
            layer.find(&self.io, || Root { at, may_fail });
        }
        self.phase = Phase::Over;
    }
}

impl Digest for Machine {
    fn digest(&self, d: &mut Digester) {
        self.io.digest(d);
        d.add(&(&self.program, &self.checker, self.phase, self.doing));
        d.add(&(&self.disk, self.events, self.exits, self.struck));
    }
}
