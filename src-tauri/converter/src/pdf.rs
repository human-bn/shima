//! Writes a picture into a PDF of one page.

use miniz_oxide::deflate::compress_to_vec_zlib;

/// The longest side of a page in points, which is the height of a sheet of paper. A smaller picture keeps
/// its size.
const LONGEST: f64 = 792.0;

pub enum Pixels<'a> {
    /// A whole JPG, whose quality stays. Its colors can be stored inverted.
    Jpg { file: &'a [u8], inverted: bool },
    /// Eight bits for each channel, line by line, and the transparency apart from them.
    Plain {
        colors: &'a [u8],
        alpha: Option<&'a [u8]>,
    },
}

pub struct Picture<'a> {
    pub width: u32,
    pub height: u32,
    pub channels: u8,
    pub profile: Option<&'a [u8]>,
    pub pixels: Pixels<'a>,
    /// How the picture has to be turned, as a number of a camera from 1 to 8.
    pub turn: u8,
}

/// Every line as the difference to the line above it, which is much shorter.
fn pressed(plain: &[u8], line: usize) -> Vec<u8> {
    let mut all = Vec::with_capacity(plain.len() + plain.len() / line.max(1) + 1);
    let mut above = vec![0; line];
    for own in plain.chunks(line) {
        all.push(2);
        all.extend(
            own.iter()
                .zip(&above)
                .map(|(one, up)| one.wrapping_sub(*up)),
        );
        above[..own.len()].copy_from_slice(own);
    }
    compress_to_vec_zlib(&all, 6)
}

struct File {
    all: Vec<u8>,
    places: Vec<usize>,
}

impl File {
    fn object(&mut self, facts: &str, content: Option<&[u8]>) {
        self.places.push(self.all.len());
        let number = self.places.len();
        self.all.extend(format!("{number} 0 obj\n").bytes());
        match content {
            None => self.all.extend(facts.bytes()),
            Some(content) => {
                let facts = format!("<< {facts} /Length {} >>\nstream\n", content.len());
                self.all.extend(facts.bytes());
                self.all.extend(content);
                self.all.extend(b"\nendstream");
            }
        }
        self.all.extend(b"\nendobj\n");
    }
}

pub fn write(picture: &Picture) -> Vec<u8> {
    let Picture {
        width,
        height,
        channels,
        ..
    } = *picture;
    let is_turned = picture.turn >= 5;
    let (wide, high) = if is_turned {
        (height, width)
    } else {
        (width, height)
    };
    let scale = (LONGEST / f64::from(wide.max(high))).min(1.0);
    let (wide, high) = (f64::from(wide) * scale, f64::from(high) * scale);
    // The picture fills the square from 0 to 1. This moves it onto the page, turned upright.
    let place = match picture.turn {
        2 => [-wide, 0.0, 0.0, high, wide, 0.0],
        3 => [-wide, 0.0, 0.0, -high, wide, high],
        4 => [wide, 0.0, 0.0, -high, 0.0, high],
        5 => [0.0, -high, -wide, 0.0, wide, high],
        6 => [0.0, -high, wide, 0.0, 0.0, high],
        7 => [0.0, high, wide, 0.0, 0.0, 0.0],
        8 => [0.0, high, -wide, 0.0, wide, 0.0],
        _ => [wide, 0.0, 0.0, high, 0.0, 0.0],
    };
    let place = place.map(|one| format!("{one:.3}")).join(" ");
    let (plain, inside) = match channels {
        1 => ("/DeviceGray", 1),
        4 => ("/DeviceCMYK", 4),
        _ => ("/DeviceRGB", 3),
    };
    let alpha = match picture.pixels {
        Pixels::Plain { alpha, .. } => alpha,
        Pixels::Jpg { .. } => None,
    };
    // The numbers of the parts that not every picture has.
    let profile = picture.profile.map(|_| 6);
    let mask = alpha.map(|_| if profile.is_some() { 7 } else { 6 });
    let colors = profile.map_or_else(
        || plain.into(),
        |number| format!("[/ICCBased {number} 0 R]"),
    );
    let mut file = File {
        all: b"%PDF-1.5\n%\xe2\xe3\xcf\xd3\n".to_vec(),
        places: Vec::new(),
    };
    file.object("<< /Type /Catalog /Pages 2 0 R >>", None);
    file.object("<< /Type /Pages /Kids [3 0 R] /Count 1 >>", None);
    file.object(
        &format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {wide:.3} {high:.3}] /Contents 4 0 R /Resources << /XObject << /P 5 0 R >> >> >>"),
        None,
    );
    file.object("", Some(format!("q {place} cm /P Do Q").as_bytes()));
    let mut facts = format!(
        "/Type /XObject /Subtype /Image /Width {width} /Height {height} /BitsPerComponent 8 /ColorSpace {colors}"
    );
    if let Some(number) = mask {
        facts.push_str(&format!(" /SMask {number} 0 R"));
    }
    match picture.pixels {
        Pixels::Jpg {
            file: jpg,
            inverted,
        } => {
            facts.push_str(" /Filter /DCTDecode");
            if inverted && channels == 4 {
                facts.push_str(" /Decode [1 0 1 0 1 0 1 0]");
            }
            file.object(&facts, Some(jpg));
        }
        Pixels::Plain { colors, .. } => {
            facts.push_str(&packed(channels, width));
            file.object(
                &facts,
                Some(&pressed(colors, width as usize * usize::from(channels))),
            );
        }
    }
    if let Some(profile) = picture.profile {
        file.object(
            &format!("/N {inside} /Alternate {plain} /Filter /FlateDecode"),
            Some(&compress_to_vec_zlib(profile, 6)),
        );
    }
    if let Some(alpha) = alpha {
        let facts = format!(
            "/Type /XObject /Subtype /Image /Width {width} /Height {height} /BitsPerComponent 8 /ColorSpace /DeviceGray{}",
            packed(1, width)
        );
        file.object(&facts, Some(&pressed(alpha, width as usize)));
    }
    let File { mut all, places } = file;
    let start = all.len();
    all.extend(format!("xref\n0 {}\n0000000000 65535 f \n", places.len() + 1).bytes());
    for place in &places {
        all.extend(format!("{place:010} 00000 n \n").bytes());
    }
    all.extend(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{start}\n%%EOF\n",
            places.len() + 1
        )
        .bytes(),
    );
    all
}

fn packed(channels: u8, width: u32) -> String {
    format!(
        " /Filter /FlateDecode /DecodeParms << /Predictor 12 /Colors {channels} /BitsPerComponent 8 /Columns {width} >>"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use miniz_oxide::inflate::decompress_to_vec_zlib;

    #[test]
    fn every_line_comes_back_and_every_part_is_found() {
        let colors: Vec<u8> = (0..4 * 3 * 3).map(|one| (one * 37 % 251) as u8).collect();
        let back = decompress_to_vec_zlib(&pressed(&colors, 12)).unwrap();
        let mut above = vec![0u8; 12];
        let mut lines = Vec::new();
        for line in back.chunks(13) {
            assert_eq!(line[0], 2);
            for (up, one) in above.iter_mut().zip(&line[1..]) {
                *up = up.wrapping_add(*one);
            }
            lines.extend(above.clone());
        }
        assert_eq!(lines, colors);
        let pdf = write(&Picture {
            width: 4,
            height: 3,
            channels: 3,
            profile: Some(b"colors"),
            pixels: Pixels::Plain {
                colors: &colors,
                alpha: Some(&[255; 12]),
            },
            turn: 6,
        });
        let text = String::from_utf8_lossy(&pdf);
        assert!(text.contains("/MediaBox [0 0 3.000 4.000]") && text.contains("/SMask 7 0 R"));
        let start: usize = text
            .rsplit("startxref\n")
            .next()
            .unwrap()
            .lines()
            .next()
            .unwrap()
            .parse()
            .unwrap();
        assert!(pdf[start..].starts_with(b"xref\n0 8\n"));
        let table = String::from_utf8_lossy(&pdf[start..]).into_owned();
        for (number, line) in table.lines().skip(3).take(7).enumerate() {
            let at: usize = line[..10].parse().unwrap();
            assert!(
                pdf[at..].starts_with(format!("{} 0 obj", number + 1).as_bytes()),
                "{line}"
            );
        }
    }

    #[test]
    fn a_large_photo_fits_on_a_sheet() {
        let pdf = write(&Picture {
            width: 4032,
            height: 3024,
            channels: 3,
            profile: None,
            pixels: Pixels::Jpg {
                file: b"a jpg",
                inverted: false,
            },
            turn: 1,
        });
        assert!(String::from_utf8_lossy(&pdf).contains("/MediaBox [0 0 792.000 594.000]"));
    }
}
