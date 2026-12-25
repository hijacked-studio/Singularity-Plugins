//! Central-directory duplicate-entry guard preventing parser-differential ZIP smuggling.

use std::collections::HashSet;

use crate::schema::MAX_ARCHIVE_ENTRIES;

fn read_u16_le(bytes: &[u8], off: usize) -> Option<u16> {
    let slice = bytes.get(off..off.checked_add(2)?)?;
    <[u8; 2]>::try_from(slice).ok().map(u16::from_le_bytes)
}

fn read_u32_le(bytes: &[u8], off: usize) -> Option<u32> {
    let slice = bytes.get(off..off.checked_add(4)?)?;
    <[u8; 4]>::try_from(slice).ok().map(u32::from_le_bytes)
}

fn locate_eocd(raw: &[u8]) -> Option<usize> {
    let min_eocd = 22usize;
    let max_eocd = raw.len().checked_sub(min_eocd)?;
    let search_start = max_eocd.saturating_sub(65_535);
    (search_start..=max_eocd).rev().find(|&i| {
        let sig_ok = i.checked_add(4).and_then(|end| raw.get(i..end)) == Some(b"PK\x05\x06");
        if !sig_ok {
            return false;
        }
        let Some(clen_off) = i.checked_add(20) else {
            return false;
        };
        read_u16_le(raw, clen_off).is_some_and(|clen| {
            i.checked_add(min_eocd)
                .and_then(|n| n.checked_add(usize::from(clen)))
                == Some(raw.len())
        })
    })
}

struct CdEntry<'a> {
    name: &'a [u8],
    next_pos: usize,
}

fn advance_cd_entry(raw: &[u8], pos: usize) -> Result<CdEntry<'_>, String> {
    let sig_end = pos
        .checked_add(4)
        .ok_or_else(|| "zip central directory offset overflow".to_owned())?;
    if raw.get(pos..sig_end) != Some(b"PK\x01\x02") {
        return Err("malformed zip central directory".to_owned());
    }
    let nlen = pos
        .checked_add(28)
        .and_then(|o| read_u16_le(raw, o))
        .ok_or_else(|| "truncated zip header".to_owned())?;
    let elen = pos
        .checked_add(30)
        .and_then(|o| read_u16_le(raw, o))
        .ok_or_else(|| "truncated zip header".to_owned())?;
    let clen = pos
        .checked_add(32)
        .and_then(|o| read_u16_le(raw, o))
        .ok_or_else(|| "truncated zip header".to_owned())?;
    let nstart = pos
        .checked_add(46)
        .ok_or_else(|| "zip filename offset overflow".to_owned())?;
    let nend = nstart
        .checked_add(usize::from(nlen))
        .ok_or_else(|| "zip filename length overflow".to_owned())?;
    let name = raw
        .get(nstart..nend)
        .ok_or_else(|| "truncated zip filename".to_owned())?;
    let next_pos = nend
        .checked_add(usize::from(elen))
        .and_then(|p| p.checked_add(usize::from(clen)))
        .ok_or_else(|| "zip central directory offset overflow".to_owned())?;
    Ok(CdEntry { name, next_pos })
}

/// Rejects duplicate ZIP central-directory filenames before `zip::ZipArchive` can silently
/// deduplicate them into its internal map (preventing parser-differential archive smuggling).
pub(crate) fn reject_duplicate_zip_entries(raw: &[u8]) -> Result<(), String> {
    let Some(eocd) = locate_eocd(raw) else {
        return Ok(());
    };
    let (Some(total), Some(cd_size), Some(cd_off)) = (
        eocd.checked_add(10).and_then(|o| read_u16_le(raw, o)),
        eocd.checked_add(12).and_then(|o| read_u32_le(raw, o)),
        eocd.checked_add(16).and_then(|o| read_u32_le(raw, o)),
    ) else {
        return Ok(());
    };
    if total == u16::MAX || cd_size == u32::MAX || cd_off == u32::MAX {
        return Err("zip64 archives are not supported".to_owned());
    }
    if usize::from(total) > MAX_ARCHIVE_ENTRIES {
        return Err(format!(
            "archive entry count {total} exceeds cap {MAX_ARCHIVE_ENTRIES}"
        ));
    }
    let mut seen = HashSet::with_capacity(usize::from(total));
    let mut pos =
        usize::try_from(cd_off).map_err(|_| "zip central directory offset overflow".to_owned())?;
    for _ in 0..total {
        let entry = advance_cd_entry(raw, pos)?;
        if !seen.insert(entry.name) {
            return Err(format!(
                "duplicate archive entry '{}'",
                String::from_utf8_lossy(entry.name)
            ));
        }
        pos = entry.next_pos;
    }
    Ok(())
}
