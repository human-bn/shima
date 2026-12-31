//! From an area of the screen to a picture in the chat. Nothing of it is saved in a file.

use std::{
    collections::BTreeMap,
    io::Cursor,
    sync::{Arc, Mutex, OnceLock},
};

use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::{Program, chosen, epoch, held, on_main, system};
use crate::{
    apps,
    chats::Chats,
    notes,
    provider::Picture,
    select::{Mode, Pixels},
};

/// The app that may take pictures of the screen.
pub const APP: &str = "juno";
const GOES: &str = "auto-upload";
const STAYS: &str = "keep-mode";

/// A picture that waits in the chat until its question is sent.
pub struct Taken {
    pixels: Pixels,
    file: OnceLock<Arc<Vec<u8>>>,
}

/// The pictures that are in use. Those of saved chats lie on the disk until somebody needs them.
pub struct Pictures {
    all: Mutex<(u64, BTreeMap<u64, Arc<Taken>>)>,
    chats: Arc<Chats>,
}

impl Pictures {
    pub fn new(chats: Arc<Chats>) -> Self {
        Self {
            all: Mutex::default(),
            chats,
        }
    }

    /// The numbers follow the clock, so that a new picture never gets the number of a saved one.
    fn add(&self, pixels: Pixels) -> (u64, Arc<Taken>) {
        let mut all = held(&self.all);
        all.0 = (all.0 + 1).max(epoch() as u64);
        let taken = Arc::new(Taken {
            pixels,
            file: OnceLock::new(),
        });
        let number = all.0;
        all.1.insert(number, taken.clone());
        (number, taken)
    }

    fn find(&self, number: u64) -> Option<Arc<Taken>> {
        if let Some(taken) = held(&self.all).1.get(&number) {
            return Some(taken.clone());
        }
        let file = self.chats.picture(number)?;
        let mut reader = image_webp::WebPDecoder::new(Cursor::new(&file)).ok()?;
        let (width, height) = reader.dimensions();
        let mut bytes = vec![0; reader.output_buffer_size()?];
        reader.read_image(&mut bytes).ok()?;
        if !reader.has_alpha() {
            bytes = bytes
                .as_chunks::<3>()
                .0
                .iter()
                .flat_map(|[red, green, blue]| [*red, *green, *blue, u8::MAX])
                .collect();
        }
        let taken = Arc::new(Taken {
            pixels: Pixels {
                width,
                height,
                bytes,
            },
            file: OnceLock::from(Arc::new(file)),
        });
        held(&self.all).1.insert(number, taken.clone());
        Some(taken)
    }

    pub fn drop_one(&self, number: u64) {
        held(&self.all).1.remove(&number);
    }

    /// The picture as it is sent, written at once if that has not happened yet.
    pub fn written(&self, number: u64) -> Option<Picture> {
        let taken = self.find(number)?;
        taken.write();
        Some(Picture {
            file: taken.file.get()?.clone(),
            width: taken.pixels.width,
            height: taken.pixels.height,
        })
    }

    pub fn keep(&self, numbers: &[u64]) {
        held(&self.all)
            .1
            .retain(|number, _| numbers.contains(number));
    }

    /// The pixels of a picture for the page, in at most this width and height.
    pub fn preview(&self, number: u64, width: u32, height: u32) -> Option<Vec<u8>> {
        let taken = self.find(number)?;
        let own = &taken.pixels;
        let share = (f64::from(width) / f64::from(own.width))
            .min(f64::from(height) / f64::from(own.height))
            .min(1.0);
        let side = |length: u32| ((f64::from(length) * share).round() as u32).max(1);
        let small = own.scaled(side(own.width), side(own.height));
        let sizes = [small.width, small.height].map(u32::to_le_bytes);
        Some([sizes.concat(), small.bytes].concat())
    }

    #[cfg(feature = "test-entrance")]
    pub fn look_at(&self, number: u64) -> Option<(Pixels, usize)> {
        let taken = held(&self.all).1.get(&number)?.clone();
        Some((
            taken.pixels.clone(),
            taken.file.get().map_or(0, |file| file.len()),
        ))
    }
}

impl Taken {
    /// The picture as WebP without any loss. It is made while the user types.
    fn write(&self) {
        self.file.get_or_init(|| {
            let mut file = Vec::new();
            let Pixels {
                width,
                height,
                bytes,
            } = &self.pixels;
            let writer = image_webp::WebPEncoder::new(&mut file);
            let _ = writer.encode(bytes, *width, *height, image_webp::ColorType::Rgba8);
            Arc::new(file)
        });
    }
}

pub fn tell(app: &AppHandle, news: Value) {
    if let Some(juno) = &*held(&app.state::<Program>().juno) {
        let _ = juno.send(news);
    }
}

fn is_on(app: &AppHandle, key: &str, first: bool) -> bool {
    let own = chosen(app).own;
    own.get(APP)
        .and_then(|own| own.get(key))
        .and_then(Value::as_bool)
        .unwrap_or(first)
}

/// Turns a mode on or off. It works only while the program is open and shows the app.
pub fn set_mode(app: &AppHandle, mode: Option<Mode>) {
    let program = app.state::<Program>();
    let here = program.is_open() && *held(&program.view) == APP;
    let mode = mode.filter(|_| here && system::may_record());
    system::set_goes(app, is_on(app, GOES, true));
    system::set_mode(app, mode);
    tell(app, json!({ "mode": mode }));
}

/// The program is closed and rests. The page forgets its chat with all pictures, except while an answer
/// is still running.
pub fn rest(app: &AppHandle) {
    tell(app, json!({ "rest": true }));
}

/// The layer goes with the program, whatever was drawn.
pub fn stop(app: &AppHandle) {
    system::vanish(app, false);
    system::set_mode(app, None);
    tell(app, json!({ "mode": null }));
}

/// The tip that says how a mode is turned on again shows a single time.
fn tip_once(app: &AppHandle) {
    let notes = app.state::<notes::Held>();
    if !notes.now().selected {
        notes.change(|notes| notes.selected = true);
        tell(app, json!({ "again": true }));
    }
}

/// After the settings have changed.
pub fn follow_settings(app: &AppHandle) {
    system::set_goes(app, is_on(app, GOES, true));
}

/// A press on the layer is a click like every other, although the page never sees it.
pub fn pressed(app: &AppHandle) {
    super::pressed_elsewhere(app);
    app.state::<Program>().send(super::Order::Used);
}

pub fn draws(app: &AppHandle, draws: bool) {
    system::vanish(app, draws);
}

pub fn turned_off(app: &AppHandle) {
    draws(app, false);
    set_mode(app, None);
    tip_once(app);
}

/// The area is chosen. The program comes back at once, and the picture follows a moment later.
pub fn chosen_area(app: &AppHandle) {
    draws(app, false);
    if !is_on(app, STAYS, false) {
        set_mode(app, None);
        tip_once(app);
    }
}

/// The picture has arrived. Its title never leaves this computer.
pub fn arrived(
    app: &AppHandle,
    mode: Mode,
    title: Option<String>,
    size: (f64, f64),
    pixels: Pixels,
) {
    if !app.state::<Program>().is_open() {
        return;
    }
    let (number, taken) = app.state::<Pictures>().add(pixels);
    tell(
        app,
        json!({ "taken": {
            "id": number, "mode": mode, "title": title,
            "width": size.0.round(), "height": size.1.round(),
        } }),
    );
    on_main(app, system::take_keyboard);
    std::thread::spawn(move || taken.write());
}

/// There is no picture. Without the permission, the window says so.
pub fn failed(app: &AppHandle, no_permission: bool) {
    let app = app.clone();
    on_main(&app, move |app| {
        set_mode(app, None);
        if no_permission {
            system::forget_permission(app);
        }
        super::tell(app);
    });
}

/// Whether the description of the app allows it at all.
pub fn may(from: &str) -> bool {
    apps::find(from).is_some_and(|app| app.may(apps::Access::Capture))
}
