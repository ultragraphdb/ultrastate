// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-13 08:10:51 UTC
// Generator:  generate-spike 0.0.0 (gen2)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 662ad9a19201, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = TRUE
// Command:    gen2 examples/paxos/paxos_simple/spec openspec/changes/add-tla-generation/spike/generator/tla/PriestBuggy.cfg openspec/changes/add-tla-generation/spike/buggy_core/src/priest.rs

//! The Synod priest: types, `step` and `init_node` from SynodPriest.tla.

/// The model's `N`.
pub const N: i32 = 3;

/// The model's `MAX_BALLOT`.
pub const MAX_BALLOT: i32 = 1;

/// The model's `MAX_DECREE`.
pub const MAX_DECREE: i32 = 1;

/// From `NO_BALLOT` (SynodPriest.tla:28).
pub const NO_BALLOT: i32 = -1;

/// From `NO_DECREE` (SynodPriest.tla:29).
pub const NO_DECREE: i32 = -1;

/// The domain `BALLOT`.
pub const BALLOT: [i32; 2] = [0, 1];

/// The domain `PRIEST`.
pub const PRIEST: [i32; 3] = [0, 1, 2];

/// An integer as a field stores it: the smallest signed type holding every value of the
/// model's integer domains, -1..=2. Expressions compute in `i32`.
pub type Int = i8;

/// A subset of a domain of at most 8 integers in `0..8`, as a bitset.
pub type Set = u8;

/// `Status` (SynodPriest.tla:32).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Status {
    /// `"idle"`.
    Idle,
    /// `"trying"`.
    Trying,
    /// `"polling"`.
    Polling,
}

/// `VoteSlot` (SynodPriest.tla:36).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct VoteSlot {
    /// `got` (SynodPriest.tla:36).
    got: bool,
    /// `bal` (SynodPriest.tla:36).
    bal: Int,
    /// `dec` (SynodPriest.tla:36).
    dec: Int,
}

impl VoteSlot {
    /// `got` (SynodPriest.tla:36).
    #[must_use]
    pub fn got(&self) -> bool {
        self.got
    }

    /// `bal` (SynodPriest.tla:36).
    #[must_use]
    pub fn bal(&self) -> i32 {
        i32::from(self.bal)
    }

    /// `dec` (SynodPriest.tla:36).
    #[must_use]
    pub fn dec(&self) -> i32 {
        i32::from(self.dec)
    }
}

/// `Node` (SynodPriest.tla:38).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Node {
    /// `me` (SynodPriest.tla:38).
    me: Int,
    /// `outcome` (SynodPriest.tla:40).
    outcome: Int,
    /// `lastTried` (SynodPriest.tla:40).
    last_tried: Int,
    /// `prevBal` (SynodPriest.tla:40).
    prev_bal: Int,
    /// `prevDec` (SynodPriest.tla:41).
    prev_dec: Int,
    /// `nextBal` (SynodPriest.tla:41).
    next_bal: Int,
    /// `status` (SynodPriest.tla:43).
    status: Status,
    /// `prevVotes` (SynodPriest.tla:43).
    prev_votes: [VoteSlot; 3],
    /// `quorum` (SynodPriest.tla:44).
    quorum: Set,
    /// `voters` (SynodPriest.tla:44).
    voters: Set,
    /// `decree` (SynodPriest.tla:44).
    decree: Int,
}

impl Node {
    /// `me` (SynodPriest.tla:38).
    #[must_use]
    pub fn me(&self) -> i32 {
        i32::from(self.me)
    }

    /// `outcome` (SynodPriest.tla:40).
    #[must_use]
    pub fn outcome(&self) -> i32 {
        i32::from(self.outcome)
    }

    /// `lastTried` (SynodPriest.tla:40).
    #[must_use]
    pub fn last_tried(&self) -> i32 {
        i32::from(self.last_tried)
    }

    /// `prevBal` (SynodPriest.tla:40).
    #[must_use]
    pub fn prev_bal(&self) -> i32 {
        i32::from(self.prev_bal)
    }

    /// `prevDec` (SynodPriest.tla:41).
    #[must_use]
    pub fn prev_dec(&self) -> i32 {
        i32::from(self.prev_dec)
    }

    /// `nextBal` (SynodPriest.tla:41).
    #[must_use]
    pub fn next_bal(&self) -> i32 {
        i32::from(self.next_bal)
    }

    /// `status` (SynodPriest.tla:43).
    #[must_use]
    pub fn status(&self) -> Status {
        self.status
    }

    /// `prevVotes` (SynodPriest.tla:43).
    #[must_use]
    pub fn prev_votes(&self) -> [VoteSlot; 3] {
        self.prev_votes
    }

    /// `quorum` (SynodPriest.tla:44).
    #[must_use]
    pub fn quorum(&self) -> Set {
        self.quorum
    }

    /// `voters` (SynodPriest.tla:44).
    #[must_use]
    pub fn voters(&self) -> Set {
        self.voters
    }

    /// `decree` (SynodPriest.tla:44).
    #[must_use]
    pub fn decree(&self) -> i32 {
        i32::from(self.decree)
    }
}

/// `LocalEvent` (SynodPriest.tla:54).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LocalEvent {
    /// `tag = "TryNewBallot"`.
    TryNewBallot {
        /// `b` (SynodPriest.tla:55).
        b: Int,
    },
    /// `tag = "SendNextBallot"`.
    SendNextBallot {
        /// `to` (SynodPriest.tla:56).
        to: Int,
    },
    /// `tag = "SendBeginBallot"`.
    SendBeginBallot {
        /// `to` (SynodPriest.tla:56).
        to: Int,
    },
    /// `tag = "SendSuccess"`.
    SendSuccess {
        /// `to` (SynodPriest.tla:56).
        to: Int,
    },
    /// `tag = "StartPolling"`.
    StartPolling {
        /// `q` (SynodPriest.tla:57).
        q: Set,
        /// `d` (SynodPriest.tla:57).
        d: Int,
    },
    /// `tag = "SendLastVote"`.
    SendLastVote,
    /// `tag = "SendVoted"`.
    SendVoted,
    /// `tag = "Succeed"`.
    Succeed,
    /// `tag = "Forget"`.
    Forget,
}

/// `Message` (SynodPriest.tla:46).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Message {
    /// `tag = "NextBallot"`.
    NextBallot {
        /// `to` (SynodPriest.tla:47).
        to: Int,
        /// `b` (SynodPriest.tla:47).
        b: Int,
    },
    /// `tag = "LastVote"`.
    LastVote {
        /// `to` (SynodPriest.tla:48).
        to: Int,
        /// `b` (SynodPriest.tla:48).
        b: Int,
        /// `pst` (SynodPriest.tla:48).
        pst: Int,
        /// `vbal` (SynodPriest.tla:49).
        vbal: Int,
        /// `vdec` (SynodPriest.tla:49).
        vdec: Int,
    },
    /// `tag = "BeginBallot"`.
    BeginBallot {
        /// `to` (SynodPriest.tla:50).
        to: Int,
        /// `b` (SynodPriest.tla:50).
        b: Int,
        /// `d` (SynodPriest.tla:50).
        d: Int,
    },
    /// `tag = "Voted"`.
    Voted {
        /// `to` (SynodPriest.tla:51).
        to: Int,
        /// `b` (SynodPriest.tla:51).
        b: Int,
        /// `pst` (SynodPriest.tla:51).
        pst: Int,
    },
    /// `tag = "Success"`.
    Success {
        /// `to` (SynodPriest.tla:52).
        to: Int,
        /// `d` (SynodPriest.tla:52).
        d: Int,
    },
}

impl Message {
    /// The number of values of `Message`.
    pub const COUNT: usize = 204;

    /// The position of `self` among all values of `Message`, in `0..Message::COUNT`: a mixed-radix
    /// number over the domains of its fields. `None` for a value outside `Message`.
    #[must_use]
    pub fn index(self) -> Option<usize> {
        let i = match self {
            Self::NextBallot { to, b } => ((0..=2).contains(&to) && (0..=1).contains(&b))
                .then_some(i32::from(to) * 2 + i32::from(b)),
            Self::LastVote {
                to,
                b,
                pst,
                vbal,
                vdec,
            } => ((0..=2).contains(&to)
                && (0..=1).contains(&b)
                && (0..=2).contains(&pst)
                && (-1..=1).contains(&vbal)
                && (-1..=1).contains(&vdec))
            .then_some(
                6 + i32::from(to) * 54
                    + i32::from(b) * 27
                    + i32::from(pst) * 9
                    + (i32::from(vbal) + 1) * 3
                    + (i32::from(vdec) + 1),
            ),
            Self::BeginBallot { to, b, d } => {
                ((0..=2).contains(&to) && (0..=1).contains(&b) && (0..=1).contains(&d))
                    .then_some(168 + i32::from(to) * 4 + i32::from(b) * 2 + i32::from(d))
            }
            Self::Voted { to, b, pst } => {
                ((0..=2).contains(&to) && (0..=1).contains(&b) && (0..=2).contains(&pst))
                    .then_some(180 + i32::from(to) * 6 + i32::from(b) * 3 + i32::from(pst))
            }
            Self::Success { to, d } => ((0..=2).contains(&to) && (0..=1).contains(&d))
                .then_some(198 + i32::from(to) * 2 + i32::from(d)),
        };
        i.and_then(|i| usize::try_from(i).ok())
    }

    /// The value of `Message` at position `i`, the inverse of `index`. `None` from `Message::COUNT` on.
    #[must_use]
    pub fn from_index(i: usize) -> Option<Self> {
        match i {
            0..=5 => Some(Self::NextBallot {
                to: digit(i, 2, 3, 0),
                b: digit(i, 1, 2, 0),
            }),
            6..=167 => {
                let r = i - 6;
                Some(Self::LastVote {
                    to: digit(r, 54, 3, 0),
                    b: digit(r, 27, 2, 0),
                    pst: digit(r, 9, 3, 0),
                    vbal: digit(r, 3, 3, -1),
                    vdec: digit(r, 1, 3, -1),
                })
            }
            168..=179 => {
                let r = i - 168;
                Some(Self::BeginBallot {
                    to: digit(r, 4, 3, 0),
                    b: digit(r, 2, 2, 0),
                    d: digit(r, 1, 2, 0),
                })
            }
            180..=197 => {
                let r = i - 180;
                Some(Self::Voted {
                    to: digit(r, 6, 3, 0),
                    b: digit(r, 3, 2, 0),
                    pst: digit(r, 1, 3, 0),
                })
            }
            198..=203 => {
                let r = i - 198;
                Some(Self::Success {
                    to: digit(r, 2, 3, 0),
                    d: digit(r, 1, 2, 0),
                })
            }
            _ => None,
        }
    }
}

/// `Event` (SynodPriest.tla:60).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Event {
    /// `tag = "TryNewBallot"`.
    TryNewBallot {
        /// `b` (SynodPriest.tla:55).
        b: Int,
    },
    /// `tag = "SendNextBallot"`.
    SendNextBallot {
        /// `to` (SynodPriest.tla:56).
        to: Int,
    },
    /// `tag = "SendBeginBallot"`.
    SendBeginBallot {
        /// `to` (SynodPriest.tla:56).
        to: Int,
    },
    /// `tag = "SendSuccess"`.
    SendSuccess {
        /// `to` (SynodPriest.tla:56).
        to: Int,
    },
    /// `tag = "StartPolling"`.
    StartPolling {
        /// `q` (SynodPriest.tla:57).
        q: Set,
        /// `d` (SynodPriest.tla:57).
        d: Int,
    },
    /// `tag = "SendLastVote"`.
    SendLastVote,
    /// `tag = "SendVoted"`.
    SendVoted,
    /// `tag = "Succeed"`.
    Succeed,
    /// `tag = "Forget"`.
    Forget,
    /// `tag = "NextBallot"`.
    NextBallot {
        /// `to` (SynodPriest.tla:47).
        to: Int,
        /// `b` (SynodPriest.tla:47).
        b: Int,
    },
    /// `tag = "LastVote"`.
    LastVote {
        /// `to` (SynodPriest.tla:48).
        to: Int,
        /// `b` (SynodPriest.tla:48).
        b: Int,
        /// `pst` (SynodPriest.tla:48).
        pst: Int,
        /// `vbal` (SynodPriest.tla:49).
        vbal: Int,
        /// `vdec` (SynodPriest.tla:49).
        vdec: Int,
    },
    /// `tag = "BeginBallot"`.
    BeginBallot {
        /// `to` (SynodPriest.tla:50).
        to: Int,
        /// `b` (SynodPriest.tla:50).
        b: Int,
        /// `d` (SynodPriest.tla:50).
        d: Int,
    },
    /// `tag = "Voted"`.
    Voted {
        /// `to` (SynodPriest.tla:51).
        to: Int,
        /// `b` (SynodPriest.tla:51).
        b: Int,
        /// `pst` (SynodPriest.tla:51).
        pst: Int,
    },
    /// `tag = "Success"`.
    Success {
        /// `to` (SynodPriest.tla:52).
        to: Int,
        /// `d` (SynodPriest.tla:52).
        d: Int,
    },
}

impl From<LocalEvent> for Event {
    fn from(x: LocalEvent) -> Self {
        match x {
            LocalEvent::TryNewBallot { b } => Event::TryNewBallot { b },
            LocalEvent::SendNextBallot { to } => Event::SendNextBallot { to },
            LocalEvent::SendBeginBallot { to } => Event::SendBeginBallot { to },
            LocalEvent::SendSuccess { to } => Event::SendSuccess { to },
            LocalEvent::StartPolling { q, d } => Event::StartPolling { q, d },
            LocalEvent::SendLastVote => Event::SendLastVote,
            LocalEvent::SendVoted => Event::SendVoted,
            LocalEvent::Succeed => Event::Succeed,
            LocalEvent::Forget => Event::Forget,
        }
    }
}

impl From<Message> for Event {
    fn from(x: Message) -> Self {
        match x {
            Message::NextBallot { to, b } => Event::NextBallot { to, b },
            Message::LastVote {
                to,
                b,
                pst,
                vbal,
                vdec,
            } => Event::LastVote {
                to,
                b,
                pst,
                vbal,
                vdec,
            },
            Message::BeginBallot { to, b, d } => Event::BeginBallot { to, b, d },
            Message::Voted { to, b, pst } => Event::Voted { to, b, pst },
            Message::Success { to, d } => Event::Success { to, d },
        }
    }
}

/// `NodeOut` (SynodPriest.tla:96).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NodeOut {
    /// `node` (SynodPriest.tla:96).
    node: Node,
    /// `out` (SynodPriest.tla:96).
    out: Option<Message>,
}

impl NodeOut {
    /// `node` (SynodPriest.tla:96).
    #[must_use]
    pub fn node(&self) -> Node {
        self.node
    }

    /// `out` (SynodPriest.tla:96).
    #[must_use]
    pub fn out(&self) -> Option<Message> {
        self.out
    }
}

/// From `Owner` (SynodPriest.tla:69).
fn owner(b: i32) -> i32 {
    b.rem_euclid(N)
}

/// From `NoVote` (SynodPriest.tla:35).
fn no_vote() -> VoteSlot {
    VoteSlot {
        got: false,
        bal: narrow(NO_BALLOT),
        dec: narrow(NO_DECREE),
    }
}

/// From `Blank` (SynodPriest.tla:100).
fn blank(s: Node) -> Node {
    {
        let mut r = s;
        r.status = Status::Idle;
        r.prev_votes = PRIEST.map(|_| no_vote());
        r.quorum = 0;
        r.voters = 0;
        r.decree = narrow(NO_DECREE);
        r
    }
}

/// From `Quiet` (SynodPriest.tla:96).
fn quiet(s: Node) -> NodeOut {
    NodeOut { node: s, out: None }
}

/// From the arm `e.tag = "TryNewBallot"` of `Step` (SynodPriest.tla:104).
fn step_try_new_ballot(s: Node, e_b: Int) -> NodeOut {
    if (e_b > s.last_tried) && (owner(i32::from(e_b)) == i32::from(s.me)) {
        quiet({
            let mut r = blank(s);
            r.last_tried = e_b;
            r.status = Status::Trying;
            r
        })
    } else {
        quiet(s)
    }
}

/// From `Send` (SynodPriest.tla:97).
fn send(s: Node, m: Message) -> NodeOut {
    NodeOut {
        node: s,
        out: Some(m),
    }
}

/// From the arm `e.tag = "SendNextBallot"` of `Step` (SynodPriest.tla:108).
fn step_send_next_ballot(s: Node, e_to: Int) -> NodeOut {
    if (s.status == Status::Trying) && (i32::from(s.last_tried) != NO_BALLOT) {
        send(
            s,
            Message::NextBallot {
                to: e_to,
                b: s.last_tried,
            },
        )
    } else {
        quiet(s)
    }
}

/// From the arm `e.tag = "NextBallot"` of `Step` (SynodPriest.tla:112).
fn step_next_ballot(s: Node, e_b: Int) -> NodeOut {
    if e_b >= s.next_bal {
        quiet({
            let mut r = s;
            r.next_bal = e_b;
            r
        })
    } else {
        quiet(s)
    }
}

/// From the arm `e.tag = "SendLastVote"` of `Step` (SynodPriest.tla:115).
fn step_send_last_vote(s: Node) -> NodeOut {
    if s.next_bal > s.prev_bal {
        send(
            s,
            Message::LastVote {
                to: narrow(owner(i32::from(s.next_bal))),
                b: s.next_bal,
                pst: s.me,
                vbal: s.prev_bal,
                vdec: s.prev_dec,
            },
        )
    } else {
        quiet(s)
    }
}

/// From the arm `e.tag = "LastVote"` of `Step` (SynodPriest.tla:121).
fn step_last_vote(s: Node, e_b: Int, e_pst: Int, e_vbal: Int, e_vdec: Int) -> NodeOut {
    if (s.status == Status::Trying) && (e_b == s.last_tried) {
        quiet({
            let mut r = s;
            if let Some(slot) = usize::try_from(e_pst)
                .ok()
                .and_then(|i| r.prev_votes.get_mut(i))
            {
                *slot = VoteSlot {
                    got: true,
                    bal: e_vbal,
                    dec: e_vdec,
                };
            }
            r
        })
    } else {
        quiet(s)
    }
}

/// From `IsMajority` (SynodPriest.tla:71).
fn is_majority(q: Set) -> bool {
    (2 * card(q)) > N
}

/// From `Senders` (SynodPriest.tla:74).
fn senders(s: Node) -> Set {
    PRIEST
        .iter()
        .copied()
        .filter(|&p| at(&s.prev_votes, p).got)
        .fold(0, |acc, x| acc | bit(x))
}

/// From `HasBal` (SynodPriest.tla:77).
fn has_bal(s: Node, p: i32) -> bool {
    at(&s.prev_votes, p).got && (i32::from(at(&s.prev_votes, p).bal) != NO_BALLOT)
}

/// From `MaxVoteBal` (SynodPriest.tla:80).
fn max_vote_bal(s: Node) -> i32 {
    if PRIEST.iter().copied().any(|p| has_bal(s, p)) {
        witness(BALLOT.iter().copied().find(|&x| {
            PRIEST
                .iter()
                .copied()
                .any(|p| has_bal(s, p) && (i32::from(at(&s.prev_votes, p).bal) == x))
                && PRIEST
                    .iter()
                    .copied()
                    .all(|p| !has_bal(s, p) || (i32::from(at(&s.prev_votes, p).bal) <= x))
        }))
    } else {
        NO_BALLOT
    }
}

/// From `MaxVoteDec` (SynodPriest.tla:89).
fn max_vote_dec(s: Node) -> i32 {
    let max_vote_bal_value = max_vote_bal(s);
    if max_vote_bal_value == NO_BALLOT {
        NO_DECREE
    } else {
        i32::from(
            at(
                &s.prev_votes,
                witness(PRIEST.iter().copied().find(|&p| {
                    has_bal(s, p) && (i32::from(at(&s.prev_votes, p).bal) == max_vote_bal_value)
                })),
            )
            .dec,
        )
    }
}

/// From the arm `e.tag = "StartPolling"` of `Step` (SynodPriest.tla:126).
fn step_start_polling(s: Node, e_q: Set, e_d: Int) -> NodeOut {
    let max_vote_dec_value = max_vote_dec(s);
    if (s.status == Status::Trying) && is_majority(e_q) && (e_q & !senders(s) == 0) {
        quiet({
            let mut r = s;
            r.status = Status::Polling;
            r.quorum = e_q;
            r.voters = 0;
            r.decree = narrow(if max_vote_dec_value == NO_DECREE {
                i32::from(e_d)
            } else {
                max_vote_dec_value
            });
            r
        })
    } else {
        quiet(s)
    }
}

/// From the arm `e.tag = "SendBeginBallot"` of `Step` (SynodPriest.tla:135).
fn step_send_begin_ballot(s: Node, e_to: Int) -> NodeOut {
    if ((s.status == Status::Polling) && bit_in(i32::from(e_to), s.quorum))
        && ((i32::from(s.last_tried) != NO_BALLOT) && (i32::from(s.decree) != NO_DECREE))
    {
        send(
            s,
            Message::BeginBallot {
                to: e_to,
                b: s.last_tried,
                d: s.decree,
            },
        )
    } else {
        quiet(s)
    }
}

/// From the arm `e.tag = "BeginBallot"` of `Step` (SynodPriest.tla:141).
fn step_begin_ballot(s: Node, e_b: Int, e_d: Int) -> NodeOut {
    if e_b > s.prev_bal {
        quiet({
            let mut r = s;
            r.prev_bal = e_b;
            r.prev_dec = e_d;
            r
        })
    } else {
        quiet(s)
    }
}

/// From the arm `e.tag = "SendVoted"` of `Step` (SynodPriest.tla:145).
fn step_send_voted(s: Node) -> NodeOut {
    if i32::from(s.prev_bal) != NO_BALLOT {
        send(
            s,
            Message::Voted {
                to: narrow(owner(i32::from(s.prev_bal))),
                b: s.prev_bal,
                pst: s.me,
            },
        )
    } else {
        quiet(s)
    }
}

/// From the arm `e.tag = "Voted"` of `Step` (SynodPriest.tla:150).
fn step_voted(s: Node, e_b: Int, e_pst: Int) -> NodeOut {
    if (s.status == Status::Polling) && (e_b == s.last_tried) {
        quiet({
            let mut r = s;
            let old = r.voters;
            r.voters = old | bit(i32::from(e_pst));
            r
        })
    } else {
        quiet(s)
    }
}

/// From the arm `e.tag = "Succeed"` of `Step` (SynodPriest.tla:154).
fn step_succeed(s: Node) -> NodeOut {
    if ((s.status == Status::Polling) && (i32::from(s.outcome) == NO_DECREE))
        && ((s.quorum & !s.voters == 0) && (i32::from(s.decree) != NO_DECREE))
    {
        quiet({
            let mut r = s;
            r.outcome = s.decree;
            r
        })
    } else {
        quiet(s)
    }
}

/// From the arm `e.tag = "SendSuccess"` of `Step` (SynodPriest.tla:159).
fn step_send_success(s: Node, e_to: Int) -> NodeOut {
    if i32::from(s.outcome) != NO_DECREE {
        send(
            s,
            Message::Success {
                to: e_to,
                d: s.outcome,
            },
        )
    } else {
        quiet(s)
    }
}

/// From the arm `e.tag = "Success"` of `Step` (SynodPriest.tla:163).
fn step_success(s: Node, e_d: Int) -> NodeOut {
    if i32::from(s.outcome) == NO_DECREE {
        quiet({
            let mut r = s;
            r.outcome = e_d;
            r
        })
    } else {
        quiet(s)
    }
}

/// From the arm `e.tag = "Forget"` of `Step` (SynodPriest.tla:166).
fn step_forget(s: Node) -> NodeOut {
    quiet(blank(s))
}

/// From `Step` (SynodPriest.tla:103).
#[must_use]
pub fn step(s: Node, e: Event) -> NodeOut {
    match e {
        Event::TryNewBallot { b: e_b } => step_try_new_ballot(s, e_b),
        Event::SendNextBallot { to: e_to } => step_send_next_ballot(s, e_to),
        Event::NextBallot { b: e_b, .. } => step_next_ballot(s, e_b),
        Event::SendLastVote => step_send_last_vote(s),
        Event::LastVote {
            b: e_b,
            pst: e_pst,
            vbal: e_vbal,
            vdec: e_vdec,
            ..
        } => step_last_vote(s, e_b, e_pst, e_vbal, e_vdec),
        Event::StartPolling { q: e_q, d: e_d } => step_start_polling(s, e_q, e_d),
        Event::SendBeginBallot { to: e_to } => step_send_begin_ballot(s, e_to),
        Event::BeginBallot { b: e_b, d: e_d, .. } => step_begin_ballot(s, e_b, e_d),
        Event::SendVoted => step_send_voted(s),
        Event::Voted {
            b: e_b, pst: e_pst, ..
        } => step_voted(s, e_b, e_pst),
        Event::Succeed => step_succeed(s),
        Event::SendSuccess { to: e_to } => step_send_success(s, e_to),
        Event::Success { d: e_d, .. } => step_success(s, e_d),
        Event::Forget => step_forget(s),
    }
}

/// From `InitNode` (SynodPriest.tla:62).
#[must_use]
pub fn init_node(p: i32) -> Node {
    Node {
        me: narrow(p),
        outcome: narrow(NO_DECREE),
        last_tried: narrow(NO_BALLOT),
        prev_bal: narrow(NO_BALLOT),
        prev_dec: narrow(NO_DECREE),
        next_bal: narrow(NO_BALLOT),
        status: Status::Idle,
        prev_votes: PRIEST.map(|_| no_vote()),
        quorum: 0,
        voters: 0,
        decree: narrow(NO_DECREE),
    }
}

/// The values of `LocalEvent` (SynodPriest.tla:54).
pub const LOCAL_EVENT: [Event; 31] = [
    Event::TryNewBallot { b: 0 },
    Event::TryNewBallot { b: 1 },
    Event::SendNextBallot { to: 0 },
    Event::SendNextBallot { to: 1 },
    Event::SendNextBallot { to: 2 },
    Event::SendBeginBallot { to: 0 },
    Event::SendBeginBallot { to: 1 },
    Event::SendBeginBallot { to: 2 },
    Event::SendSuccess { to: 0 },
    Event::SendSuccess { to: 1 },
    Event::SendSuccess { to: 2 },
    Event::StartPolling { q: 0, d: 0 },
    Event::StartPolling { q: 0, d: 1 },
    Event::StartPolling { q: 1, d: 0 },
    Event::StartPolling { q: 1, d: 1 },
    Event::StartPolling { q: 2, d: 0 },
    Event::StartPolling { q: 2, d: 1 },
    Event::StartPolling { q: 3, d: 0 },
    Event::StartPolling { q: 3, d: 1 },
    Event::StartPolling { q: 4, d: 0 },
    Event::StartPolling { q: 4, d: 1 },
    Event::StartPolling { q: 5, d: 0 },
    Event::StartPolling { q: 5, d: 1 },
    Event::StartPolling { q: 6, d: 0 },
    Event::StartPolling { q: 6, d: 1 },
    Event::StartPolling { q: 7, d: 0 },
    Event::StartPolling { q: 7, d: 1 },
    Event::SendLastVote,
    Event::SendVoted,
    Event::Succeed,
    Event::Forget,
];

/// `x` as a field stores it. T3 proves that every stored value lies in its domain, so the
/// fallback is never taken.
fn narrow(x: i32) -> Int {
    debug_assert!(Int::try_from(x).is_ok(), "a value of its domain (T3)");
    Int::try_from(x).unwrap_or(Int::MIN)
}

/// The set `{x}`; empty for an `x` no `Set` holds.
fn bit(x: i32) -> Set {
    let one: Set = 1;
    u32::try_from(x)
        .ok()
        .and_then(|x| one.checked_shl(x))
        .unwrap_or(0)
}

/// `x \in s`.
fn bit_in(x: i32, s: Set) -> bool {
    (bit(x) & s) != 0
}

/// `Cardinality(s)`.
fn card(s: Set) -> i32 {
    i32::try_from(s.count_ones()).unwrap_or(i32::MAX)
}

/// The value of a field at mixed-radix position `r`: digit `r / radix % len`, from `lo`.
fn digit(r: usize, radix: usize, len: usize, lo: i32) -> Int {
    narrow(lo + i32::try_from(r / radix % len).unwrap_or(0))
}

/// The value a CHOOSE found. T3 proves that every CHOOSE has a witness, so the fallback is
/// never taken.
fn witness(found: Option<i32>) -> i32 {
    debug_assert!(found.is_some(), "CHOOSE has a witness (T3)");
    found.unwrap_or(0)
}

/// `a[i]` for a function over `0..L`. T3 proves that every application lies in its domain;
/// the clamp keeps the read total.
#[expect(
    clippy::indexing_slicing,
    reason = "the index is clamped to 0..L, and L > 0 holds at compile time"
)]
fn at<T: Copy, const L: usize>(a: &[T; L], i: i32) -> T {
    const { assert!(L > 0) };
    a[usize::try_from(i).unwrap_or(0).min(L - 1)]
}
