//! What a file is. Only its content decides, and never its ending.

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    Heic,
    Jpg,
    Png,
    Webp,
    Tiff,
    Bmp,
    Svg,
    Gif,
    Pdf,
    Mp3,
    Wav,
    Flac,
    M4a,
    Ogg,
    Aac,
    Mov,
    Mp4,
    Mkv,
    Webm,
    Avi,
    Txt,
}

use Kind::*;

impl Kind {
    pub const ALL: [Self; 21] = [
        Heic, Jpg, Png, Webp, Tiff, Bmp, Svg, Gif, Pdf, Mp3, Wav, Flac, M4a, Ogg, Aac, Mov, Mp4,
        Mkv, Webm, Avi, Txt,
    ];

    /// The ending of a result, and the word for this kind between the parts of the program.
    pub fn word(self) -> &'static str {
        match self {
            Heic => "heic",
            Jpg => "jpg",
            Png => "png",
            Webp => "webp",
            Tiff => "tiff",
            Bmp => "bmp",
            Svg => "svg",
            Gif => "gif",
            Pdf => "pdf",
            Mp3 => "mp3",
            Wav => "wav",
            Flac => "flac",
            M4a => "m4a",
            Ogg => "ogg",
            Aac => "aac",
            Mov => "mov",
            Mp4 => "mp4",
            Mkv => "mkv",
            Webm => "webm",
            Avi => "avi",
            Txt => "txt",
        }
    }

    pub fn of(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.word() == word)
    }

    /// Whether it has a sound or moves. FFmpeg converts those.
    pub fn is_stream(self) -> bool {
        self.is_sound() || self.is_video()
    }

    pub fn is_sound(self) -> bool {
        matches!(self, Mp3 | Wav | Flac | M4a | Ogg | Aac)
    }

    pub fn is_video(self) -> bool {
        matches!(self, Mov | Mp4 | Mkv | Webm | Avi)
    }

    /// Whether it usually shows text or drawings, whose colors must not be halved.
    pub fn is_drawn(self) -> bool {
        matches!(self, Png | Bmp | Gif | Svg | Pdf)
    }
}

/// So much of a file is enough to know it.
pub const HEAD: usize = 8192;

/// The kind of a file from its first bytes. Everything that nobody can convert is nothing.
pub fn read(head: &[u8]) -> Option<Kind> {
    let begins = |with: &[u8]| head.starts_with(with);
    let at = |from: usize, with: &[u8]| head.get(from..).is_some_and(|rest| rest.starts_with(with));
    if begins(b"\x89PNG\r\n\x1a\n") {
        return Some(Png);
    }
    if begins(b"\xff\xd8\xff") {
        return Some(Jpg);
    }
    if begins(b"GIF87a") || begins(b"GIF89a") {
        return Some(Gif);
    }
    if begins(b"RIFF") || begins(b"RF64") {
        return match head.get(8..12)? {
            b"WEBP" => Some(Webp),
            b"WAVE" => Some(Wav),
            b"AVI " => Some(Avi),
            _ => None,
        };
    }
    if begins(b"II*\0") || begins(b"MM\0*") {
        return Some(Tiff);
    }
    if begins(b"BM")
        && head
            .get(14..18)
            .is_some_and(|size| matches!(size[0], 12 | 40..=124))
    {
        return Some(Bmp);
    }
    if begins(b"fLaC") {
        return Some(Flac);
    }
    if begins(b"OggS") {
        // Ogg can hold a video too. Only its sound is ours.
        let packet = 27 + usize::from(*head.get(26)?);
        return (at(packet, b"\x01vorbis") || at(packet, b"OpusHead") || at(packet, b"\x7fFLAC"))
            .then_some(Ogg);
    }
    if begins(b"\x1a\x45\xdf\xa3") {
        let holds = |word: &[u8]| head.windows(word.len()).take(64).any(|part| part == word);
        return if holds(b"webm") {
            Some(Webm)
        } else {
            holds(b"matroska").then_some(Mkv)
        };
    }
    if at(4, b"ftyp") {
        return brand(head);
    }
    if [&b"moov"[..], b"mdat", b"wide", b"free", b"skip", b"pnot"]
        .iter()
        .any(|word| at(4, word))
    {
        return Some(Mov);
    }
    let first = head.get(..1024).unwrap_or(head);
    if first.windows(5).any(|part| part == b"%PDF-") {
        return Some(Pdf);
    }
    sound(head).or_else(|| drawing(head).then_some(Svg))
}

/// The family of MP4 names itself, and then everything that it is compatible with.
fn brand(head: &[u8]) -> Option<Kind> {
    let size = u32::from_be_bytes(head.get(..4)?.try_into().ok()?) as usize;
    let all = head.get(8..size.min(head.len()))?;
    let own = all.get(..4)?;
    let brands = all.as_chunks::<4>().0;
    if own == b"qt  " {
        return Some(Mov);
    }
    if own.starts_with(b"M4A") || own.starts_with(b"M4B") {
        return Some(M4a);
    }
    if brands.iter().any(|one| one == b"avif" || one == b"avis") {
        return None;
    }
    let is_heic = |one: &[u8; 4]| [b"heic", b"heix", b"heim", b"heis"].contains(&one);
    if brands.iter().any(is_heic) {
        return Some(Heic);
    }
    if own == b"mif1" || own == b"msf1" {
        return None;
    }
    let is_video = |one: &[u8; 4]| {
        let start = &one[..3];
        [
            &b"iso"[..],
            b"mp4",
            b"avc",
            b"M4V",
            b"3gp",
            b"3g2",
            b"MSN",
            b"das",
            b"hvc",
            b"f4v",
        ]
        .contains(&start)
    };
    brands.iter().any(is_video).then_some(Mp4)
}

/// MP3 and AAC have no name. Their frames begin with a fixed pattern, sometimes after a tag.
fn sound(head: &[u8]) -> Option<Kind> {
    let mut from = 0;
    if head.starts_with(b"ID3") {
        let size = head.get(6..10)?;
        let size = size
            .iter()
            .fold(0, |all, part| all << 7 | usize::from(part & 0x7f));
        from = 10 + size;
        if from + 4 > head.len() {
            // A cover fills the beginning. Nearly every file with this tag is an MP3.
            return Some(Mp3);
        }
    }
    let frame = head.get(from..)?;
    if frame.starts_with(b"fLaC") {
        return Some(Flac);
    }
    let (first, second) = (*frame.first()?, *frame.get(1)?);
    if first != 0xff || second & 0xe0 != 0xe0 {
        return None;
    }
    if second & 0xf6 == 0xf0 {
        return Some(Aac);
    }
    let length = frame_length(frame)?;
    // One pattern can be an accident, two of them are not.
    let next = frame.get(length..length + 2);
    next.is_none_or(|next| next[0] == 0xff && next[1] & 0xe0 == 0xe0)
        .then_some(Mp3)
}

fn frame_length(frame: &[u8]) -> Option<usize> {
    const FIRST: [usize; 15] = [
        0, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320,
    ];
    const LATER: [usize; 15] = [0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160];
    let (version, layer) = (frame.get(1)? >> 3 & 3, frame.get(1)? >> 1 & 3);
    let (rate, speed) = (usize::from(frame.get(2)? >> 4), frame.get(2)? >> 2 & 3);
    if layer != 1 || version == 1 || rate == 0 || rate == 15 || speed == 3 {
        return None;
    }
    let is_first = version == 3;
    let speed = [44_100, 48_000, 32_000][usize::from(speed)]
        / match version {
            3 => 1,
            2 => 2,
            _ => 4,
        };
    let rate = if is_first { FIRST } else { LATER }[rate] * 1000;
    let padding = usize::from(frame.get(2)? >> 1 & 1);
    Some(if is_first { 144 } else { 72 } * rate / speed + padding)
}

fn drawing(head: &[u8]) -> bool {
    let end = match std::str::from_utf8(head) {
        Ok(_) => head.len(),
        // Only the last letter may be cut off.
        Err(error) if error.error_len().is_none() => error.valid_up_to(),
        Err(_) => return false,
    };
    let text = std::str::from_utf8(&head[..end]).unwrap_or_default();
    let mut rest = text.trim_start_matches('\u{feff}').trim_start();
    loop {
        let end = if rest.starts_with("<?") {
            "?>"
        } else if rest.starts_with("<!--") {
            "-->"
        } else if rest.starts_with("<!DOCTYPE") {
            if rest
                .find('[')
                .is_some_and(|at| at < rest.find('>').unwrap_or(0))
            {
                "]>"
            } else {
                ">"
            }
        } else {
            break;
        };
        let Some((_, after)) = rest.split_once(end) else {
            return false;
        };
        rest = after.trim_start();
    }
    let Some(name) = rest.strip_prefix('<') else {
        return false;
    };
    let name = name
        .split(|one: char| one.is_whitespace() || one == '>' || one == '/')
        .next();
    name.is_some_and(|name| name == "svg" || name.ends_with(":svg"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn family(brands: &[&[u8; 4]]) -> Vec<u8> {
        let mut head = (8 + 4 + 4 * brands.len() as u32).to_be_bytes().to_vec();
        head.extend(b"ftyp");
        head.extend(brands[0]);
        head.extend([0; 4]);
        for brand in &brands[1..] {
            head.extend(*brand);
        }
        head
    }

    #[test]
    fn the_content_decides_cr3() {
        let mp3 = {
            let mut all = vec![0u8; 900];
            all[..3].copy_from_slice(&[0xff, 0xfb, 0x90]);
            all[417..419].copy_from_slice(&[0xff, 0xfb]);
            all
        };
        let ogg = |packet: &[u8]| {
            let mut all = b"OggS".to_vec();
            all.resize(26, 0);
            all.extend([1, 30]);
            all.extend(packet);
            all
        };
        let cases: Vec<(Vec<u8>, Option<Kind>)> = vec![
            (b"\x89PNG\r\n\x1a\nrest".to_vec(), Some(Png)),
            (b"\xff\xd8\xff\xe0rest".to_vec(), Some(Jpg)),
            (b"GIF89arest".to_vec(), Some(Gif)),
            (b"RIFF\0\0\0\0WEBPVP8 ".to_vec(), Some(Webp)),
            (b"RIFF\0\0\0\0WAVEfmt ".to_vec(), Some(Wav)),
            (b"RIFF\0\0\0\0AVI LIST".to_vec(), Some(Avi)),
            (b"RIFF\0\0\0\0sfbk".to_vec(), None),
            (b"II*\0\x08\0\0\0".to_vec(), Some(Tiff)),
            (family(&[b"heic", b"mif1", b"heic"]), Some(Heic)),
            (family(&[b"mif1", b"heic"]), Some(Heic)),
            (family(&[b"avif", b"mif1"]), None),
            (family(&[b"qt  "]), Some(Mov)),
            (family(&[b"M4A ", b"isom"]), Some(M4a)),
            (family(&[b"isom", b"mp42"]), Some(Mp4)),
            (b"\0\0\0\x08wide\0\0\0\0mdat".to_vec(), Some(Mov)),
            (b"\x1a\x45\xdf\xa3\x01\0\0\0\x42\x82\x84webm".to_vec(), Some(Webm)),
            (b"\x1a\x45\xdf\xa3\x01\0\0\0\x42\x82\x88matroska".to_vec(), Some(Mkv)),
            (b"junk\n%PDF-1.7".to_vec(), Some(Pdf)),
            (mp3, Some(Mp3)),
            (b"ID3\x03\0\0\x7f\x7f\x7f\x7f".to_vec(), Some(Mp3)),
            (b"\xff\xf1\x50\x80".to_vec(), Some(Aac)),
            (ogg(b"\x01vorbis"), Some(Ogg)),
            (ogg(b"\x80theora"), None),
            (b"fLaC\0\0\0\x22".to_vec(), Some(Flac)),
            (b"\xef\xbb\xbf<?xml version=\"1.0\"?>\n<!-- a --><!DOCTYPE svg PUBLIC \"-//W3C\">\n<svg width=\"1\">".to_vec(), Some(Svg)),
            (b"<svg:svg xmlns:svg='x'>".to_vec(), Some(Svg)),
            (b"<html><svg></svg></html>".to_vec(), None),
            (b"AC1027 a drawing".to_vec(), None),
            (b"PK\x03\x04".to_vec(), None),
            (b"BM".to_vec(), None),
            (Vec::new(), None),
        ];
        for (head, kind) in cases {
            assert_eq!(read(&head), kind, "{:?}", String::from_utf8_lossy(&head));
        }
        for kind in Kind::ALL {
            assert_eq!(Kind::of(kind.word()), Some(kind));
        }
    }

    #[test]
    fn no_beginning_of_any_file_stops_the_program() {
        let mut seed = 7u32;
        for _ in 0..1_000 {
            let mut head = [0u8; 40];
            for byte in &mut head {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                *byte = (seed >> 24) as u8;
            }
            for start in [
                &b""[..],
                b"RIFF",
                b"BM",
                b"OggS",
                b"ID3",
                b"\xff\xfb",
                b"\0\0\0\x10ftyp",
            ] {
                let mut all = start.to_vec();
                all.extend(head);
                for length in 0..all.len() {
                    let _ = read(&all[..length]);
                }
            }
        }
    }
}
