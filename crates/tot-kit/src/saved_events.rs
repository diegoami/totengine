//! The events a save carries itself: the `EVNT` block a classic file holds after its cities
//! (evidence README, "Original save event trailer" and "Saves of a running scenario").
//!
//! The original plays a loaded game with these records, not with the `Events.txt` beside it, and
//! keeps in them which one-time events have happened. Only the marks and the kind of trigger are
//! read here; the names and texts are the scenario file's own.

/// One record of 276 bytes: half an event where it has an `@AND`, else a whole one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SavedEvent {
    /// Record word +0: one bit for the kind of trigger, 0 for `@INITFLAG`.
    pub trigger: u32,
    /// Record word +4.
    pub action: u32,
    /// Record word +8.
    pub modifier: u32,
    /// Record words +0x1c and +0x20: the trigger's two parties. Of a NEGOTIATION the talkers and
    /// the listeners, as the action Negotiator has left them.
    pub parties: [i32; 2],
}

impl SavedEvent {
    /// A JUSTONCE event that has happened.
    pub fn spent(&self) -> bool {
        self.action & 0x2000_0000 != 0
    }

    /// A half of an `@AND` event that has been met since the last turn start.
    pub fn active(&self) -> bool {
        self.modifier & 0xa000_0000 != 0
    }
}

/// From the scenario parameters, or where they would stand, to `EVNT`: the 340 bytes read at
/// `0x461bdc`.
const HISTORY: usize = 340;
const RECORD: usize = 276;

/// The block of a file whose scenario parameters start (or would start) at `at`. `None` when the
/// file has none, as every scenario file and a save of a game without events.
pub(crate) fn read(data: &[u8], at: usize, scenario: bool) -> Option<Vec<SavedEvent>> {
    let at = at.checked_add(HISTORY + if scenario { 100 } else { 0 })?;
    let block = data.get(at..)?.strip_prefix(b"EVNT")?;
    let (count, block) = block.split_first_chunk::<4>()?;
    let bytes = usize::try_from(u32::from_le_bytes(*count))
        .ok()?
        .checked_mul(RECORD)?;
    let word = |r: &[u8; RECORD], k: usize| u32::from_le_bytes(r[k..k + 4].try_into().unwrap());
    Some(
        block
            .get(..bytes)?
            .as_chunks::<RECORD>()
            .0
            .iter()
            .map(|r| SavedEvent {
                trigger: word(r, 0),
                action: word(r, 4),
                modifier: word(r, 8),
                parties: [word(r, 0x1c) as i32, word(r, 0x20) as i32],
            })
            .collect(),
    )
}

/// The record word +0 for a trigger's keyword, as the original's parser `0x4d3e44` sets it.
pub fn trigger_bit(keyword: &str) -> Option<u32> {
    const BITS: [(&str, u32); 14] = [
        ("UNITKILLED", 0x1),
        ("CITYTAKEN", 0x2),
        ("TURN", 0x4),
        ("TURNINTERVAL", 0x8),
        ("NEGOTIATION", 0x10),
        ("SCENARIOLOADED", 0x20),
        ("RANDOMTURN", 0x40),
        ("NOSCHISM", 0x80),
        ("RECEIVEDTECHNOLOGY", 0x100),
        ("CITYPRODUCTION", 0x200),
        ("ALPHACENTAURIARRIVAL", 0x400),
        ("CITYDESTROYED", 0x800),
        ("BRIBEUNIT", 0x1000),
        ("CHECKFLAG", 0x2000),
    ];
    BITS.iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(keyword))
        .map(|&(_, bit)| bit)
}
