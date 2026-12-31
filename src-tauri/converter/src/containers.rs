//! Puts a color profile and the kept details into a finished picture, and takes everything else out.

use std::io::{self, Read, Seek, SeekFrom};

use crate::kinds::Kind;

/// Whether a file reaches its own end. macOS draws the first half of a cut photo without a word.
pub fn is_whole(kind: Kind, file: &[u8]) -> bool {
    let long = |at: usize| file.get(at..)?.first_chunk().copied();
    let fits = |size: Option<u64>| size.is_some_and(|size| size <= file.len() as u64);
    match kind {
        Kind::Jpg => parts(file)
            .and_then(|(_, pixels)| first_end(pixels))
            .is_some(),
        Kind::Png => {
            let mut at = 8;
            while let Some(size) = long(at).map(|size| u32::from_be_bytes(size) as usize) {
                let name = at + 4;
                let part = name
                    .checked_add(size + 4)
                    .and_then(|end| file.get(name..end));
                // Every part has a checksum of its own.
                let (Some(part), Some(sum)) = (part, long(at + 8 + size)) else {
                    return false;
                };
                let is_needed = part[0].is_ascii_uppercase();
                if is_needed && checksum(part) != u32::from_be_bytes(sum) {
                    return false;
                }
                if part.starts_with(b"IEND") {
                    return true;
                }
                at += size + 12;
            }
            false
        }
        Kind::Gif => file.iter().rev().find(|byte| **byte != 0) == Some(&0x3b),
        Kind::Webp => fits(long(4).map(|size| u64::from(u32::from_le_bytes(size)) + 8)),
        Kind::Bmp => fits(long(2).map(|size| u32::from_le_bytes(size).into())),
        Kind::Heic => is_stream_whole(kind, &mut io::Cursor::new(file)),
        _ => true,
    }
}

/// The checksum of the parts of a PNG.
fn checksum(bytes: &[u8]) -> u32 {
    let mut sum = u32::MAX;
    for byte in bytes {
        sum ^= u32::from(*byte);
        for _ in 0..8 {
            sum = if sum & 1 == 1 {
                0xedb8_8320 ^ (sum >> 1)
            } else {
                sum >> 1
            };
        }
    }
    !sum
}

/// The same for sound and videos, which are too long to be read as a whole. Only the lengths that they
/// state themselves are compared.
pub fn is_stream_whole(kind: Kind, file: &mut (impl Read + Seek)) -> bool {
    let Ok(length) = file.seek(SeekFrom::End(0)) else {
        return false;
    };
    let mut head = |at: u64| {
        let mut head = [0; 16];
        file.seek(SeekFrom::Start(at)).ok()?;
        let mut read = 0;
        while let Ok(more @ 1..) = file.read(&mut head[read..]) {
            read += more;
        }
        (read >= 8).then_some(head)
    };
    match kind {
        Kind::Wav | Kind::Avi => head(0).is_some_and(|head| {
            let size = u32::from_le_bytes([head[4], head[5], head[6], head[7]]);
            // A recording that was written into a pipe does not know its length.
            matches!(size, 0 | u32::MAX) || u64::from(size) <= length
        }),
        Kind::Heic | Kind::Mp4 | Kind::Mov | Kind::M4a => {
            let mut at = 0;
            while at < length {
                let Some(head) = head(at) else {
                    return false;
                };
                let size = match u32::from_be_bytes([head[0], head[1], head[2], head[3]]) {
                    0 => return true,
                    1 => u64::from_be_bytes(*head[8..].first_chunk().unwrap_or(&[0; 8])),
                    size => size.into(),
                };
                if size < 8 {
                    return false;
                }
                at = at.saturating_add(size);
            }
            at == length
        }
        _ => true,
    }
}

/// The part of a JPG that holds one piece of a color profile.
const PROFILE: &[u8] = b"ICC_PROFILE\0";
const LONGEST_PIECE: usize = 65_519;

type JpgPart<'a> = (u8, &'a [u8]);

/// The parts of a JPG before its first line of pixels: the sign, and the content with its length.
fn parts(jpg: &[u8]) -> Option<(Vec<JpgPart<'_>>, &[u8])> {
    let mut rest = jpg.strip_prefix(b"\xff\xd8")?;
    let mut parts = Vec::new();
    loop {
        while rest.starts_with(b"\xff\xff") {
            rest = &rest[1..];
        }
        let (&[0xff, sign], after) = rest.split_first_chunk::<2>()? else {
            return None;
        };
        if sign == 0xda {
            return Some((parts, rest));
        }
        let length = usize::from(u16::from_be_bytes(*after.first_chunk()?));
        parts.push((sign, after.get(2..length)?));
        rest = &after[length..];
    }
}

fn part(all: &mut Vec<u8>, sign: u8, content: &[u8]) {
    all.extend([0xff, sign]);
    all.extend((content.len() as u16 + 2).to_be_bytes());
    all.extend(content);
}

/// A JPG with this profile and these details, and without anything else that is not needed to draw it.
/// Without a profile of its own, it keeps the one that it has.
pub fn clean_jpg(jpg: &[u8], profile: Option<&[u8]>, exif: Option<&[u8]>) -> Option<Vec<u8>> {
    let (parts, pixels) = parts(jpg)?;
    let mut all = b"\xff\xd8".to_vec();
    if let Some(exif) = exif {
        part(&mut all, 0xe1, &[b"Exif\0\0", exif].concat());
    }
    if let Some(profile) = profile.filter(|profile| !profile.is_empty()) {
        let pieces = profile.chunks(LONGEST_PIECE);
        let count = u8::try_from(pieces.len()).ok()?;
        for (number, piece) in (1..=count).zip(pieces) {
            part(&mut all, 0xe2, &[PROFILE, &[number, count], piece].concat());
        }
    }
    for (sign, content) in parts {
        let is_needed = match sign {
            // The first word tells how the colors are stored.
            0xee => content.starts_with(b"Adobe"),
            0xe2 => profile.is_none() && content.starts_with(PROFILE),
            0xe0..=0xef | 0xfe => false,
            _ => true,
        };
        if is_needed {
            part(&mut all, sign, content);
        }
    }
    // Some cameras put a second picture behind the end of the first one.
    let end = pixels.windows(2).rposition(|pair| pair == b"\xff\xd9")?;
    let end = first_end(pixels).unwrap_or(end);
    all.extend(&pixels[..end + 2]);
    Some(all)
}

/// Where the first picture ends. Inside of the pixels, the sign 0xff is always followed by a zero, by one
/// of eight signs, or by another part.
fn first_end(pixels: &[u8]) -> Option<usize> {
    let mut at = 0;
    while at + 1 < pixels.len() {
        if pixels[at] != 0xff {
            at += 1;
            continue;
        }
        match pixels[at + 1] {
            0xd9 => return Some(at),
            0x00 | 0xd0..=0xd7 => at += 2,
            0xff => at += 1,
            _ => at += 2 + usize::from(u16::from_be_bytes(*pixels.get(at + 2..)?.first_chunk()?)),
        }
    }
    None
}

/// The size of a JPG, its channels, and whether its colors are stored inverted.
pub fn jpg_facts(jpg: &[u8]) -> Option<(u32, u32, u8, bool)> {
    let (parts, _) = parts(jpg)?;
    let (_, frame) = parts
        .iter()
        .find(|(sign, _)| matches!(sign, 0xc0..=0xcf) && ![0xc4, 0xc8, 0xcc].contains(sign))?;
    let side = |at: usize| {
        Some(u32::from(u16::from_be_bytes(
            *frame.get(at..)?.first_chunk()?,
        )))
    };
    let is_adobe = parts
        .iter()
        .any(|(sign, content)| *sign == 0xee && content.starts_with(b"Adobe"));
    Some((side(3)?, side(1)?, *frame.get(5)?, is_adobe))
}

/// The color profile inside of a JPG.
pub fn jpg_profile(jpg: &[u8]) -> Option<Vec<u8>> {
    let (parts, _) = parts(jpg)?;
    let mut pieces: Vec<_> = parts
        .into_iter()
        .filter(|(sign, _)| *sign == 0xe2)
        .filter_map(|(_, content)| content.strip_prefix(PROFILE))
        .filter(|piece| piece.len() > 2)
        .collect();
    pieces.sort_by_key(|piece| piece[0]);
    let all: Vec<u8> = pieces
        .into_iter()
        .flat_map(|piece| piece[2..].to_vec())
        .collect();
    (!all.is_empty()).then_some(all)
}

/// A WEBP with a profile and details around its picture.
pub fn full_webp(
    webp: &[u8],
    (width, height): (u32, u32),
    alpha: bool,
    profile: Option<&[u8]>,
    exif: Option<&[u8]>,
) -> Option<Vec<u8>> {
    if profile.is_none() && exif.is_none() {
        return Some(webp.to_vec());
    }
    let mut rest = webp.get(12..).filter(|_| webp.starts_with(b"RIFF"))?;
    let mut kept: Vec<u8> = Vec::new();
    while rest.len() >= 8 {
        let length = u32::from_le_bytes(*rest[4..].first_chunk()?) as usize;
        let whole = (8 + length.next_multiple_of(2)).min(rest.len());
        if [&b"VP8 "[..], b"VP8L", b"ALPH"].contains(&&rest[..4]) {
            kept.extend(&rest[..whole]);
        }
        rest = &rest[whole..];
    }
    let chunk = |name: &[u8; 4], content: &[u8]| {
        let mut all = name.to_vec();
        all.extend((content.len() as u32).to_le_bytes());
        all.extend(content);
        all.resize(all.len().next_multiple_of(2), 0);
        all
    };
    let mut facts = vec![
        (u8::from(profile.is_some()) << 5)
            | (u8::from(alpha) << 4)
            | (u8::from(exif.is_some()) << 3),
        0,
        0,
        0,
    ];
    facts.extend(&(width - 1).to_le_bytes()[..3]);
    facts.extend(&(height - 1).to_le_bytes()[..3]);
    let mut all = b"WEBP".to_vec();
    all.extend(chunk(b"VP8X", &facts));
    if let Some(profile) = profile {
        all.extend(chunk(b"ICCP", profile));
    }
    all.extend(kept);
    if let Some(exif) = exif {
        all.extend(chunk(b"EXIF", exif));
    }
    let mut file = b"RIFF".to_vec();
    file.extend((all.len() as u32).to_le_bytes());
    file.extend(all);
    Some(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jpg() -> Vec<u8> {
        let mut all = b"\xff\xd8".to_vec();
        part(&mut all, 0xe0, b"JFIF\0\x01\x01\0\0\x01\0\x01\0\0");
        part(&mut all, 0xe1, b"Exif\0\0a secret place");
        part(&mut all, 0xe2, b"ICC_PROFILE\0\x01\x01colors");
        part(&mut all, 0xed, b"Photoshop a name");
        part(&mut all, 0xfe, b"a comment");
        part(
            &mut all,
            0xc0,
            &[8, 0, 20, 0, 30, 3, 1, 0x22, 0, 2, 0x11, 1, 3, 0x11, 1],
        );
        all.extend(
            b"\xff\xda\0\x04ab\x01\xff\0\x02\xff\xd9 and a second picture with a secret\xff\xd9",
        );
        all
    }

    #[test]
    fn a_jpg_keeps_only_what_draws_it_cr38() {
        let own = clean_jpg(&jpg(), None, None).unwrap();
        let text = String::from_utf8_lossy(&own).into_owned();
        for gone in ["secret", "Photoshop", "comment", "JFIF", "second"] {
            assert!(!text.contains(gone), "{gone}");
        }
        assert!(own.ends_with(b"\x01\xff\0\x02\xff\xd9"));
        assert_eq!(jpg_profile(&own).as_deref(), Some(&b"colors"[..]));
        assert_eq!(jpg_facts(&own), Some((30, 20, 3, false)));
        let long = vec![7; 100_000];
        let new = clean_jpg(&own, Some(&long), Some(b"II*\0")).unwrap();
        assert_eq!(jpg_profile(&new), Some(long));
        assert!(new[2..].starts_with(b"\xff\xe1\0\x0cExif\0\0II*\0"));
        for length in 0..own.len() {
            let _ = clean_jpg(&own[..length], None, None);
        }
    }

    #[test]
    fn a_file_that_ends_too_early_is_noticed_cr25() {
        let png = b"\x89PNG\r\n\x1a\n\0\0\0\0IEND\xae\x42\x60\x82".to_vec();
        let heic = b"\0\0\0\x0cftypheic\0\0\0\x0bmdatabc".to_vec();
        let mut webp = b"RIFF\x08\0\0\0WEBPabcd".to_vec();
        let mut bmp = b"BM\x0a\0\0\0abcd".to_vec();
        for (kind, mut file) in [
            (Kind::Jpg, jpg()),
            (Kind::Png, png),
            (Kind::Gif, b"GIF89a....;\0".to_vec()),
            (Kind::Heic, heic),
            (Kind::Webp, std::mem::take(&mut webp)),
            (Kind::Bmp, std::mem::take(&mut bmp)),
        ] {
            assert!(is_whole(kind, &file), "{kind:?}");
            // The second picture behind the first one may be cut.
            let end = if kind == Kind::Jpg { 60 } else { 5 };
            file.truncate(file.len() - end);
            assert!(!is_whole(kind, &file), "{kind:?}");
            for length in 0..file.len() {
                let _ = is_whole(kind, &file[..length]);
            }
        }
    }

    #[test]
    fn a_long_file_is_only_read_where_it_states_its_length_cr25() {
        let whole = |kind, file: &[u8]| is_stream_whole(kind, &mut io::Cursor::new(file));
        let film = b"\0\0\0\x0cftypisom\0\0\0\x01mdat\0\0\0\0\0\0\0\x12xy\0\0\0\x08moov";
        assert!(whole(Kind::Mp4, film));
        assert!(!whole(Kind::Mp4, &film[..film.len() - 3]));
        assert!(!whole(Kind::Mp4, &film[..20]));
        assert!(whole(Kind::Wav, b"RIFF\x08\0\0\0WAVEabcd"));
        assert!(!whole(Kind::Wav, b"RIFF\x18\0\0\0WAVEabcd"));
        assert!(whole(Kind::Wav, b"RIFF\xff\xff\xff\xffWAVEabcd"));
    }

    #[test]
    fn a_webp_gets_its_profile_and_its_details() {
        let mut webp = b"RIFF\x0e\0\0\0WEBPVP8L\x01\0\0\0x\0".to_vec();
        assert_eq!(
            full_webp(&webp, (3, 2), false, None, None),
            Some(webp.clone())
        );
        let full = full_webp(&webp, (300, 2), true, Some(b"abc"), Some(b"de")).unwrap();
        let length = u32::from_le_bytes(full[4..8].try_into().unwrap()) as usize;
        assert_eq!(length + 8, full.len());
        assert_eq!(&full[8..20], b"WEBPVP8X\x0a\0\0\0");
        assert_eq!(full[20..30], [0b11_1000, 0, 0, 0, 43, 1, 0, 1, 0, 0]);
        assert_eq!(
            &full[30..],
            b"ICCP\x03\0\0\0abc\0VP8L\x01\0\0\0x\0EXIF\x02\0\0\0de"
        );
        webp.truncate(5);
        assert_eq!(full_webp(&webp, (3, 2), false, Some(b"a"), None), None);
    }
}
