/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:10.142490
+ Revised: 	2026/12/27 19:49:10.142490
*/

//! The `land.bin` file: every changed cell.
//!
//! It starts with `SILTLAND`, a format number and the count of cells. Each cell then takes 16
//! bytes: the chunk's three places, the place in the chunk, the fill and the kind of ground.

use crate::SaveError;
use glam::IVec3;
use siltir_world::land::cells_in_chunk;
use siltir_world::{Cell, ChunkPos, Ground, Land};

const MARK: &[u8; 8] = b"SILTLAND";
const FORMAT: u32 = 1;
const HEADER: usize = 16;
const RECORD: usize = 16;

pub fn write(land: &Land) -> Vec<u8> {
    let mut chunks: Vec<_> = land.edits().collect();
    chunks.sort_by_key(|(pos, _)| pos.0.to_array());
    let count: usize = chunks.iter().map(|(_, edits)| edits.len()).sum();
    let mut bytes = Vec::with_capacity(HEADER + count * RECORD);
    bytes.extend_from_slice(MARK);
    bytes.extend_from_slice(&FORMAT.to_le_bytes());
    bytes.extend_from_slice(&u32::try_from(count).unwrap_or(u32::MAX).to_le_bytes());
    for (pos, edits) in chunks {
        for (index, cell) in edits {
            for axis in pos.0.to_array() {
                bytes.extend_from_slice(&axis.to_le_bytes());
            }
            bytes.extend_from_slice(&u16::try_from(*index).unwrap_or(u16::MAX).to_le_bytes());
            bytes.extend_from_slice(&[cell.fill, cell.ground.number()]);
        }
    }
    bytes
}

pub fn read(bytes: &[u8], land: &mut Land) -> Result<(), SaveError> {
    let broken = |what: &str| SaveError::Unreadable(format!("land.bin {what}"));
    let (header, cells) = bytes.split_at_checked(HEADER).ok_or_else(|| broken("is cut short"))?;
    if !header.starts_with(MARK) {
        return Err(broken("is not a land file"));
    }
    let format = number(header, 8);
    if format > FORMAT {
        return Err(SaveError::TooNew(format));
    }
    if Ok(cells.len() / RECORD) != usize::try_from(number(header, 12)) || cells.len() % RECORD != 0
    {
        return Err(broken("is cut short"));
    }
    for record in cells.as_chunks::<RECORD>().0 {
        let (pos, index, cell) = cell(record).ok_or_else(|| broken("holds an unknown ground"))?;
        land.restore(pos, index, cell);
    }
    Ok(())
}

fn cell(record: &[u8]) -> Option<(ChunkPos, usize, Cell)> {
    let axis = |at: usize| number(record, at).cast_signed();
    let pos = ChunkPos(IVec3::new(axis(0), axis(4), axis(8)));
    let index = usize::from(u16::from_le_bytes([record[12], record[13]]));
    let ground = Ground::from_number(record[15])?;
    (index < cells_in_chunk()).then_some((pos, index, Cell { fill: record[14], ground }))
}

fn number(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}
