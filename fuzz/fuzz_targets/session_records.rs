// SPDX-License-Identifier: GPL-3.0-or-later
//! The session's shared records (src/loader/session_records.rs), which
//! other processes write: a named queue's request on the owner's socket, a
//! thread directory's record, a `/proc/<pid>/stat` line, a shared
//! semaphore's slot (round four). What parses must
//! encode back to bytes that parse to the same record, within its bounds.
#![no_main]

use libfuzzer_sys::fuzz_target;

#[path = "../../src/loader/session_records.rs"]
#[allow(dead_code)]
mod session_records;

use session_records::*;

const MAX_THREADS: u32 = 4095;
const MAX_PROCESS_ID: u32 = 0xFFFF;

fuzz_target!(|data: &[u8]| {
    if let Some(r) = QueueRequest::decode(data) {
        assert_eq!(QueueRequest::decode(&r.encode()), Some(r.clone()), "round trip");
        assert!(valid_queue_name(&r.name) && [OP_WRITE, OP_QUERY].contains(&r.op));
    }
    if let Some(r) = ThreadRecord::decode(data, MAX_THREADS, MAX_PROCESS_ID) {
        assert_eq!(ThreadRecord::decode(r.encode().as_bytes(), MAX_THREADS, MAX_PROCESS_ID), Some(r), "round trip");
        assert!(r.pid != 0 && r.pid <= PID_MAX && r.threads <= MAX_THREADS && r.os2pid <= MAX_PROCESS_ID);
    }
    let _ = parse_stat(data);
    // A slot: the segment's 4 KB, from whatever the input gives (zeros past it).
    let mut slot = [0u8; SLOT_BYTES];
    let n = data.len().min(SLOT_BYTES);
    slot[..n].copy_from_slice(&data[..n]);
    if let Some(s) = Slot::decode(&slot) {
        assert_eq!(Slot::decode(&s.encode()), Some(s.clone()), "slot round trip");
        assert!(!s.openers.is_empty() && s.openers.len() <= MAX_OPENERS);
        if let Some(name) = &s.name { assert!(valid_name(name)); }
    }
});
