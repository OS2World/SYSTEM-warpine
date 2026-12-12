// SPDX-License-Identifier: GPL-3.0-or-later
//! PM structures a program hands Warpine (src/loader/pm_structs.rs): an
//! SWCNTRL, which must write back to bytes that read the same with a title
//! of at most MAXNAMEL bytes and no NUL; a MATRIXLF's elements, whose
//! fixed ones must be 0, 0, 1 when accepted; and a DRAGINFO header and
//! DRAGITEM, which round-trip, the header's item count always inside its
//! block and MAX_DRAG_ITEMS.
#![no_main]

use libfuzzer_sys::fuzz_target;

#[path = "../../src/loader/pm_structs.rs"]
#[allow(dead_code)]
mod pm_structs;

use pm_structs::*;

fuzz_target!(|data: &[u8]| {
    if let Ok(b) = <&[u8; SWCNTRL_SIZE]>::try_from(data.get(..SWCNTRL_SIZE).unwrap_or(&[])) {
        let c = SwControl::from_bytes(b);
        assert!(c.title.len() <= MAXNAMEL && !c.title.contains(&0), "the title within its bound");
        assert_eq!(SwControl::from_bytes(&c.to_bytes()), c, "round trip");
    }
    if let Ok(b) = <&[u8; DRAGINFO_SIZE as usize]>::try_from(data.get(..DRAGINFO_SIZE as usize).unwrap_or(&[])) {
        let h = DragInfoHeader::from_bytes(b);
        assert_eq!(&h.to_bytes(), b, "a header's round trip");
        let block = data.len() as u32;
        if let Some(n) = h.items_within(block) {
            assert!(n >= 1 && n <= MAX_DRAG_ITEMS && n == u32::from(h.cditem));
            assert!(u64::from(DRAGINFO_SIZE) + u64::from(n) * u64::from(DRAGITEM_SIZE) <= u64::from(block));
            for i in 0..n {
                let at = (DRAGINFO_SIZE + i * DRAGITEM_SIZE) as usize;
                let raw: &[u8; DRAGITEM_SIZE as usize] = data[at..at + DRAGITEM_SIZE as usize].try_into().unwrap();
                assert_eq!(&DragItem::from_bytes(raw).to_bytes(), raw, "an item's round trip");
            }
        }
    }
    let elements: Vec<i32> = data.chunks_exact(4).map(|c| i32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    match matrix_elements(&elements) {
        Ok(_) => assert!(elements.len() <= MATRIX_ELEMENTS
            && elements.get(2).is_none_or(|&v| v == 0) && elements.get(5).is_none_or(|&v| v == 0)
            && elements.get(8).is_none_or(|&v| v == 1)),
        Err(e) => assert!(e == PMERR_INV_LENGTH_OR_COUNT || e == PMERR_INV_MATRIX_ELEMENT),
    }
});
