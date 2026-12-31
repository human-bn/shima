//! How much space the results will need. A guess is enough: it only decides whether the user is asked.

use converter::kinds::Kind;

/// One page of a PDF in this many pixels, at 200 dots per inch.
const PAGE: f64 = 1700.0 * 2200.0;

/// The size of the results of one file.
pub fn size(from: Kind, to: Kind, bytes: u64, pages: u32) -> u64 {
    use Kind::*;
    if from == Pdf {
        let page = match to {
            Png => 1.45,
            Jpg => 0.35,
            _ => 0.002,
        };
        return (page * PAGE * f64::from(pages.max(1))) as u64;
    }
    // Photos are pressed much harder than a PNG or a TIFF can be.
    let is_pressed = matches!(from, Heic | Jpg | Webp | Gif);
    let share = match to {
        Png if from == Heic => 7.0,
        Png if from == Svg => 20.0,
        Png if is_pressed => 4.0,
        Png => 1.0,
        Tiff if from == Heic => 10.0,
        Tiff if is_pressed => 5.0,
        Tiff => 1.5,
        Jpg | Pdf if from == Heic => 1.8,
        Heic => 1.5,
        Wav if matches!(from, Mp3 | M4a | Ogg | Aac) => 10.0,
        Wav if from == Flac => 2.0,
        Wav | Mp3 | M4a | Aac | Ogg if from.is_video() => 0.1,
        Mp3 | M4a | Aac | Ogg if from == Wav => 0.15,
        Mp3 | M4a | Aac | Ogg if from == Flac => 0.25,
        Flac if from != Wav => 6.0,
        Mp4 if from.is_sound() => 1.3,
        Mp4 | Webm if from == Gif => 0.7,
        Mp4 if !matches!(from, Mov | Mkv) => 1.5,
        _ => 1.0,
    };
    (share * bytes as f64) as u64
}

/// From here on, the user is asked first.
pub const MANY: u32 = 20;
pub const LARGE: u64 = 500_000_000;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_guess_fits_the_boards_and_real_files_cr15() {
        let of = |from, to, bytes, pages| size(from, to, bytes, pages) as f64;
        // ConvMany: 240 pages need about 1.3 GB.
        assert!((1.2e9..1.4e9).contains(&of(Kind::Pdf, Kind::Png, 40_000_000, 240)));
        // A photo with 12 megapixels had 3.3 MB, and 23.5 MB as a PNG.
        assert!((2.0e7..2.6e7).contains(&of(Kind::Heic, Kind::Png, 3_300_000, 1)));
        // One hour of sound had 635 MB, and 73 MB as an M4A.
        assert!((7.0e7..1.1e8).contains(&of(Kind::Wav, Kind::M4a, 635_000_000, 1)));
        assert_eq!(size(Kind::Mov, Kind::Mp4, 1_000, 1), 1_000);
        for from in Kind::ALL {
            for to in Kind::ALL {
                assert!(size(from, to, 1_000_000, 1) > 0);
            }
        }
    }
}
