// SPDX-License-Identifier: GPL-3.0-or-later
//! PM structures a program hands Warpine, the parsers alone, without the
//! loader (ADR-0112, ADR-0191 addendum, round three), so the fuzz target
//! `pm_structs` reaches them; the loader reads the bytes, these take them
//! apart:
//!
//! - `SWCNTRL`, a switch-list entry (`WinAddSwitchEntry`,
//!   `WinChangeSwitchEntry`; `pm_switch.rs`);
//! - a `MATRIXLF`'s elements (`GpiSetModelTransformMatrix` …;
//!   `pm_xform.rs`);
//! - a `DRAGINFO`'s header and its `DRAGITEM`s (`pm_drag.rs`), which
//!   another program writes into the session's shared memory.

/// `MAXNAMEL` (`<pmwin.h>`): longest switch-list title.
pub const MAXNAMEL: usize = 60;
/// Bytes of `SWCNTRL.szSwtitle` (`MAXNAMEL + 4`).
const SWTITLE_BYTES: usize = MAXNAMEL + 4;
// SWCNTRL field offsets (<pmwin.h>, every field 4 bytes but the title).
const SWC_HWND: usize = 0;
const SWC_HWND_ICON: usize = 4;
const SWC_HPROG: usize = 8;
const SWC_PROCESS: usize = 12;
const SWC_SESSION: usize = 16;
const SWC_VISIBILITY: usize = 20;
const SWC_JUMP: usize = 24;
pub(crate) const SWC_TITLE: usize = 28;
pub(crate) const SWC_PROG_TYPE: usize = SWC_TITLE + SWTITLE_BYTES;
/// `sizeof(SWCNTRL)`.
pub const SWCNTRL_SIZE: usize = SWC_PROG_TYPE + 4;

/// An `SWCNTRL`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SwControl {
    pub hwnd: u32,
    pub hwnd_icon: u32,
    pub hprog: u32,
    pub process: u32,
    pub session: u32,
    pub visibility: u32,
    pub jump: u32,
    /// Title bytes in the program's codepage, at most `MAXNAMEL`.
    pub title: Vec<u8>,
    pub prog_type: u32,
}

pub(crate) fn field(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

impl SwControl {
    /// From the bytes of an `SWCNTRL`; the title ends at its first NUL and
    /// is cut to `MAXNAMEL` bytes.
    pub fn from_bytes(b: &[u8; SWCNTRL_SIZE]) -> SwControl {
        let raw = &b[SWC_TITLE..SWC_TITLE + SWTITLE_BYTES];
        let len = raw.iter().position(|&c| c == 0).unwrap_or(raw.len()).min(MAXNAMEL);
        SwControl {
            hwnd: field(b, SWC_HWND),
            hwnd_icon: field(b, SWC_HWND_ICON),
            hprog: field(b, SWC_HPROG),
            process: field(b, SWC_PROCESS),
            session: field(b, SWC_SESSION),
            visibility: field(b, SWC_VISIBILITY),
            jump: field(b, SWC_JUMP),
            title: raw[..len].to_vec(),
            prog_type: field(b, SWC_PROG_TYPE),
        }
    }

    /// The bytes of an `SWCNTRL` (title NUL-padded).
    pub fn to_bytes(&self) -> [u8; SWCNTRL_SIZE] {
        let mut b = [0u8; SWCNTRL_SIZE];
        for (at, v) in [(SWC_HWND, self.hwnd), (SWC_HWND_ICON, self.hwnd_icon), (SWC_HPROG, self.hprog),
                        (SWC_PROCESS, self.process), (SWC_SESSION, self.session),
                        (SWC_VISIBILITY, self.visibility), (SWC_JUMP, self.jump),
                        (SWC_PROG_TYPE, self.prog_type)] {
            b[at..at + 4].copy_from_slice(&v.to_le_bytes());
        }
        let n = self.title.len().min(MAXNAMEL);
        b[SWC_TITLE..SWC_TITLE + n].copy_from_slice(&self.title[..n]);
        b
    }
}

/// Elements of a `MATRIXLF`.
pub const MATRIX_ELEMENTS: usize = 9;
/// `<pmerr.h>`: a count of matrix elements out of range, and an element
/// that cannot be (elements 3, 6, 9 must be 0, 0, 1).
pub const PMERR_INV_LENGTH_OR_COUNT: u32 = 0x2092;
pub const PMERR_INV_MATRIX_ELEMENT: u32 = 0x209B;

/// The first `elements.len()` elements of a `MATRIXLF` over the identity
/// matrix's: the six that carry meaning (m11, m12, m21, m22, m31, m32),
/// or the `PMERR_*` (GPI Reference).
pub fn matrix_elements(elements: &[i32]) -> Result<[i32; 6], u32> {
    let mut all = [65536, 0, 0, 0, 65536, 0, 0, 0, 1];
    if elements.len() > MATRIX_ELEMENTS { return Err(PMERR_INV_LENGTH_OR_COUNT); }
    all[..elements.len()].copy_from_slice(elements);
    if all[2] != 0 || all[5] != 0 || all[8] != 1 { return Err(PMERR_INV_MATRIX_ELEMENT); }
    Ok([all[0], all[1], all[3], all[4], all[6], all[7]])
}

/// `DRAGINFO` field offsets and size (`<pmstddlg.h>`).
pub const DI_CB_DRAGINFO: u32 = 0;
pub const DI_CB_DRAGITEM: u32 = 4;
pub const DI_OPERATION: u32 = 6;
pub const DI_HWND_SOURCE: u32 = 8;
pub const DI_X_DROP: u32 = 12;
pub const DI_Y_DROP: u32 = 14;
pub const DI_CDITEM: u32 = 16;
pub const DRAGINFO_SIZE: u32 = 20;
/// `DRAGITEM` field offsets and size.
pub const DIT_HWND_ITEM: u32 = 0;
pub const DIT_ITEM_ID: u32 = 4;
pub const DIT_TYPE: u32 = 8;
pub const DIT_RMF: u32 = 12;
pub const DIT_CONTAINER: u32 = 16;
pub const DIT_SOURCE: u32 = 20;
pub const DIT_TARGET: u32 = 24;
pub const DIT_CX_OFFSET: u32 = 28;
pub const DIT_CY_OFFSET: u32 = 30;
pub const DIT_FS_CONTROL: u32 = 32;
pub const DIT_FS_SUPPORTED_OPS: u32 = 34;
pub const DRAGITEM_SIZE: u32 = 36;
/// Most items a `DRAGINFO` holds (Warpine's bound).
pub const MAX_DRAG_ITEMS: u32 = 4096;

fn u16_at(b: &[u8], at: u32) -> u16 {
    let at = at as usize;
    u16::from_le_bytes([b[at], b[at + 1]])
}

fn u32_at(b: &[u8], at: u32) -> u32 {
    let at = at as usize;
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

/// A `DRAGINFO`'s header (its items follow it).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DragInfoHeader {
    pub cb_draginfo: u32,
    pub cb_dragitem: u16,
    pub operation: u16,
    pub hwnd_source: u32,
    pub x_drop: i16,
    pub y_drop: i16,
    /// `USHORT cditem`: the 16 bits after it are `usReserved`, not part
    /// of the count.
    pub cditem: u16,
    pub reserved: u16,
}

impl DragInfoHeader {
    pub fn from_bytes(b: &[u8; DRAGINFO_SIZE as usize]) -> DragInfoHeader {
        DragInfoHeader {
            cb_draginfo: u32_at(b, DI_CB_DRAGINFO),
            cb_dragitem: u16_at(b, DI_CB_DRAGITEM),
            operation: u16_at(b, DI_OPERATION),
            hwnd_source: u32_at(b, DI_HWND_SOURCE),
            x_drop: u16_at(b, DI_X_DROP) as i16,
            y_drop: u16_at(b, DI_Y_DROP) as i16,
            cditem: u16_at(b, DI_CDITEM),
            reserved: u16_at(b, DI_CDITEM + 2),
        }
    }

    pub fn to_bytes(&self) -> [u8; DRAGINFO_SIZE as usize] {
        let mut b = [0u8; DRAGINFO_SIZE as usize];
        let mut put = |at: u32, v: &[u8]| b[at as usize..at as usize + v.len()].copy_from_slice(v);
        put(DI_CB_DRAGINFO, &self.cb_draginfo.to_le_bytes());
        put(DI_CB_DRAGITEM, &self.cb_dragitem.to_le_bytes());
        put(DI_OPERATION, &self.operation.to_le_bytes());
        put(DI_HWND_SOURCE, &self.hwnd_source.to_le_bytes());
        put(DI_X_DROP, &self.x_drop.to_le_bytes());
        put(DI_Y_DROP, &self.y_drop.to_le_bytes());
        put(DI_CDITEM, &self.cditem.to_le_bytes());
        put(DI_CDITEM + 2, &self.reserved.to_le_bytes());
        b
    }

    /// The items a block of `block` bytes holding this header may be read
    /// as: 1 to `MAX_DRAG_ITEMS`, all of them inside the block; `None`
    /// otherwise.
    pub fn items_within(&self, block: u32) -> Option<u32> {
        let n = u32::from(self.cditem);
        let need = DRAGITEM_SIZE.checked_mul(n)?.checked_add(DRAGINFO_SIZE)?;
        (n != 0 && n <= MAX_DRAG_ITEMS && need <= block).then_some(n)
    }
}

/// A `DRAGITEM`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DragItem {
    pub hwnd_item: u32,
    pub item_id: u32,
    pub hstr_type: u32,
    pub hstr_rmf: u32,
    pub hstr_container: u32,
    pub hstr_source: u32,
    pub hstr_target: u32,
    pub cx_offset: i16,
    pub cy_offset: i16,
    pub fs_control: u16,
    pub fs_supported_ops: u16,
}

impl DragItem {
    pub fn from_bytes(b: &[u8; DRAGITEM_SIZE as usize]) -> DragItem {
        DragItem {
            hwnd_item: u32_at(b, DIT_HWND_ITEM),
            item_id: u32_at(b, DIT_ITEM_ID),
            hstr_type: u32_at(b, DIT_TYPE),
            hstr_rmf: u32_at(b, DIT_RMF),
            hstr_container: u32_at(b, DIT_CONTAINER),
            hstr_source: u32_at(b, DIT_SOURCE),
            hstr_target: u32_at(b, DIT_TARGET),
            cx_offset: u16_at(b, DIT_CX_OFFSET) as i16,
            cy_offset: u16_at(b, DIT_CY_OFFSET) as i16,
            fs_control: u16_at(b, DIT_FS_CONTROL),
            fs_supported_ops: u16_at(b, DIT_FS_SUPPORTED_OPS),
        }
    }

    pub fn to_bytes(&self) -> [u8; DRAGITEM_SIZE as usize] {
        let mut b = [0u8; DRAGITEM_SIZE as usize];
        let mut put = |at: u32, v: &[u8]| b[at as usize..at as usize + v.len()].copy_from_slice(v);
        for (at, v) in [(DIT_HWND_ITEM, self.hwnd_item), (DIT_ITEM_ID, self.item_id), (DIT_TYPE, self.hstr_type),
                        (DIT_RMF, self.hstr_rmf), (DIT_CONTAINER, self.hstr_container),
                        (DIT_SOURCE, self.hstr_source), (DIT_TARGET, self.hstr_target)] {
            put(at, &v.to_le_bytes());
        }
        put(DIT_CX_OFFSET, &self.cx_offset.to_le_bytes());
        put(DIT_CY_OFFSET, &self.cy_offset.to_le_bytes());
        put(DIT_FS_CONTROL, &self.fs_control.to_le_bytes());
        put(DIT_FS_SUPPORTED_OPS, &self.fs_supported_ops.to_le_bytes());
        b
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switch_entries_round_trip_with_a_bounded_title() {
        let c = SwControl { hwnd: 1, hwnd_icon: 2, hprog: 3, process: 4, session: 5, visibility: 6, jump: 7,
                            title: b"Title".to_vec(), prog_type: 8 };
        assert_eq!(SwControl::from_bytes(&c.to_bytes()), c);
        let mut b = c.to_bytes();
        for x in &mut b[SWC_TITLE..SWC_TITLE + SWTITLE_BYTES] { *x = b'x'; }
        assert_eq!(SwControl::from_bytes(&b).title.len(), MAXNAMEL, "no NUL: cut at MAXNAMEL");
    }

    #[test]
    fn matrix_elements_keep_the_fixed_ones() {
        assert_eq!(matrix_elements(&[]), Ok([65536, 0, 0, 65536, 0, 0]));
        assert_eq!(matrix_elements(&[2, 3, 0, 4, 5, 0, 6, 7, 1]), Ok([2, 3, 4, 5, 6, 7]));
        assert_eq!(matrix_elements(&[2, 3, 9]), Err(PMERR_INV_MATRIX_ELEMENT));
        assert_eq!(matrix_elements(&[0; 10]), Err(PMERR_INV_LENGTH_OR_COUNT));
    }

    /// A DRAGINFO header: its count is the USHORT alone (the reserved word
    /// after it is not part of it), and its items must fit its block.
    #[test]
    fn a_draginfo_counts_only_the_items_its_block_holds() {
        let h = DragInfoHeader { cb_draginfo: 92, cb_dragitem: 36, operation: 1, hwnd_source: 0x8000_0010,
                                 x_drop: -3, y_drop: 7, cditem: 2, reserved: 0xFFFF };
        assert_eq!(DragInfoHeader::from_bytes(&h.to_bytes()), h, "round trip");
        assert_eq!(h.items_within(DRAGINFO_SIZE + 2 * DRAGITEM_SIZE), Some(2), "the reserved word is not counted");
        assert_eq!(h.items_within(DRAGINFO_SIZE + DRAGITEM_SIZE), None, "an item past the block");
        assert_eq!(DragInfoHeader { cditem: 0, ..h }.items_within(4096), None, "no items");
        assert_eq!(DragInfoHeader { cditem: u16::MAX, ..h }.items_within(u32::MAX), None, "past MAX_DRAG_ITEMS");
        let it = DragItem { hwnd_item: 1, item_id: 2, hstr_type: 3, hstr_rmf: 4, hstr_container: 5, hstr_source: 6,
                            hstr_target: 7, cx_offset: -8, cy_offset: 9, fs_control: 10, fs_supported_ops: 11 };
        assert_eq!(DragItem::from_bytes(&it.to_bytes()), it, "an item's round trip");
        assert_eq!(&it.to_bytes()[DIT_ITEM_ID as usize..DIT_ITEM_ID as usize + 4], &2u32.to_le_bytes());
    }
}
