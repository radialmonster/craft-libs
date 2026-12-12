//! Single-strip 12-bit differential ARW. See docs/sony-differential.md for the
//! measured prefix tree, strip terminator and scan order.

use super::{ImageInfo, Layout, Mode, RawError, Result, photometric};

/// One MSB-first difference. At most 23 bits (11 prefix + 12 magnitude),
/// so a four-byte window suffices at every bit alignment. Even the final
/// symbol is followed by the 24-bit end marker.
fn difference(src: &[u8], pos: &mut u64) -> Result<i32> {
    let offset = (*pos / 8) as usize;
    let bytes = src.get(offset..).and_then(|s| s.first_chunk::<4>()).ok_or_else(|| RawError::Corrupt("short Sony difference stream".into()))?;
    let word = u32::from_be_bytes(*bytes) << (*pos % 8);
    let (prefix, width) = match word >> 29 {
        6 | 7 => (2, 1), // 11
        4 | 5 => (2, 2), // 10
        3 => {
            *pos += 3;
            return Ok(0);
        } // 011
        2 => (3, 3),     // 010
        _ => {
            let zeros = word.leading_zeros();
            if zeros > 10 {
                return Err(RawError::Corrupt("invalid Sony difference prefix".into()));
            }
            (zeros + 1, zeros + 2)
        }
    };
    *pos += u64::from(prefix + width);
    // JPEG difference sign extension (T.81, F.2.2.1).
    let value = ((word << prefix) >> (32 - width)) as i32;
    Ok(if value < 1 << (width - 1) { value + 1 - (1 << width) } else { value })
}

pub(super) fn decode(src: &[u8], info: &ImageInfo, mode: Mode) -> Result<Vec<u16>> {
    if info.bits_per_sample != [12]
        || info.samples_per_pixel != 1
        || info.photometric != photometric::CFA
        || !matches!(info.layout, Layout::Strips { rows_per_strip } if rows_per_strip >= info.height)
        || info.offsets.len() != 1
        || info.byte_counts.len() != 1
    {
        return Err(RawError::Unsupported("Sony differential ARW layout".into()));
    }
    let (w, h) = (info.width as usize, info.height as usize);
    let rows = h + 8;
    let count = crate::checked_pixel_count(w as u64, rows as u64).ok_or(RawError::Limit("Sony coded image too large"))?;
    let bits = src.len() as u64 * 8;
    if !src.len().is_multiple_of(4) || info.byte_counts[0] != src.len() as u64 || bits < count * 3 + 24 || bits > count * 23 + 55 {
        return Err(RawError::Corrupt("invalid Sony difference strip length".into()));
    }
    if mode == Mode::Header {
        return Ok(Vec::new());
    }

    let mut data = vec![0; w * h];
    let mut pos = 0;
    let mut value = 0;
    for x in (0..w).rev() {
        for parity in 0..2 {
            for y in (parity..rows).step_by(2) {
                // The eight extra rows participate in prediction, including
                // across parity and column boundaries.
                value += difference(src, &mut pos)?;
                if !(0..=4095).contains(&value) {
                    return Err(RawError::Corrupt("Sony predictor outside 12 bits".into()));
                }
                if y < h {
                    data[y * w + x] = value as u16;
                }
            }
        }
    }
    // 23 zero bits and a one, then zero fill to the word boundary.
    if !(pos + 24..=pos + 55).contains(&bits) || (pos..bits).any(|i| (src[(i / 8) as usize] >> (7 - i % 8)) & 1 != u8::from(i == pos + 23)) {
        return Err(RawError::Corrupt("invalid Sony difference end marker".into()));
    }
    Ok(data)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arw;
    use crate::{Limits, RawData};
    use craft_tiff::{IfdBuilder, ImageData, TiffWriter, Value, tags as t};

    fn pack(s: &str) -> Vec<u8> {
        let mut bytes = vec![0; s.len().div_ceil(32) * 4];
        for (i, c) in s.bytes().enumerate() {
            bytes[i / 8] |= (c - b'0') << (7 - i % 8);
        }
        bytes
    }

    #[test]
    fn signed_differences_at_every_bit_offset() {
        for (code, expected) in [
            ("011", 0),
            ("110", -1),
            ("111", 1),
            ("1010", 2),
            ("1000", -3),
            ("010011", -4),
            ("010111", 7),
            ("0011000", 8),
            ("0010000", -15),
            ("00000000001111111111111", 4095),
            ("00000000001000000000000", -4095),
        ] {
            for offset in 0..8 {
                let src = pack(&("0".repeat(offset) + code));
                let mut pos = offset as u64;
                assert_eq!(difference(&src, &mut pos).unwrap(), expected);
                assert_eq!(pos, (offset + code.len()) as u64);
            }
        }
        assert!(difference(&[0; 4], &mut 0).is_err());
        assert!(difference(&[255; 3], &mut 0).is_err());
    }

    fn file(strip: Vec<u8>) -> Vec<u8> {
        let mut raw = IfdBuilder::new();
        raw.set(t::MAKE, Value::Ascii("SONY".into()));
        raw.set(t::IMAGE_WIDTH, Value::Long(vec![8]));
        raw.set(t::IMAGE_LENGTH, Value::Long(vec![6]));
        raw.set(t::BITS_PER_SAMPLE, Value::Short(vec![12]));
        raw.set(t::SAMPLES_PER_PIXEL, Value::Short(vec![1]));
        raw.set(t::PHOTOMETRIC, Value::Short(vec![photometric::CFA]));
        raw.set(t::COMPRESSION, Value::Short(vec![32767]));
        raw.set(arw::RAW_FILE_TYPE, Value::Short(vec![3]));
        raw.set(arw::TONE_CURVE, Value::Short(vec![8000, 10400, 12900, 14100]));
        raw.set_image(ImageData::Strips { rows_per_strip: 6, strips: vec![strip] });
        TiffWriter::default().write(&[raw]).unwrap()
    }

    fn ramp() -> Vec<u8> {
        // +1 at each coded position. This happens to occupy exactly one
        // byte per output sample, which would also match the ARW2 size.
        pack(&("111".repeat(8 * 14) + "000000000000000000000001"))
    }

    #[test]
    fn type_takes_priority_over_strip_size_and_curve() {
        assert_eq!(ramp().len(), 48);
        let bytes = file(ramp());
        let read = |mode| arw::decode(&bytes, mode, &Limits::default()).unwrap();
        let image = read(Mode::Full);
        assert_eq!(read(Mode::Header).info(), image.info());
        assert_eq!(image.bits, 12);
        assert_eq!(image.white, [4095.0]);
        assert_eq!(image.black.values, [0.0]);
        let RawData::U16(data) = image.data else { panic!() };
        for y in 0..6 {
            for x in 0..8 {
                assert_eq!(data[y * 8 + x] as usize, (7 - x) * 14 + (y % 2) * 7 + y / 2 + 1);
            }
        }
    }

    #[test]
    fn malformed_streams_fail_closed() {
        let bytes = file(ramp());
        let strip_end = bytes.windows(48).position(|s| s == ramp()).unwrap() + 48;
        for mode in [Mode::Header, Mode::Full] {
            let limits = Limits { max_samples: 47, ..Default::default() };
            assert!(matches!(arw::decode(&bytes, mode, &limits), Err(RawError::Limit(_))));
            assert!(arw::decode(&bytes[..strip_end - 1], mode, &Limits::default()).is_err());
        }
        for (offset, value) in [(0, 0), (0, 0b11011111), (44, 0), (47, 1)] {
            let mut strip = ramp();
            strip[offset] = value;
            assert!(matches!(arw::decode(&file(strip), Mode::Full, &Limits::default()), Err(RawError::Corrupt(_))));
        }
    }
}
