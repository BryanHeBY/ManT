//! Pure-Rust, read-only GDBM database parser for `man-db` `index.db` files.
//!
//! Supports standard 32-bit (`0x13579acd`, `0x13579ace`), 64-bit (`0x13579acf`),
//! and numsync (`0x13579ad0`, `0x13579ad1`) formats in both little-endian and
//! big-endian byte orders, with strict bounds and zero `unsafe` code.

use std::{
    collections::HashSet,
    fs::File,
    io::{self, Read},
    path::Path,
};

const MAX_GDBM_BYTES: u64 = 64 * 1024 * 1024;
const MAX_GDBM_BUCKETS: usize = 16_384;
const MAX_GDBM_ENTRIES: usize = 200_000;
const BUCKET_AVAIL_SLOTS: usize = 6;

const GDBM_OMAGIC_32: u32 = 0x1357_9acd;
const GDBM_MAGIC_STANDARD: u32 = 0x1357_9ace;
const GDBM_OMAGIC_64: u32 = 0x1357_9acf;
const GDBM_NUMSYNC_32: u32 = 0x1357_9ad0;
const GDBM_NUMSYNC_64: u32 = 0x1357_9ad1;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Endian {
    Little,
    Big,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum OffsetWidth {
    Bits32,
    Bits64,
}

#[derive(Clone, Copy, Debug)]
struct GdbmHeader {
    endian: Endian,
    offset_width: OffsetWidth,
    dir_offset: usize,
    dir_size: usize,
    bucket_size: usize,
    bucket_elems: usize,
}

/// Read and parse every live `(key, value)` record from a GDBM file within
/// strict memory and entry budgets.
pub(super) fn read_gdbm_file(path: &Path) -> Option<Vec<(Vec<u8>, Vec<u8>)>> {
    let bytes = read_bounded_file(path, MAX_GDBM_BYTES).ok()?;
    parse_gdbm_bytes(&bytes)
}

/// Parse every live `(key, value)` record from in-memory GDBM bytes.
pub(super) fn parse_gdbm_bytes(data: &[u8]) -> Option<Vec<(Vec<u8>, Vec<u8>)>> {
    let header = parse_header(data)?;
    let entry_size = match header.offset_width {
        OffsetWidth::Bits32 => 4usize,
        OffsetWidth::Bits64 => 8usize,
    };
    if header.dir_size == 0
        || !header.dir_size.is_multiple_of(entry_size)
        || header.dir_offset.checked_add(header.dir_size)? > data.len()
    {
        return None;
    }

    let dir_count = header.dir_size / entry_size;
    let mut visited_buckets = HashSet::new();
    let mut bucket_offsets = Vec::new();
    for index in 0..dir_count {
        let pos = header.dir_offset + index * entry_size;
        let offset = read_offset(data, pos, header.endian, header.offset_width)?;
        if offset == 0 {
            continue;
        }
        if visited_buckets.insert(offset) {
            if visited_buckets.len() > MAX_GDBM_BUCKETS {
                return None;
            }
            bucket_offsets.push(offset);
        }
    }

    // Bucket layout:
    //   av_count: i32
    //   (4-byte pad on 64-bit)
    //   bucket_avail[6]: 6 * (av_size: i32 + [4-byte pad on 64-bit] + av_adr: off_t)
    //   bucket_bits: i32
    //   count: i32
    //   h_table[bucket_elems]: bucket_element
    //     hash_value: i32
    //     key_start: [u8; 4]
    //     data_pointer: off_t
    //     key_size: i32
    //     data_size: i32
    //   (no trailing padding: 32-bit element = 20 bytes, 64-bit element = 24 bytes)
    let (table_offset, elem_size) = match header.offset_width {
        OffsetWidth::Bits32 => (4 + BUCKET_AVAIL_SLOTS * 8 + 8, 20usize),
        OffsetWidth::Bits64 => (8 + BUCKET_AVAIL_SLOTS * 16 + 8, 24usize),
    };
    let required_bucket = table_offset.checked_add(header.bucket_elems.checked_mul(elem_size)?)?;
    if required_bucket > header.bucket_size {
        return None;
    }

    let mut entries = Vec::new();
    for bucket_offset in bucket_offsets {
        if bucket_offset.checked_add(header.bucket_size)? > data.len() {
            return None;
        }
        for slot in 0..header.bucket_elems {
            let elem = bucket_offset + table_offset + slot * elem_size;
            let hash_value = read_i32(data, elem, header.endian)?;
            if hash_value == -1 {
                continue;
            }
            let data_ptr = read_offset(data, elem + 8, header.endian, header.offset_width)?;
            let size_offset = match header.offset_width {
                OffsetWidth::Bits32 => elem + 12,
                OffsetWidth::Bits64 => elem + 16,
            };
            let key_size = usize::try_from(read_i32(data, size_offset, header.endian)?).ok()?;
            let data_size =
                usize::try_from(read_i32(data, size_offset + 4, header.endian)?).ok()?;
            let val_start = data_ptr.checked_add(key_size)?;
            let val_end = val_start.checked_add(data_size)?;
            if val_end > data.len() {
                return None;
            }
            if entries.len() >= MAX_GDBM_ENTRIES {
                return None;
            }
            entries.push((
                data[data_ptr..val_start].to_vec(),
                data[val_start..val_end].to_vec(),
            ));
        }
    }
    Some(entries)
}

fn parse_header(data: &[u8]) -> Option<GdbmHeader> {
    if data.len() < 40 {
        return None;
    }
    let magic_little = u32::from_le_bytes(data[0..4].try_into().ok()?);
    let magic_big = u32::from_be_bytes(data[0..4].try_into().ok()?);
    let (endian, offset_width) = match magic_little {
        GDBM_OMAGIC_32 | GDBM_MAGIC_STANDARD | GDBM_NUMSYNC_32 => {
            (Endian::Little, OffsetWidth::Bits32)
        }
        GDBM_OMAGIC_64 | GDBM_NUMSYNC_64 => (Endian::Little, OffsetWidth::Bits64),
        _ => match magic_big {
            GDBM_OMAGIC_32 | GDBM_MAGIC_STANDARD | GDBM_NUMSYNC_32 => {
                (Endian::Big, OffsetWidth::Bits32)
            }
            GDBM_OMAGIC_64 | GDBM_NUMSYNC_64 => (Endian::Big, OffsetWidth::Bits64),
            _ => return None,
        },
    };

    let (dir_offset, dir_size, bucket_size, bucket_elems) = match offset_width {
        OffsetWidth::Bits32 => (
            read_offset(data, 8, endian, OffsetWidth::Bits32)?,
            usize::try_from(read_i32(data, 12, endian)?).ok()?,
            usize::try_from(read_i32(data, 20, endian)?).ok()?,
            usize::try_from(read_i32(data, 24, endian)?).ok()?,
        ),
        OffsetWidth::Bits64 => (
            read_offset(data, 8, endian, OffsetWidth::Bits64)?,
            usize::try_from(read_i32(data, 16, endian)?).ok()?,
            usize::try_from(read_i32(data, 24, endian)?).ok()?,
            usize::try_from(read_i32(data, 28, endian)?).ok()?,
        ),
    };
    if bucket_size == 0 || bucket_elems == 0 {
        return None;
    }
    Some(GdbmHeader {
        endian,
        offset_width,
        dir_offset,
        dir_size,
        bucket_size,
        bucket_elems,
    })
}

fn read_i32(data: &[u8], offset: usize, endian: Endian) -> Option<i32> {
    let slice: [u8; 4] = data.get(offset..offset.checked_add(4)?)?.try_into().ok()?;
    Some(match endian {
        Endian::Little => i32::from_le_bytes(slice),
        Endian::Big => i32::from_be_bytes(slice),
    })
}

fn read_offset(data: &[u8], offset: usize, endian: Endian, width: OffsetWidth) -> Option<usize> {
    match width {
        OffsetWidth::Bits32 => {
            let value = read_i32(data, offset, endian)?;
            usize::try_from(value).ok()
        }
        OffsetWidth::Bits64 => {
            let slice: [u8; 8] = data.get(offset..offset.checked_add(8)?)?.try_into().ok()?;
            let value = match endian {
                Endian::Little => i64::from_le_bytes(slice),
                Endian::Big => i64::from_be_bytes(slice),
            };
            usize::try_from(value).ok()
        }
    }
}

fn read_bounded_file(path: &Path, limit: u64) -> io::Result<Vec<u8>> {
    let file = File::open(path)?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "database path is not a regular file",
        ));
    }
    let mut bytes = Vec::new();
    file.take(limit + 1).read_to_end(&mut bytes)?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > limit {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "database exceeds size limit",
        ));
    }
    Ok(bytes)
}

#[cfg(test)]
#[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
pub(super) mod test_writer {
    use super::{GDBM_OMAGIC_32, GDBM_OMAGIC_64};

    /// Build a minimal valid 64-bit little-endian GDBM image for unit tests.
    pub(crate) fn build_gdbm64(records: &[(&[u8], &[u8])]) -> Vec<u8> {
        let block_size: usize = 4096;
        let dir_offset: usize = 4096;
        let dir_size: usize = 16; // 2 entries * 8 bytes
        let bucket_offset: usize = 8192;
        let bucket_size: usize = 4096;
        let bucket_elems: usize = 166;
        let mut payload_offset: usize = bucket_offset + bucket_size;

        let mut payload = Vec::new();
        let mut record_ptrs = Vec::with_capacity(records.len());
        for (key, value) in records {
            let ptr = payload_offset;
            payload.extend_from_slice(key);
            payload.extend_from_slice(value);
            payload_offset += key.len() + value.len();
            record_ptrs.push((ptr, key.len(), value.len()));
        }

        let mut image = vec![0u8; bucket_offset + bucket_size];
        // Header (64-bit LE)
        image[0..4].copy_from_slice(&GDBM_OMAGIC_64.to_le_bytes());
        image[4..8].copy_from_slice(&(block_size as i32).to_le_bytes());
        image[8..16].copy_from_slice(&(dir_offset as i64).to_le_bytes());
        image[16..20].copy_from_slice(&(dir_size as i32).to_le_bytes());
        image[20..24].copy_from_slice(&1i32.to_le_bytes());
        image[24..28].copy_from_slice(&(bucket_size as i32).to_le_bytes());
        image[28..32].copy_from_slice(&(bucket_elems as i32).to_le_bytes());
        image[32..40].copy_from_slice(&(payload_offset as i64).to_le_bytes());

        // Directory: both slots point to the same bucket (verifies dedup).
        image[dir_offset..dir_offset + 8].copy_from_slice(&(bucket_offset as i64).to_le_bytes());
        image[dir_offset + 8..dir_offset + 16]
            .copy_from_slice(&(bucket_offset as i64).to_le_bytes());

        // Bucket header + empty hash slots (-1)
        image[bucket_offset + 104..bucket_offset + 108].copy_from_slice(&1i32.to_le_bytes());
        image[bucket_offset + 108..bucket_offset + 112]
            .copy_from_slice(&(records.len() as i32).to_le_bytes());
        for slot in 0..bucket_elems {
            let elem = bucket_offset + 112 + slot * 24;
            image[elem..elem + 4].copy_from_slice(&(-1i32).to_le_bytes());
        }
        for (slot, ((key, _), (ptr, klen, vlen))) in records.iter().zip(record_ptrs).enumerate() {
            let elem = bucket_offset + 112 + slot * 24;
            image[elem..elem + 4].copy_from_slice(&(slot as i32).to_le_bytes());
            let prefix_len = key.len().min(4);
            image[elem + 4..elem + 4 + prefix_len].copy_from_slice(&key[..prefix_len]);
            image[elem + 8..elem + 16].copy_from_slice(&(ptr as i64).to_le_bytes());
            image[elem + 16..elem + 20].copy_from_slice(&(klen as i32).to_le_bytes());
            image[elem + 20..elem + 24].copy_from_slice(&(vlen as i32).to_le_bytes());
        }
        image.extend_from_slice(&payload);
        image
    }

    /// Build a minimal valid 32-bit big-endian GDBM image for unit tests.
    pub(crate) fn build_gdbm32_be(records: &[(&[u8], &[u8])]) -> Vec<u8> {
        let dir_offset: usize = 512;
        let dir_size: usize = 8; // 2 entries * 4 bytes
        let bucket_offset: usize = 1024;
        let bucket_size: usize = 512;
        let bucket_elems: usize = 16;
        let mut payload_offset: usize = bucket_offset + bucket_size;

        let mut payload = Vec::new();
        let mut record_ptrs = Vec::with_capacity(records.len());
        for (key, value) in records {
            let ptr = payload_offset;
            payload.extend_from_slice(key);
            payload.extend_from_slice(value);
            payload_offset += key.len() + value.len();
            record_ptrs.push((ptr, key.len(), value.len()));
        }

        let mut image = vec![0u8; bucket_offset + bucket_size];
        image[0..4].copy_from_slice(&GDBM_OMAGIC_32.to_be_bytes());
        image[4..8].copy_from_slice(&512i32.to_be_bytes());
        image[8..12].copy_from_slice(&(dir_offset as i32).to_be_bytes());
        image[12..16].copy_from_slice(&(dir_size as i32).to_be_bytes());
        image[16..20].copy_from_slice(&1i32.to_be_bytes());
        image[20..24].copy_from_slice(&(bucket_size as i32).to_be_bytes());
        image[24..28].copy_from_slice(&(bucket_elems as i32).to_be_bytes());
        image[28..32].copy_from_slice(&(payload_offset as i32).to_be_bytes());

        image[dir_offset..dir_offset + 4].copy_from_slice(&(bucket_offset as i32).to_be_bytes());
        image[dir_offset + 4..dir_offset + 8]
            .copy_from_slice(&(bucket_offset as i32).to_be_bytes());

        let table_offset = 60; // 4 + 6*8 + 8
        for slot in 0..bucket_elems {
            let elem = bucket_offset + table_offset + slot * 20;
            image[elem..elem + 4].copy_from_slice(&(-1i32).to_be_bytes());
        }
        for (slot, ((key, _), (ptr, klen, vlen))) in records.iter().zip(record_ptrs).enumerate() {
            let elem = bucket_offset + table_offset + slot * 20;
            image[elem..elem + 4].copy_from_slice(&(slot as i32).to_be_bytes());
            let prefix_len = key.len().min(4);
            image[elem + 4..elem + 4 + prefix_len].copy_from_slice(&key[..prefix_len]);
            image[elem + 8..elem + 12].copy_from_slice(&(ptr as i32).to_be_bytes());
            image[elem + 12..elem + 16].copy_from_slice(&(klen as i32).to_be_bytes());
            image[elem + 16..elem + 20].copy_from_slice(&(vlen as i32).to_be_bytes());
        }
        image.extend_from_slice(&payload);
        image
    }
}

#[cfg(test)]
mod tests {
    use super::{parse_gdbm_bytes, test_writer};

    #[test]
    fn parses_64bit_le_and_32bit_be_gdbm_without_duplicating_shared_buckets() {
        let expected = vec![
            (b"$version$\0".to_vec(), b"2.5.0\0".to_vec()),
            (
                b"printf\0".to_vec(),
                b"-\t1\t1\t0\t0\tA\t-\t-\tgz\tformat data\0".to_vec(),
            ),
        ];
        let refs = expected
            .iter()
            .map(|(k, v)| (k.as_slice(), v.as_slice()))
            .collect::<Vec<_>>();
        assert_eq!(
            parse_gdbm_bytes(&test_writer::build_gdbm64(&refs)),
            Some(expected.clone())
        );
        assert_eq!(
            parse_gdbm_bytes(&test_writer::build_gdbm32_be(&refs)),
            Some(expected)
        );
    }

    #[test]
    fn rejects_corrupt_truncated_or_unknown_magic_gdbm_images() {
        assert!(parse_gdbm_bytes(&[]).is_none());
        assert!(parse_gdbm_bytes(&[0u8; 64]).is_none());
        let mut valid = test_writer::build_gdbm64(&[(b"a\0", b"b\0")]);
        valid.truncate(valid.len() - 1);
        assert!(parse_gdbm_bytes(&valid).is_none());
    }
}
