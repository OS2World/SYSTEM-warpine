// SPDX-License-Identifier: GPL-3.0-or-later
//! The LX resource reader (`LxFile::resource_bytes`, ADR-0196 addendum):
//! `warpine --install-desktop-entries` reads the icons of programs it did
//! not make, so a program file is untrusted input.
#![no_main]

use libfuzzer_sys::fuzz_target;

// Through a module whose path is Warpine's src/, as lx_parse does.
#[path = "../../src"]
#[allow(dead_code)]
mod src {
    pub mod lx;
}
use src::lx;

fuzz_target!(|data: &[u8]| {
    let Ok(file) = lx::LxFile::parse(std::io::Cursor::new(data)) else { return };
    for res in &file.resources {
        if let Some(bytes) = file.resource_bytes(data, res) {
            assert_eq!(bytes.len(), res.size as usize, "a resource is read whole or not at all");
            assert!(bytes.len() <= lx::MAX_RESOURCE_BYTES);
        }
    }
    let _ = file.first_resource(lx::header::RT_POINTER);
});
