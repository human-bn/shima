//! The few details of a photo that a result keeps: when it was taken, and how. Everything else is left out,
//! so nothing can be forgotten.

/// A number of a camera, such as 1/250.
pub type Share = (u32, u32);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Details {
    /// As in “2026:12:20 12:40:00”.
    pub taken: Option<String>,
    pub offset: Option<String>,
    pub maker: Option<String>,
    pub model: Option<String>,
    pub exposure: Option<Share>,
    pub aperture: Option<Share>,
    pub speed: Option<u16>,
    pub length: Option<Share>,
    pub length_35: Option<u16>,
    /// The correction of the exposure, with its sign.
    pub bias: Option<(i32, i32)>,
}

enum Value {
    Text(String),
    Short(u16),
    Share(u32, u32),
    Signed(i32, i32),
    Long(u32),
    Version,
}

impl Value {
    fn kind(&self) -> (u16, u32) {
        match self {
            Self::Text(text) => (2, text.len() as u32 + 1),
            Self::Short(_) => (3, 1),
            Self::Long(_) => (4, 1),
            Self::Share(..) => (5, 1),
            Self::Signed(..) => (10, 1),
            Self::Version => (7, 4),
        }
    }

    fn bytes(&self) -> Vec<u8> {
        match self {
            Self::Text(text) => [text.as_bytes(), &[0]].concat(),
            Self::Short(value) => value.to_le_bytes().into(),
            Self::Long(value) => value.to_le_bytes().into(),
            Self::Share(top, bottom) => [top.to_le_bytes(), bottom.to_le_bytes()].concat(),
            Self::Signed(top, bottom) => [top.to_le_bytes(), bottom.to_le_bytes()].concat(),
            Self::Version => b"0232".to_vec(),
        }
    }
}

/// A list of entries at this place, with their longer values behind it.
fn list(entries: &[(u16, Value)], at: u32) -> Vec<u8> {
    let mut values = Vec::new();
    let behind = at + 2 + 12 * entries.len() as u32 + 4;
    let mut all = (entries.len() as u16).to_le_bytes().to_vec();
    for (tag, value) in entries {
        let (kind, count) = value.kind();
        all.extend(tag.to_le_bytes());
        all.extend(kind.to_le_bytes());
        all.extend(count.to_le_bytes());
        let mut bytes = value.bytes();
        if bytes.len() <= 4 {
            bytes.resize(4, 0);
            all.extend(bytes);
        } else {
            all.extend((behind + values.len() as u32).to_le_bytes());
            bytes.resize(bytes.len().next_multiple_of(2), 0);
            values.extend(bytes);
        }
    }
    all.extend(0u32.to_le_bytes());
    all.extend(values);
    all
}

impl Details {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// The details in the form of a photo, or nothing if there are none.
    pub fn exif(&self) -> Option<Vec<u8>> {
        if self.is_empty() {
            return None;
        }
        let text = |tag: u16, text: &Option<String>| {
            let text = text.as_ref().filter(|text| text.len() < 200)?;
            Some((tag, Value::Text(text.clone())))
        };
        let share = |tag: u16, value: Option<Share>| Some((tag, Value::Share(value?.0, value?.1)));
        let short = |tag: u16, value: Option<u16>| Some((tag, Value::Short(value?)));
        let inner: Vec<_> = [
            share(0x829a, self.exposure),
            share(0x829d, self.aperture),
            short(0x8827, self.speed),
            Some((0x9000, Value::Version)),
            text(0x9003, &self.taken),
            text(0x9011, &self.offset),
            self.bias
                .map(|(top, bottom)| (0x9204, Value::Signed(top, bottom))),
            share(0x920a, self.length),
            short(0xa405, self.length_35),
        ]
        .into_iter()
        .flatten()
        .collect();
        let outer = |inside: u32| -> Vec<(u16, Value)> {
            [
                text(0x010f, &self.maker),
                text(0x0110, &self.model),
                text(0x0132, &self.taken),
                Some((0x8769, Value::Long(inside))),
            ]
            .into_iter()
            .flatten()
            .collect()
        };
        let inside = 8 + list(&outer(0), 8).len() as u32;
        let mut all = b"II*\0\x08\0\0\0".to_vec();
        all.extend(list(&outer(inside), 8));
        all.extend(list(&inner, inside));
        Some(all)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_kept_details_are_written_cr38() {
        assert_eq!(Details::default().exif(), None);
        let details = Details {
            taken: Some("2026:12:20 12:40:00".into()),
            maker: Some("Apple".into()),
            model: Some("iPhone 17".into()),
            exposure: Some((1, 250)),
            speed: Some(64),
            bias: Some((-1, 3)),
            ..Details::default()
        };
        let exif = details.exif().unwrap();
        let word = |at: usize| u16::from_le_bytes([exif[at], exif[at + 1]]);
        let long = |at: usize| u32::from_le_bytes(exif[at..at + 4].try_into().unwrap());
        assert_eq!((&exif[..4], long(4)), (&b"II*\0"[..], 8));
        let read = |from: usize| -> Vec<(u16, Vec<u8>)> {
            let sizes = [0, 1, 1, 2, 4, 8, 1, 1, 2, 4, 8];
            (0..usize::from(word(from)))
                .map(|entry| {
                    let at = from + 2 + 12 * entry;
                    let size = sizes[usize::from(word(at + 2))] * long(at + 4) as usize;
                    let place = if size > 4 {
                        long(at + 8) as usize
                    } else {
                        at + 8
                    };
                    (word(at), exif[place..place + size].to_vec())
                })
                .collect()
        };
        let outer = read(8);
        let tags: Vec<_> = outer.iter().map(|(tag, _)| *tag).collect();
        assert_eq!(tags, [0x010f, 0x0110, 0x0132, 0x8769]);
        assert_eq!(outer[1].1, b"iPhone 17\0");
        let inner = read(u32::from_le_bytes(outer[3].1[..].try_into().unwrap()) as usize);
        let tags: Vec<_> = inner.iter().map(|(tag, _)| *tag).collect();
        assert_eq!(tags, [0x829a, 0x8827, 0x9000, 0x9003, 0x9204]);
        assert_eq!(inner[0].1, [1, 0, 0, 0, 250, 0, 0, 0]);
        assert_eq!(inner[3].1, b"2026:12:20 12:40:00\0");
        assert_eq!(inner[4].1[..4], (-1i32).to_le_bytes());
    }
}
