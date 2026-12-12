// SPDX-License-Identifier: GPL-3.0-or-later
//! The session's shared records read back from other processes, the
//! parsers alone, without the loader (ADR-0112, ADR-0193 rule 8, round
//! three), so the fuzz target `session_records` reaches them:
//!
//! - a named queue's request, as a writer sends it to the owner's socket
//!   (`queue_remote.rs`, ADR-0172);
//! - a thread directory's record (`p-<pid>` / `r-<pid>-<seq>`,
//!   `session_threads.rs`) and the start time in a `/proc/<pid>/stat` line.
//!
//! Everything here comes from another process and is checked as hostile.

/// A named queue's request operations.
pub const OP_WRITE: u8 = 1;
pub const OP_QUERY: u8 = 2;
/// A request's fixed part: the operation, four words, the name's length.
pub const REQUEST_HEAD: usize = 1 + 4 * 4 + 2;
/// Named queues' names begin so (`DosCreateQueue`).
pub const QUEUE_NAME_PREFIX: &str = "\\QUEUES\\";
/// The longest queue name.
pub const MAX_QUEUE_NAME: usize = 260;

/// Whether `name` is a named queue's name: the prefix, something after it,
/// within the bound, on one line.
pub fn valid_queue_name(name: &str) -> bool {
    name.starts_with(QUEUE_NAME_PREFIX) && name.len() > QUEUE_NAME_PREFIX.len() && name.len() <= MAX_QUEUE_NAME
        && !name.contains(['\n', '\r'])
}

/// A request: what a writer asks of an owner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueueRequest {
    pub op: u8,
    pub event: u32,
    pub len: u32,
    pub addr: u32,
    pub priority: u32,
    pub name: String,
}

impl QueueRequest {
    pub fn encode(&self) -> Vec<u8> {
        let mut b = vec![self.op];
        for v in [self.event, self.len, self.addr, self.priority] { b.extend_from_slice(&v.to_le_bytes()); }
        b.extend_from_slice(&(self.name.len() as u16).to_le_bytes());
        b.extend_from_slice(self.name.as_bytes());
        b
    }

    /// A request read from a writer (checked: it is the other process's).
    pub fn decode(b: &[u8]) -> Option<QueueRequest> {
        if b.len() < REQUEST_HEAD { return None; }
        let word = |i: usize| u32::from_le_bytes([b[1 + 4 * i], b[2 + 4 * i], b[3 + 4 * i], b[4 + 4 * i]]);
        let n = u16::from_le_bytes([b[17], b[18]]) as usize;
        if b.len() != REQUEST_HEAD + n || n > MAX_QUEUE_NAME { return None; }
        let name = std::str::from_utf8(&b[REQUEST_HEAD..]).ok()?.to_string();
        if ![OP_WRITE, OP_QUERY].contains(&b[0]) || !valid_queue_name(&name) { return None; }
        Some(QueueRequest { op: b[0], event: word(0), len: word(1), addr: word(2), priority: word(3), name })
    }
}

/// The longest thread-directory record.
pub const MAX_RECORD: usize = 64;
/// The highest Linux pid (`pid_max`'s ceiling).
pub const PID_MAX: u32 = 4_194_304;

/// A thread-directory record: whose (host pid and start time), how many
/// threads, and the OS/2 process id it stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThreadRecord {
    pub pid: u32,
    pub start: u64,
    pub threads: u32,
    pub os2pid: u32,
}

impl ThreadRecord {
    pub fn encode(&self) -> String {
        format!("{} {} {} {}\n", self.pid, self.start, self.threads, self.os2pid)
    }

    /// A record read from the directory, within `max_threads` and
    /// `max_process_id` (the session's bounds).
    pub fn decode(bytes: &[u8], max_threads: u32, max_process_id: u32) -> Option<ThreadRecord> {
        if bytes.len() > MAX_RECORD { return None; }
        let text = std::str::from_utf8(bytes).ok()?.strip_suffix('\n')?;
        let mut parts = text.split(' ');
        fn num(s: Option<&str>) -> Option<&str> {
            s.filter(|s| !s.is_empty() && s.len() <= 20 && s.bytes().all(|b| b.is_ascii_digit()))
        }
        let pid: u32 = num(parts.next())?.parse().ok()?;
        let start: u64 = num(parts.next())?.parse().ok()?;
        let threads: u32 = num(parts.next())?.parse().ok()?;
        let os2pid: u32 = num(parts.next())?.parse().ok()?;
        if parts.next().is_some() || pid == 0 || pid > PID_MAX || threads > max_threads || os2pid > max_process_id {
            return None;
        }
        Some(ThreadRecord { pid, start, threads, os2pid })
    }
}

/// The start time in a `/proc/<pid>/stat` line, `None` for a zombie or a
/// malformed line.
pub fn parse_stat(stat: &[u8]) -> Option<u64> {
    let close = stat.iter().rposition(|&b| b == b')')?;
    let mut fields = stat[close + 1..].split(u8::is_ascii_whitespace).filter(|f| !f.is_empty());
    let state = fields.next()?;
    if matches!(state, b"Z" | b"X" | b"x") { return None; }
    // Fields 4 … 22 of the line; the start time is the 22nd.
    let start = fields.nth(18)?;
    std::str::from_utf8(start).ok()?.parse().ok()
}


// ── Shared semaphore slots (`shared_sem.rs`, ADR-0050) ──────────────────
//
// A slot of the session's semaphore segment, which every process of the
// session writes: decoded alone here (round four), so the fuzz target
// reaches it. `shared_sem.rs` keeps the segment and re-exports these.

/// The bit that marks a shared semaphore's handle (`shared_sem.rs`).
pub const SHARED_SEM_BIT: u32 = 0x8000_0000;
/// Semaphores a segment holds (a handle's low 16 bits).
pub const MAX_SHARED_SEMS: usize = 65536;
/// `\SEM32\`: 32-bit named semaphores (constants.rs's; a test holds them equal).
pub const SEM32_PREFIX: &str = "\\SEM32\\";
/// Semaphores in one muxwait list.
pub const MAX_MUXWAIT_SEMS: usize = 64;
/// An event semaphore's most posts.
pub const MAX_EVENT_POSTS: u32 = 65535;
/// A semaphore's most opens by one process.
pub const MAX_SEM_OPENS: u32 = 65535;
/// A mutex's most requests by its owner.
pub const MAX_SEM_REQUESTS: u32 = 65535;
/// `DosCreateMuxWaitSem`'s flags.
pub const DC_SEM_SHARED: u32 = 0x01;
pub const DCMW_WAIT_ANY: u32 = 0x02;
pub const DCMW_WAIT_ALL: u32 = 0x04;

/// A process: pid and start time (`session_threads.rs`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Identity {
    pub pid: u32,
    pub start: u64,
}

/// The kind of a semaphore handle (`ipc.rs`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SemKind {
    Event,
    Mutex,
    MuxWait,
    /// An OS/2 1.x system semaphore (`\SEM\…`, 16-bit programs; `sem16.rs`).
    Sys16,
}

/// One `SEMRECORD` of a muxwait list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MuxWaitRecord {
    pub hsem: u32,
    pub user: u32,
}

/// Whether `attr` is a muxwait list's: exactly one of `DCMW_WAIT_ANY` /
/// `DCMW_WAIT_ALL`, beside `DC_SEM_SHARED` (as `ipc::check_mux_attr`).
pub fn mux_attr_ok(attr: u32) -> bool {
    attr & !(DC_SEM_SHARED | DCMW_WAIT_ANY | DCMW_WAIT_ALL) == 0
        && matches!(attr & (DCMW_WAIT_ANY | DCMW_WAIT_ALL), DCMW_WAIT_ANY | DCMW_WAIT_ALL)
}

/// Whether `h` could be a shared semaphore's handle.
pub fn is_shared_slot(h: u32) -> bool {
    h & SHARED_SEM_BIT != 0 && ((h & 0xFFFF) as usize) < MAX_SHARED_SEMS
}

pub const SLOT_BYTES: usize = 4096;

/// The longest semaphore name, `\SEM32\` included.
pub const MAX_NAME: usize = 255;
pub const NAME_AT: usize = 56;
pub const OPENERS_AT: usize = NAME_AT + 256;
pub const OPENER_BYTES: usize = 24;
/// A muxwait list's `SEMRECORD`s (handle and user value), at the slot's end.
pub const RECORD_BYTES: usize = 8;
pub const RECORDS_AT: usize = SLOT_BYTES - MAX_MUXWAIT_SEMS * RECORD_BYTES;
/// Processes one semaphore records as having it open (136): what fits
/// between the name and the muxwait list.
pub const MAX_OPENERS: usize = (RECORDS_AT - OPENERS_AT) / OPENER_BYTES;
const _: () = assert!(OPENERS_AT + MAX_OPENERS * OPENER_BYTES <= RECORDS_AT);
const _: () = assert!(MAX_SHARED_SEMS <= 0x1_0000);
pub const KIND_FREE: u32 = 0;
pub const KIND_EVENT: u32 = 1;
pub const KIND_MUTEX: u32 = 2;
pub const KIND_MUXWAIT: u32 = 3;
pub const KIND_SYS16: u32 = 4;
/// The name prefix of OS/2 1.x system semaphores.
pub const SEM16_PREFIX: &str = "\\SEM\\";

/// A process of the session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Proc {
    pub os2pid: u32,
    pub host: Identity,
}

/// A mutex owner: the process and its thread.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Owner {
    pub proc: Proc,
    pub tid: u32,
}

/// What a semaphore is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    Event { post_count: u32 },
    Mutex {
        owner: Option<Owner>,
        /// Requests less releases by the owner.
        count: u32,
        /// The owner ended without releasing it: its OS/2 process and thread.
        died: Option<(u32, u32)>,
    },
    /// A muxwait list of shared semaphores of one kind (`None` while it is
    /// empty); `DCMW_WAIT_ALL` is in the slot's flags.
    MuxWait { records: Vec<MuxWaitRecord>, list: Option<SemKind> },
    /// An OS/2 1.x system semaphore (`sem16.rs`): set or clear; an
    /// exclusive one (`attr` 0, `CSEM_PRIVATE`) also has an owner, who may
    /// request it again (`count`), and an owner that ended (`died`).
    Sys16 { set: bool, owner: Option<Owner>, count: u32, died: Option<(u32, u32)> },
}

/// One semaphore of the segment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slot {
    pub generation_no: u32,
    pub attr: u32,
    pub name: Option<String>,
    pub state: State,
    /// Who has it open, and how often.
    pub openers: Vec<(Proc, u32)>,
}

pub fn get_u32(b: &[u8], at: usize) -> u32 { u32::from_le_bytes(b[at..at + 4].try_into().unwrap()) }
pub fn get_u64(b: &[u8], at: usize) -> u64 { u64::from_le_bytes(b[at..at + 8].try_into().unwrap()) }
pub fn put_u32(b: &mut [u8], at: usize, v: u32) { b[at..at + 4].copy_from_slice(&v.to_le_bytes()); }
pub fn put_u64(b: &mut [u8], at: usize, v: u64) { b[at..at + 8].copy_from_slice(&v.to_le_bytes()); }

/// Whether `name` is an upper-case `\SEM32\…` name within the bounds.
pub fn valid_name(name: &str) -> bool {
    let prefix = if name.starts_with(SEM32_PREFIX) { SEM32_PREFIX } else { SEM16_PREFIX };
    name.len() <= MAX_NAME && name.len() > prefix.len() && name.starts_with(prefix)
        && name.to_ascii_uppercase() == name && !name.chars().any(char::is_control)
}

impl Slot {
    /// The slot in `b` (`None`: free or malformed).
    pub fn decode(b: &[u8; SLOT_BYTES]) -> Option<Slot> {
        let kind = get_u32(b, 0);
        let generation_no = get_u32(b, 4);
        let attr = get_u32(b, 8);
        let state = match kind {
            KIND_EVENT => {
                let post_count = get_u32(b, 12);
                if post_count > MAX_EVENT_POSTS { return None; }
                State::Event { post_count }
            }
            KIND_MUTEX => {
                let (pid, tid, host_pid, count, start) =
                    (get_u32(b, 16), get_u32(b, 20), get_u32(b, 24), get_u32(b, 28), get_u64(b, 32));
                let owner = (pid != 0).then_some(Owner {
                    proc: Proc { os2pid: pid, host: Identity { pid: host_pid, start } }, tid,
                });
                let died = (get_u32(b, 40) != 0).then(|| (get_u32(b, 40), get_u32(b, 44)));
                if owner.is_some() != (count > 0) || (owner.is_some() && died.is_some())
                    || count > MAX_SEM_REQUESTS { return None; }
                State::Mutex { owner, count, died }
            }
            KIND_SYS16 => {
                let (pid, tid, host_pid, count, start) =
                    (get_u32(b, 16), get_u32(b, 20), get_u32(b, 24), get_u32(b, 28), get_u64(b, 32));
                let owner = (pid != 0).then_some(Owner {
                    proc: Proc { os2pid: pid, host: Identity { pid: host_pid, start } }, tid,
                });
                let died = (get_u32(b, 40) != 0).then(|| (get_u32(b, 40), get_u32(b, 44)));
                let set = match get_u32(b, 12) { 0 => false, 1 => true, _ => return None };
                if owner.is_some() != (count > 0) || count > MAX_SEM_REQUESTS { return None; }
                State::Sys16 { set, owner, count, died }
            }
            KIND_MUXWAIT => {
                if !mux_attr_ok(attr) { return None; }
                let n = get_u32(b, 12) as usize;
                let list = match get_u32(b, 16) {
                    0 => None,
                    KIND_EVENT => Some(SemKind::Event),
                    KIND_MUTEX => Some(SemKind::Mutex),
                    _ => return None,
                };
                if n > MAX_MUXWAIT_SEMS || (n == 0) != list.is_none() { return None; }
                let records: Vec<MuxWaitRecord> = (0..n).map(|i| {
                    let at = RECORDS_AT + i * RECORD_BYTES;
                    MuxWaitRecord { hsem: get_u32(b, at), user: get_u32(b, at + 4) }
                }).collect();
                let bad = |(i, r): (usize, &MuxWaitRecord)| !is_shared_slot(r.hsem)
                    || records[..i].iter().any(|o| o.hsem == r.hsem);
                if records.iter().enumerate().any(bad) { return None; }
                State::MuxWait { records, list }
            }
            _ => return None,
        };
        let name_len = get_u32(b, 48) as usize;
        let name = if name_len == 0 { None } else {
            if name_len > MAX_NAME { return None; }
            let n = std::str::from_utf8(&b[NAME_AT..NAME_AT + name_len]).ok()?;
            if !valid_name(n) { return None; }
            Some(n.to_string())
        };
        let n = get_u32(b, 52) as usize;
        if n == 0 || n > MAX_OPENERS { return None; }
        let mut openers = Vec::with_capacity(n);
        for i in 0..n {
            let at = OPENERS_AT + i * OPENER_BYTES;
            let proc = Proc {
                os2pid: get_u32(b, at),
                host: Identity { pid: get_u32(b, at + 4), start: get_u64(b, at + 8) },
            };
            let count = get_u32(b, at + 16);
            if count == 0 || count > MAX_SEM_OPENS || openers.iter().any(|(p, _): &(Proc, u32)| p.os2pid == proc.os2pid) {
                return None;
            }
            openers.push((proc, count));
        }
        Some(Slot { generation_no, attr, name, state, openers })
    }

    pub fn encode(&self) -> [u8; SLOT_BYTES] {
        let mut b = [0u8; SLOT_BYTES];
        put_u32(&mut b, 4, self.generation_no);
        put_u32(&mut b, 8, self.attr);
        match &self.state {
            State::Event { post_count } => {
                put_u32(&mut b, 0, KIND_EVENT);
                put_u32(&mut b, 12, *post_count);
            }
            State::Mutex { owner, count, died } => {
                put_u32(&mut b, 0, KIND_MUTEX);
                if let Some(o) = owner {
                    put_u32(&mut b, 16, o.proc.os2pid);
                    put_u32(&mut b, 20, o.tid);
                    put_u32(&mut b, 24, o.proc.host.pid);
                    put_u64(&mut b, 32, o.proc.host.start);
                }
                put_u32(&mut b, 28, *count);
                if let Some((pid, tid)) = died {
                    put_u32(&mut b, 40, *pid);
                    put_u32(&mut b, 44, *tid);
                }
            }
            State::Sys16 { set, owner, count, died } => {
                put_u32(&mut b, 0, KIND_SYS16);
                put_u32(&mut b, 12, u32::from(*set));
                if let Some(o) = owner {
                    put_u32(&mut b, 16, o.proc.os2pid);
                    put_u32(&mut b, 20, o.tid);
                    put_u32(&mut b, 24, o.proc.host.pid);
                    put_u64(&mut b, 32, o.proc.host.start);
                }
                put_u32(&mut b, 28, *count);
                if let Some((pid, tid)) = died {
                    put_u32(&mut b, 40, *pid);
                    put_u32(&mut b, 44, *tid);
                }
            }
            State::MuxWait { records, list } => {
                put_u32(&mut b, 0, KIND_MUXWAIT);
                put_u32(&mut b, 12, records.len() as u32);
                put_u32(&mut b, 16, match list {
                    Some(SemKind::Event) => KIND_EVENT,
                    Some(SemKind::Mutex) => KIND_MUTEX,
                    _ => 0,
                });
                for (i, r) in records.iter().enumerate() {
                    put_u32(&mut b, RECORDS_AT + i * RECORD_BYTES, r.hsem);
                    put_u32(&mut b, RECORDS_AT + i * RECORD_BYTES + 4, r.user);
                }
            }
        }
        if let Some(n) = &self.name {
            put_u32(&mut b, 48, n.len() as u32);
            b[NAME_AT..NAME_AT + n.len()].copy_from_slice(n.as_bytes());
        }
        put_u32(&mut b, 52, self.openers.len() as u32);
        for (i, (p, count)) in self.openers.iter().enumerate() {
            let at = OPENERS_AT + i * OPENER_BYTES;
            put_u32(&mut b, at, p.os2pid);
            put_u32(&mut b, at + 4, p.host.pid);
            put_u64(&mut b, at + 8, p.host.start);
            put_u32(&mut b, at + 16, *count);
        }
        b
    }


}

#[cfg(test)]
mod tests {

    /// The slots' copies of Warpine's constants are the same values, and
    /// their attribute check is `ipc::check_mux_attr`'s (round four).
    #[test]
    fn the_slot_constants_are_warpines() {
        use super::super::constants as c;
        assert_eq!((SEM32_PREFIX, MAX_MUXWAIT_SEMS, MAX_EVENT_POSTS, MAX_SEM_OPENS, MAX_SEM_REQUESTS),
                   (c::SEM32_PREFIX, c::MAX_MUXWAIT_SEMS, c::MAX_EVENT_POSTS, c::MAX_SEM_OPENS, c::MAX_SEM_REQUESTS));
        assert_eq!((DC_SEM_SHARED, DCMW_WAIT_ANY, DCMW_WAIT_ALL), (c::DC_SEM_SHARED, c::DCMW_WAIT_ANY, c::DCMW_WAIT_ALL));
        assert_eq!((SHARED_SEM_BIT, MAX_SHARED_SEMS), (super::super::shared_sem::SHARED_SEM_BIT, super::super::shared_sem::MAX_SHARED_SEMS));
        for attr in 0..64 {
            assert_eq!(mux_attr_ok(attr), super::super::ipc::check_mux_attr(attr).is_ok(), "{attr:#x}");
        }
    }

    /// A slot that decodes encodes to bytes that decode to it again.
    #[test]
    fn slots_round_trip() {
        let s = Slot { generation_no: 3, attr: 0, name: Some("\\SEM32\\X".into()),
                       state: State::Event { post_count: 2 },
                       openers: vec![(Proc { os2pid: 5, host: Identity { pid: 99, start: 7 } }, 1)] };
        assert_eq!(Slot::decode(&s.encode()), Some(s));
        assert_eq!(Slot::decode(&[0u8; SLOT_BYTES]), None, "free");
    }

    use super::*;

    #[test]
    fn queue_requests_round_trip_and_refuse_junk() {
        let r = QueueRequest { op: OP_WRITE, event: 1, len: 2, addr: 3, priority: 4, name: "\\QUEUES\\A".into() };
        assert_eq!(QueueRequest::decode(&r.encode()), Some(r.clone()));
        let mut bad = r.encode();
        bad[0] = 9;
        assert_eq!(QueueRequest::decode(&bad), None, "an unknown operation");
        assert_eq!(QueueRequest::decode(&r.encode()[..REQUEST_HEAD]), None, "cut short");
        let other = QueueRequest { name: "\\PIPE\\A".into(), ..r };
        assert_eq!(QueueRequest::decode(&other.encode()), None, "not a queue's name");
    }

    #[test]
    fn thread_records_round_trip_within_their_bounds() {
        let r = ThreadRecord { pid: 42, start: 1234, threads: 3, os2pid: 7 };
        assert_eq!(ThreadRecord::decode(r.encode().as_bytes(), 4095, 0xFFFF), Some(r));
        assert_eq!(ThreadRecord::decode(b"42 1234 3 7", 4095, 0xFFFF), None, "no newline");
        assert_eq!(ThreadRecord::decode(b"0 1 1 1\n", 4095, 0xFFFF), None, "pid 0");
        assert_eq!(ThreadRecord::decode(b"42 1 5000 1\n", 4095, 0xFFFF), None, "too many threads");
        assert_eq!(ThreadRecord::decode(b"42 1 1 1 9\n", 4095, 0xFFFF), None, "a field more");
        assert_eq!(parse_stat(b"7 (a) S 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 99 x"), Some(99));
        assert_eq!(parse_stat(b"7 (a) Z 1"), None, "a zombie");
    }
}
