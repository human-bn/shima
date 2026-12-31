//! Sound, videos and moving pictures. FFmpeg converts them, and this part knows what it has to be told.

use converter::kinds::Kind;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Is {
    Video,
    Sound,
    Words,
    /// The cover of a song, which looks like a video of one picture.
    Cover,
    /// Data of a camera, such as the places where it was.
    Other,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stream {
    pub number: usize,
    pub is: Is,
    pub codec: String,
    pub language: Option<String>,
    /// How each sample or pixel is stored, such as “s16” or “yuv420p10le”.
    pub form: String,
    /// How many samples of the sound there are in a second.
    pub rate: u32,
    /// How many pixels of a video are shown in a second.
    pub pixels: f64,
}

/// What FFmpeg tells about a file before it does anything.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Facts {
    pub seconds: Option<f64>,
    /// How many bits of the whole file belong to one second.
    pub bits: Option<f64>,
    pub streams: Vec<Stream>,
    pub tags: Vec<(String, String)>,
}

/// The only tags that a result keeps. All others can name a person or a place.
const KEPT: [&str; 6] = ["title", "artist", "album", "track", "disc", "language"];
/// Films keep only when they were made.
const MADE: &str = "creation_time";

fn seconds(time: &str) -> Option<f64> {
    let mut all = time.split(':');
    let mut next = || all.next()?.parse::<f64>().ok();
    let (hours, minutes, seconds) = (next()?, next()?, next()?);
    Some(hours * 3600.0 + minutes * 60.0 + seconds)
}

fn stream(line: &str) -> Option<Stream> {
    let rest = line.strip_prefix("Stream #0:")?;
    let digits = rest.find(|one: char| !one.is_ascii_digit())?;
    let number = rest[..digits].parse().ok()?;
    let (head, facts) = rest.split_once(": ")?;
    let language = head
        .rsplit_once('(')
        .map(|(_, own)| own.trim_end_matches(')').to_owned());
    let (is, facts) = facts.split_once(": ")?;
    let rate = facts
        .split(", ")
        .find_map(|part| part.strip_suffix(" Hz")?.parse().ok());
    let size = facts.split(", ").find_map(|part| {
        let (width, height) = part.split(' ').next()?.split_once('x')?;
        Some(width.parse::<f64>().ok()? * height.parse::<f64>().ok()?)
    });
    let pace = facts
        .split(", ")
        .find_map(|part| part.strip_suffix(" fps")?.parse::<f64>().ok());
    let mut parts = facts.split(", ");
    let codec = parts.next()?.split(' ').next()?.to_owned();
    let is = match is {
        "Video" if facts.contains("(attached pic)") => Is::Cover,
        "Video" => Is::Video,
        "Audio" => Is::Sound,
        "Subtitle" => Is::Words,
        _ => Is::Other,
    };
    let form = parts
        .nth(if is == Is::Sound { 2 } else { 0 })
        .unwrap_or_default();
    let form = form.split(['(', ' ']).next().unwrap_or_default().to_owned();
    Some(Stream {
        number,
        is,
        codec,
        language: language.filter(|own| own != "und" && own.len() == 3),
        form,
        rate: rate.unwrap_or(0),
        pixels: size.unwrap_or(0.0) * pace.unwrap_or(30.0),
    })
}

impl Facts {
    pub fn read(told: &str) -> Self {
        let mut facts = Self::default();
        for line in told.lines() {
            let own = line.trim_start();
            if let Some(rest) = own.strip_prefix("Duration: ") {
                facts.seconds = rest.split(',').next().and_then(seconds);
                facts.bits = rest
                    .split_once("bitrate: ")
                    .and_then(|(_, rate)| rate.strip_suffix(" kb/s")?.parse::<f64>().ok())
                    .map(|rate| rate * 1000.0);
            } else if let Some(stream) = stream(own) {
                facts.streams.push(stream);
            } else if facts.streams.is_empty()
                && let Some((name, value)) = own.split_once(": ")
            {
                let name = name.trim_end().to_lowercase();
                if (KEPT.contains(&&*name) || name == MADE) && !value.is_empty() {
                    facts.tags.push((name, value.into()));
                }
            }
        }
        facts
    }

    fn first(&self, is: Is) -> Option<&Stream> {
        self.streams.iter().find(|stream| stream.is == is)
    }
}

/// So many bits of a second are enough for everybody.
const SOUND: &str = "160k";

/// So many bits for each pixel look good at every size and pace.
const DENSE: f64 = 0.15;
/// Fewer bits than this do not even suit the smallest picture.
const FEWEST: f64 = 300_000.0;

/// The bits of a second for a video that is made anew. Twice the bits of the source cannot show more than the source.
fn bits(video: &Stream, facts: &Facts) -> f64 {
    let most = facts.bits.map_or(f64::INFINITY, |bits| 2.0 * bits);
    (video.pixels * DENSE).min(most).max(FEWEST)
}

struct Order(Vec<String>);

impl Order {
    fn say(&mut self, words: &[&str]) {
        self.0.extend(words.iter().map(|word| (*word).to_owned()));
    }

    fn take(&mut self, stream: &Stream) {
        self.say(&["-map", &format!("0:{}", stream.number)]);
    }

    fn sound(&mut self, codec: &str, sound: Option<&Stream>) {
        self.say(&["-c:a", codec]);
        // The fifth quality of Vorbis means the same number of bits, and it also fits slow recordings.
        // The second quality of MP3 changes with the content and needs about 192 kbit/s.
        self.say(match codec {
            "libvorbis" => &["-q:a", "5"],
            "libmp3lame" => &["-q:a", "2"],
            _ => &["-b:a", SOUND],
        });
        if sound.is_some_and(|sound| sound.rate > 48_000) {
            self.say(&["-ar", "48000"]);
        }
    }

    /// Copies the pictures and takes out the notes beside them (tools/notes.c).
    fn copy_video(&mut self) {
        self.say(&["-c:v", "copy", "-bsf:v", CLEAN]);
    }

    fn copy_sound(&mut self) {
        self.say(&["-c:a", "copy", "-bsf:a", CLEAN]);
    }

    /// The colors and the size that every player can show.
    fn h264(&mut self, filter: &str, bits: Option<f64>) {
        let end = "scale=trunc(iw/2)*2:trunc(ih/2)*2,format=yuv420p";
        let all = if filter.is_empty() {
            end.into()
        } else {
            format!("{filter},{end}")
        };
        self.say(&["-vf", &all, "-c:v", "h264_videotoolbox", "-allow_sw", "1"]);
        match bits {
            Some(bits) => self.say(&["-b:v", &format!("{bits:.0}")]),
            None => self.say(&["-q:v", "65"]),
        }
        self.say(&["-profile:v", "high", "-tag:v", "avc1"]);
    }

    fn vp9(&mut self) {
        self.say(&[
            "-pix_fmt",
            "yuv420p",
            "-c:v",
            "libvpx-vp9",
            "-deadline",
            "realtime",
            "-cpu-used",
            "6",
            "-row-mt",
            "1",
            "-b:v",
            "0",
            "-crf",
            "32",
        ]);
    }
}

/// A whole number of bits for a result without any loss.
fn plain_sound(form: &str) -> &'static str {
    match form {
        "s32" | "s32p" | "s24" => "pcm_s24le",
        // A song that was pressed has no more than this.
        _ => "pcm_s16le",
    }
}

/// The filter of ours that takes out notes.
pub const CLEAN: &str = "notes";

/// These hold no notes, or the filter knows where. The pictures of all others are made anew.
const KNOWN: &[&str] = &[
    "h264",
    "hevc",
    "av1",
    "vp8",
    "vp9",
    "mpeg1video",
    "mpeg2video",
    "mpeg4",
    "png",
    "theora",
    "prores",
    "dnxhd",
    "ffv1",
    "huffyuv",
    "rawvideo",
    "qtrle",
    "cinepak",
    "h263",
    "flv1",
    "msmpeg4v1",
    "msmpeg4v2",
    "msmpeg4v3",
    "wmv1",
    "wmv2",
];

/// How a file is converted if the first way did not work.
#[derive(Clone, Copy)]
pub struct Way {
    /// Apple's encoder knows a constant quality only on the video chip of a Mac without a processor of Intel.
    /// Everywhere else, and for videos that are too large for the chip, it wants a number of bits.
    pub by_bits: bool,
    /// The pictures cannot be copied without their notes and are made anew.
    pub fresh: bool,
}

impl Way {
    pub const FIRST: Self = Self {
        by_bits: cfg!(target_arch = "x86_64"),
        fresh: false,
    };
}

/// The words after the input. Nothing means that this file cannot become this kind.
pub fn order(from: Kind, to: Kind, facts: &Facts, threads: usize, way: Way) -> Option<Vec<String>> {
    use Kind::*;
    let (video, sound) = (facts.first(Is::Video), facts.first(Is::Sound));
    let mut order = Order(Vec::new());
    // Nothing is copied by itself: no names, no places, no numbers of a device.
    order.say(&[
        "-map_metadata",
        "-1",
        "-dn",
        "-fflags",
        "+bitexact",
        "-flags",
        "+bitexact",
    ]);
    order.say(&["-threads", &threads.to_string()]);
    let is_copied = |own: Option<&Stream>, codecs: &[&str]| {
        own.is_some_and(|own| codecs.contains(&&*own.codec))
    };
    let is_kept = |own: &Stream, codecs: &[&str]| !way.fresh && codecs.contains(&&*own.codec);
    let form = match to {
        Wav | Flac | M4a | Ogg | Aac | Mp3 => {
            let sound = sound?;
            order.take(sound);
            match to {
                Wav => order.say(&["-c:a", plain_sound(&sound.form)]),
                Flac => order.say(&["-c:a", "flac"]),
                Ogg if sound.codec == "vorbis" => order.copy_sound(),
                Mp3 if sound.codec == "mp3" => order.copy_sound(),
                Mp3 => order.sound("libmp3lame", Some(sound)),
                Ogg => order.sound("libvorbis", Some(sound)),
                _ if sound.codec == "aac" => order.say(&["-c:a", "copy"]),
                _ => order.sound("aac_at", Some(sound)),
            }
            if let (M4a | Flac | Mp3, Some(cover)) = (to, facts.first(Is::Cover))
                && ["mjpeg", "png"].contains(&&*cover.codec)
            {
                order.take(cover);
                // The cover is drawn anew, because a copy would keep what hides in it.
                order.say(&["-c:v", "mjpeg", "-q:v", "2", "-pix_fmt", "yuvj444p"]);
                order.say(&["-disposition:v:0", "attached_pic"]);
            }
            match to {
                Wav => "wav",
                Flac => "flac",
                M4a => "ipod",
                Ogg => "ogg",
                Mp3 => "mp3",
                _ => "adts",
            }
        }
        Mp4 if from.is_sound() => {
            let sound = sound?;
            order.say(&[
                "-filter_complex",
                "color=c=black:s=1280x720:r=5,format=yuv420p[black]",
                "-map",
                "[black]",
            ]);
            order.take(sound);
            order.say(&[
                "-c:v",
                "h264_videotoolbox",
                "-allow_sw",
                "1",
                "-b:v",
                "50k",
                "-tag:v",
                "avc1",
                "-shortest",
            ]);
            if sound.codec == "aac" {
                order.say(&["-c:a", "copy"])
            } else {
                order.sound("aac_at", Some(sound))
            }
            "mp4"
        }
        Mp4 | Webm | Mkv => {
            let video = video?;
            let bits = way.by_bits.then(|| bits(video, facts));
            order.take(video);
            for stream in facts.streams.iter().filter(|stream| stream.is == Is::Sound) {
                order.take(stream);
            }
            match to {
                Mkv => {
                    order.copy_sound();
                    if is_kept(video, KNOWN) {
                        order.copy_video();
                    } else {
                        order.h264("", bits);
                        order.say(&["-tag:v", "0"]);
                    }
                }
                Webm => {
                    if is_kept(video, &["vp8", "vp9", "av1"]) {
                        order.copy_video()
                    } else {
                        order.vp9()
                    }
                    if is_copied(sound, &["vorbis", "opus"]) {
                        order.copy_sound()
                    } else {
                        order.sound("libvorbis", sound)
                    }
                }
                _ => {
                    match &*video.codec {
                        "h264"
                            if !way.fresh
                                && video.form.starts_with("yuv")
                                && !video.form.contains("10") =>
                        {
                            order.copy_video()
                        }
                        "hevc" if !way.fresh => {
                            order.copy_video();
                            order.say(&["-tag:v", "hvc1"]);
                        }
                        // The transparent parts of a GIF would become black.
                        _ => order.h264("", bits),
                    }
                    if is_copied(sound, &["aac", "mp3", "alac"]) {
                        order.copy_sound()
                    } else {
                        order.sound("aac_at", sound)
                    }
                    order.say(&["-movflags", "+faststart"]);
                }
            }
            match to {
                Mkv => "matroska",
                Webm => "webm",
                _ => "mp4",
            }
        }
        Webp if from == Gif => {
            order.take(video?);
            order.say(&[
                "-c:v",
                "libwebp_anim",
                "-lossless",
                "1",
                "-loop",
                "0",
                "-fps_mode",
                "passthrough",
            ]);
            "webp"
        }
        Gif => {
            let number = video?.number;
            let filter = format!(
                "[0:{number}]fps=12,scale='min(480,iw)':-2:flags=lanczos,split[one][two];[one]palettegen=stats_mode=diff[colors];[two][colors]paletteuse=dither=bayer:bayer_scale=4:diff_mode=rectangle[all]"
            );
            order.say(&["-filter_complex", &filter, "-map", "[all]", "-loop", "0"]);
            "gif"
        }
        _ => return None,
    };
    let is_film = matches!(to, Mp4 | Webm | Mkv);
    for (name, value) in &facts.tags {
        if (name == MADE) == is_film || from.is_sound() && name != MADE {
            order.say(&["-metadata", &format!("{name}={value}")]);
        }
    }
    let sounds = facts.streams.iter().filter(|stream| stream.is == Is::Sound);
    for (place, stream) in sounds.enumerate() {
        if let (true, Some(language)) = (is_film || place == 0, &stream.language) {
            order.say(&[
                &format!("-metadata:s:a:{place}"),
                &format!("language={language}"),
            ]);
        }
    }
    order.say(&["-f", form]);
    Some(order.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHIP: Way = Way {
        by_bits: false,
        fresh: false,
    };
    const FILM: &str = "Input #0, mov,mp4,m4a,3gp,3g2,mj2, from 'fd:':
  Metadata:
    major_brand     : qt
    creation_time   : 2026-12-20T12:40:00.000000Z
    com.apple.quicktime.location.ISO6709: +43.4643-080.5204+331.000/
    com.apple.quicktime.make: Apple
    author          : Somebody
    title           : A titration
  Duration: 00:01:03.50, start: 0.000000, bitrate: 8213 kb/s
  Stream #0:0[0x1](und): Video: hevc (Main) (hvc1 / 0x31637668), yuv420p(tv, bt709), 1920x1080, 8000 kb/s, 30 fps, 30 tbr, 600 tbn (default)
    Metadata:
      handler_name    : Core Media Video
      title           : not this one
  Stream #0:1[0x2](eng): Audio: aac (LC) (mp4a / 0x6134706D), 44100 Hz, stereo, fltp, 192 kb/s (default)
  Stream #0:2[0x3](und): Data: none (mebx / 0x7862656D), 0 kb/s (default)
At least one output file must be specified";
    const SONG: &str = "Input #0, flac, from 'fd:':
  Metadata:
    ARTIST          : A band
    comment         : bought by somebody@example.org
    track           : 3/12
  Duration: 00:03:00.00, start: 0.000000, bitrate: 900 kb/s
  Stream #0:0: Audio: flac, 96000 Hz, stereo, s32 (24 bit)
  Stream #0:1: Video: mjpeg (Baseline), yuvj420p(pc, bt470bg/unknown/unknown), 500x500, 90k tbr, 90k tbn (attached pic)";

    #[test]
    fn without_the_video_chip_the_bits_fit_the_size_and_the_source() {
        let bits = |told: &str| {
            let way = Way {
                by_bits: true,
                fresh: false,
            };
            let words = order(Kind::Webm, Kind::Mp4, &Facts::read(told), 7, way).unwrap();
            assert!(!words.contains(&"-q:v".to_owned()));
            let at = words.iter().position(|word| word == "-b:v").unwrap();
            words[at + 1].parse::<u32>().unwrap()
        };
        let film = FILM.replace("hevc (Main)", "vp9 (Main)");
        assert_eq!(bits(&film), 9_331_200);
        assert_eq!(bits(&film.replace("8213 kb/s", "1500 kb/s")), 3_000_000);
        assert_eq!(bits(&film.replace("8213 kb/s", "N/A")), 9_331_200);
        assert_eq!(bits(&film.replace("1920x1080", "64x48")), 300_000);
    }

    #[test]
    fn what_ffmpeg_tells_is_read() {
        let film = Facts::read(FILM);
        assert_eq!(film.seconds, Some(63.5));
        let kinds: Vec<_> = film
            .streams
            .iter()
            .map(|one| (one.is, &*one.codec, &*one.form))
            .collect();
        assert_eq!(
            kinds,
            [
                (Is::Video, "hevc", "yuv420p"),
                (Is::Sound, "aac", "fltp"),
                (Is::Other, "none", "0")
            ]
        );
        assert_eq!(film.streams[1].language.as_deref(), Some("eng"));
        assert_eq!(film.streams[0].language, None);
        assert_eq!(
            film.tags,
            [
                ("creation_time".into(), "2026-12-20T12:40:00.000000Z".into()),
                ("title".into(), "A titration".into())
            ]
        );
        let song = Facts::read(SONG);
        let kinds: Vec<_> = song
            .streams
            .iter()
            .map(|one| (one.is, &*one.form))
            .collect();
        assert_eq!(kinds, [(Is::Sound, "s32"), (Is::Cover, "yuvj420p")]);
        assert_eq!(
            song.tags,
            [
                ("artist".into(), "A band".into()),
                ("track".into(), "3/12".into())
            ]
        );
        assert_eq!(
            Facts::read("nonsense\nDuration: N/A, start"),
            Facts::default()
        );
    }

    #[test]
    fn a_video_whose_content_fits_is_only_copied_t16() {
        let film = Facts::read(FILM);
        let words = |from, to, facts: &Facts| order(from, to, facts, 7, CHIP).unwrap().join(" ");
        let mp4 = words(Kind::Mov, Kind::Mp4, &film);
        assert!(
            mp4.contains(
                "-map 0:0 -map 0:1 -c:v copy -bsf:v notes -tag:v hvc1 -c:a copy -bsf:a notes"
            ) && mp4.ends_with("-metadata:s:a:0 language=eng -f mp4")
        );
        // Neither the place, the maker, the author nor the track of the camera comes along.
        assert!(
            mp4.contains("-map_metadata -1 -dn") && !mp4.contains("0:2") && !mp4.contains("title=")
        );
        assert!(mp4.contains("creation_time=2026-12-20"));
        assert!(words(Kind::Mov, Kind::Webm, &film).contains("libvpx-vp9"));
        assert!(
            words(Kind::Mov, Kind::Mkv, &film)
                .contains("-c:a copy -bsf:a notes -c:v copy -bsf:v notes")
        );
        assert!(words(Kind::Mov, Kind::M4a, &film).contains("-map 0:1 -c:a copy"));
        // Each picture of an old camera is a photo with hidden details of its own.
        let old = Facts::read(&FILM.replace("hevc", "mjpeg"));
        assert!(words(Kind::Avi, Kind::Mkv, &old).contains("-bsf:a notes -vf"));
        // Where the notes cannot be taken out, the pictures are made anew.
        for to in [Kind::Mp4, Kind::Mkv] {
            let fresh = order(
                Kind::Mov,
                to,
                &film,
                7,
                Way {
                    fresh: true,
                    ..CHIP
                },
            )
            .unwrap()
            .join(" ");
            assert!(fresh.contains("h264_videotoolbox") && !fresh.contains("-c:v copy"));
        }
        assert!(words(Kind::Mov, Kind::Gif, &film).contains("[0:0]fps=12"));
        assert!(words(Kind::Mov, Kind::Mp3, &film).contains("-c:a libmp3lame -q:a 2"));
        assert_eq!(order(Kind::Mov, Kind::Pdf, &film, 7, CHIP), None);
    }

    #[test]
    fn a_song_keeps_its_name_and_its_cover_and_not_its_buyer_cr38() {
        let song = Facts::read(SONG);
        let words = |to| order(Kind::Flac, to, &song, 7, CHIP).unwrap().join(" ");
        assert!(words(Kind::Wav).contains("-c:a pcm_s24le"));
        let m4a = words(Kind::M4a);
        assert!(m4a.contains(
            "aac_at -b:a 160k -ar 48000 -map 0:1 -c:v mjpeg -q:v 2 -pix_fmt yuvj444p -disposition:v:0 attached_pic"
        ));
        assert!(
            m4a.contains("-metadata artist=A band -metadata track=3/12")
                && !m4a.contains("somebody")
        );
        assert!(words(Kind::Mp4).contains("color=c=black"));
        assert_eq!(order(Kind::Flac, Kind::Webm, &song, 7, CHIP), None);
    }
}
