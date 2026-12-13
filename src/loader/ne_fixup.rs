// SPDX-License-Identifier: GPL-3.0-or-later
//! Applying an NE module's relocations, pure: the loader's memory, its
//! imports and its selectors come through [`NeFixupHost`], so the
//! `loader_image` fuzz target applies them to a mock memory (ADR-0112
//! addendum 2026-12-13). Named only through `crate::ne`, its own copies of
//! the constants it needs (held to `constants.rs` by a test) and `log`.

use crate::ne::NeFile;
use crate::ne::header::{NeHeader, NeSegmentEntry};

/// A 64 KB tile (`constants::TILE_SIZE`): an NE segment's most.
pub const TILE_SIZE: u32 = 0x10000;
/// The most links one NE relocation chain follows: one per word of a
/// 64 KB segment (a longer chain loops).
pub const MAX_CHAIN_LINKS: usize = 0x8000;
/// `ERROR_BAD_EXE_FORMAT`.
pub const ERROR_BAD_EXE_FORMAT: u32 = 193;

/// The LDT tile selector of linear address `addr` (`constants::
/// ldt_selector`, ADR-0134).
pub const fn ldt_selector(addr: u32) -> u16 {
    (((addr >> 16) << 3) | 7) as u16
}

/// How a 16-bit import names its entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Import16<'a> {
    Ordinal(u16),
    Name(&'a str),
}

/// What relocating a module needs of the loader.
pub trait NeFixupHost {
    /// The far address (offset, selector) import `import` of `module`
    /// refers to; the error and the module's name when it has none.
    fn import(&self, module: &str, import: Import16) -> Result<(u16, u16), (u32, String)>;
    /// The word at `at` (a chain's next link, an additive's displacement).
    fn read_u16(&self, at: u32) -> Option<u16>;
    /// Write `bytes` at `at`, in a segment the loader just mapped.
    fn write(&self, at: u32, bytes: &[u8]);
}

/// The size of NE segment `seg_num` (1-based) in memory, 1 to 65536 bytes:
/// its minimum allocation, and for the automatic data segment also the
/// header's initial local heap and, when the stack is in it (SS is that
/// segment), the initial stack — the NE header's `heap` and `stack` sizes
/// are added to the automatic data segment (unverified: Warpine's reading
/// of the NE format). 0 for a segment number past the table.
pub fn ne_segment_size(h: &NeHeader, segments: &[NeSegmentEntry], seg_num: usize) -> u32 {
    let Some(seg) = seg_num.checked_sub(1).and_then(|i| segments.get(i)) else { return 0 };
    let mut size = seg.actual_min_alloc();
    if seg_num == usize::from(h.auto_data_segment) {
        size += u32::from(h.initial_heap_size);
        if usize::from(h.stack_ss()) == seg_num {
            size += u32::from(h.initial_stack_size);
        }
    }
    size.clamp(1, TILE_SIZE)
}

/// The bytes of segment `seg` in memory, as [`ne_segment_bytes`] loads
/// them: an iterated segment's expanded size (its allocation), else its
/// length in the file (code review 2026-12-09: a resource in an iterated
/// segment reported its packed size).
pub fn ne_loaded_length(seg: &crate::ne::header::NeSegmentEntry) -> u32 {
    let len = if seg.is_iterated() { seg.actual_min_alloc() } else { seg.actual_data_length() };
    len.min(TILE_SIZE)
}

/// NE segment `seg`'s bytes from `file` (shift `shift`): as stored, at
/// most a tile, or expanded from iterated data (`SEG_ITERATED`, ADR-0176)
/// to its allocation size; before, iterated segments loaded as their
/// records.
pub fn ne_segment_bytes<R: std::io::Read + std::io::Seek + ?Sized>(file: &mut R, seg: &crate::ne::header::NeSegmentEntry, shift: u16) -> std::io::Result<Vec<u8>> {
    use std::io::SeekFrom;
    let len = (seg.actual_data_length() as usize).min(TILE_SIZE as usize);
    if len == 0 || seg.data_offset == 0 { return Ok(Vec::new()); }
    file.seek(SeekFrom::Start(seg.file_offset(shift)))?;
    let mut data = vec![0u8; len];
    file.read_exact(&mut data)?;
    if !seg.is_iterated() { return Ok(data); }
    let mut out = vec![0u8; (seg.actual_min_alloc() as usize).min(TILE_SIZE as usize)];
    crate::lx::exepack::unpack_iterated(&data, &mut out)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, format!("iterated segment: {e}")))?;
    Ok(out)
}

/// Apply the NE relocations of `ne_file` whose segment `i` (from 0) is at
/// `bases[i]`, through `host`. The error and the module name when an
/// import cannot be resolved, or the file is broken (a chain that loops, a
/// relocation past its segment).
pub fn apply_ne_fixups(ne_file: &NeFile, bases: &[u32], host: &impl NeFixupHost) -> Result<(), (u32, String)> {
    use crate::ne::header::*;

    let seg_base = |seg_num: u8| bases.get(usize::from(seg_num).wrapping_sub(1)).copied();
    let module_name = |index: u16| ne_file.imported_modules
        .get(usize::from(index).wrapping_sub(1)).map(String::as_str).unwrap_or("?");

    for (seg_idx, relocs) in ne_file.relocations_by_segment.iter().enumerate() {
        let Some(&seg_guest_base) = bases.get(seg_idx) else { continue };
        let seg_size = ne_segment_size(&ne_file.header, &ne_file.segment_table, seg_idx + 1);

        for reloc in relocs {
            // Resolve the target value
            let (target_offset, target_selector) = match &reloc.target {
                // A movable segment's reference (segment byte 0xFF) names
                // an entry-table ordinal in its offset field.
                NeRelocationTarget::InternalRef { segment_num: ENTRY_MOVABLE, offset } => {
                    let Some((segment, offset)) = ne_file.entries.iter()
                        .find(|e| e.ordinal == *offset).map(|e| (e.segment_num, e.offset)) else {
                        log::warn!("NE fixup to movable entry {} not in the entry table", offset);
                        continue;
                    };
                    let Some(base) = seg_base(segment) else { continue };
                    (offset, ldt_selector(base))
                }
                NeRelocationTarget::InternalRef { segment_num, offset } => {
                    let Some(base) = seg_base(*segment_num) else {
                        log::warn!("NE fixup to segment {} past the table", segment_num);
                        continue;
                    };
                    (*offset, ldt_selector(base))
                }
                NeRelocationTarget::ImportOrdinal { module_index, ordinal } => {
                    // CALL FAR needs a code descriptor: the thunk tile's is.
                    host.import(module_name(*module_index), Import16::Ordinal(*ordinal))?
                }
                NeRelocationTarget::ImportName { module_index, name_offset } => {
                    let name = ne_file.get_imported_name(*name_offset).unwrap_or_default();
                    host.import(module_name(*module_index), Import16::Name(&name))?
                }
                NeRelocationTarget::OsFixup { fixup_type } => {
                    log::debug!("  NE OS fixup type {}", fixup_type);
                    // OS fixup type 1 = floating-point fixup (NOP on 386+)
                    continue;
                }
            };

            let is_additive = reloc.flags & RELFLAG_ADDITIVE != 0;

            // Apply the fixup, following the chain for non-additive
            // fixups; a chain that loops is a broken file (code review
            // 2026-12-03: it hung the loader).
            let mut offset = reloc.source_offset;
            let mut links = 0;
            loop {
                links += 1;
                if links > MAX_CHAIN_LINKS {
                    return Err((ERROR_BAD_EXE_FORMAT, "a relocation chain that loops".to_string()));
                }
                // The patched bytes lie inside the segment (code review
                // 2026-12-04: a source at 0xFFFD wrote into the next tile).
                let width = match reloc.source_type {
                    RELOC_FAR_POINTER => 4,
                    RELOC_LOBYTE => 1,
                    _ => 2,
                };
                if u32::from(offset) + width > seg_size {
                    return Err((ERROR_BAD_EXE_FORMAT, "a relocation past its segment".to_string()));
                }
                let patch_addr = seg_guest_base.wrapping_add(u32::from(offset));
                // Read the next chain offset BEFORE writing (non-additive
                // fixups store chain pointers).
                let next_offset = if !is_additive { host.read_u16(patch_addr).unwrap_or(0xFFFF) } else { 0xFFFF };
                // An additive fixup adds the target's offset to what is
                // there (code review 2026-12-04: it was overwritten, so
                // `&data + 4` lost its displacement); a selector is written
                // either way.
                let old_offset = if is_additive { host.read_u16(patch_addr).unwrap_or(0) } else { 0 };
                let offset_value = old_offset.wrapping_add(target_offset);

                match reloc.source_type {
                    RELOC_FAR_POINTER => {
                        host.write(patch_addr, &offset_value.to_le_bytes());
                        host.write(patch_addr.wrapping_add(2), &target_selector.to_le_bytes());
                    }
                    RELOC_SELECTOR => host.write(patch_addr, &target_selector.to_le_bytes()),
                    RELOC_OFFSET => host.write(patch_addr, &offset_value.to_le_bytes()),
                    RELOC_LOBYTE => host.write(patch_addr, &[offset_value as u8]),
                    _ => log::warn!("Unknown NE relocation source type: {}", reloc.source_type),
                }

                // Follow chain (non-additive: each location stores pointer to next)
                if is_additive || next_offset == 0xFFFF {
                    break;
                }
                offset = next_offset;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn its_constants_are_warpines() {
        use super::super::constants as c;
        assert_eq!(super::TILE_SIZE, c::TILE_SIZE);
        assert_eq!(super::ldt_selector(0x0012_3456), c::ldt_selector(0x0012_3456));
        assert_eq!(super::ERROR_BAD_EXE_FORMAT, super::super::constants::ERROR_BAD_EXE_FORMAT);
    }
}
