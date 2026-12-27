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

/// Rejects duplicate ZIP central-directory filenames, ZIP64 structures, trailing bytes, and
/// prepended-junk decoy central directories before `zip::ZipArchive` can silently deduplicate
/// entries (preventing parser-differential archive smuggling).
pub(crate) fn reject_duplicate_zip_entries(raw: &[u8]) -> Result<(), String> {
    let eocd = locate_eocd(raw)
        .ok_or_else(|| "missing or malformed zip EOCD / trailing bytes".to_owned())?;
    if eocd >= 20 && raw.get(eocd - 20..eocd - 16) == Some(b"PK\x06\x07") {
        return Err("zip64 archives are not supported".to_owned());
    }
    let (Some(total), Some(cd_size), Some(cd_off)) = (
        eocd.checked_add(10).and_then(|o| read_u16_le(raw, o)),
        eocd.checked_add(12).and_then(|o| read_u32_le(raw, o)),
        eocd.checked_add(16).and_then(|o| read_u32_le(raw, o)),
    ) else {
        return Err("truncated zip EOCD header".to_owned());
    };
    if total == u16::MAX || cd_size == u32::MAX || cd_off == u32::MAX {
        return Err("zip64 archives are not supported".to_owned());
    }
    if usize::from(total) > MAX_ARCHIVE_ENTRIES {
        return Err(format!(
            "archive entry count {total} exceeds cap {MAX_ARCHIVE_ENTRIES}"
        ));
    }
    let cd_start =
        usize::try_from(cd_off).map_err(|_| "zip central directory offset overflow".to_owned())?;
    let cd_len =
        usize::try_from(cd_size).map_err(|_| "zip central directory size overflow".to_owned())?;
    if cd_start.checked_add(cd_len) != Some(eocd) {
        return Err("zip central directory offset does not align with EOCD".to_owned());
    }
    let mut seen = HashSet::with_capacity(usize::from(total));
    let mut pos = cd_start;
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
    if pos != eocd {
        return Err("trailing unparsed bytes in zip central directory".to_owned());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::reject_duplicate_zip_entries;
    use std::io::{Cursor, Write};
    use zip::write::SimpleFileOptions;
    use zip::{CompressionMethod, ZipWriter};

    fn make_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut cursor = Cursor::new(Vec::new());
        {
            let mut w = ZipWriter::new(&mut cursor);
            let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
            for (name, data) in entries {
                w.start_file(*name, opts).unwrap();
                w.write_all(data).unwrap();
            }
            w.finish().unwrap();
        }
        cursor.into_inner()
    }

    #[test]
    fn rejects_trailing_bytes_zip64_locator_and_decoy_cd() {
        let valid = make_zip(&[("manifest.toml", b"id = \"a\"")]);
        assert!(reject_duplicate_zip_entries(&valid).is_ok());

        let mut trailing = valid.clone();
        trailing.extend_from_slice(b"junk");
        assert!(reject_duplicate_zip_entries(&trailing).is_err());

        let mut zip64 = valid.clone();
        let eocd = zip64.len() - 22;
        let mut loc = vec![0u8; 20];
        loc[..4].copy_from_slice(b"PK\x06\x07");
        zip64.splice(eocd..eocd, loc);
        assert!(reject_duplicate_zip_entries(&zip64).is_err());

        let mut decoy = make_zip(&[("manifest.toml", b"id = \"decoy\"")]);
        decoy.extend_from_slice(&valid);
        assert!(reject_duplicate_zip_entries(&decoy).is_err());
    }
}
