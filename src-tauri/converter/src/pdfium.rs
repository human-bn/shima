//! Draws the pages of a PDF with the PDF part of Chrome. It reads the file piece by piece and never as a
//! whole, because a PDF can be larger than the memory.

use std::{
    ffi::{CStr, CString, c_char, c_int, c_ulong, c_ushort, c_void},
    fs::File,
    os::unix::fs::FileExt,
    path::Path,
    ptr,
};

use converter::message::Failed;

type Handle = *mut c_void;

unsafe extern "C" {
    fn dlopen(path: *const c_char, mode: c_int) -> Handle;
    fn dlsym(library: Handle, name: *const c_char) -> *mut c_void;
}

#[repr(C)]
struct Access {
    length: c_ulong,
    read: unsafe extern "C" fn(*mut c_void, c_ulong, *mut u8, c_ulong) -> c_int,
    file: *mut c_void,
}

macro_rules! library {
    ($($name:ident: fn($($kind:ty),*) $(-> $back:ty)?;)*) => {
        #[allow(non_snake_case)]
        struct Library { $($name: unsafe extern "C" fn($($kind),*) $(-> $back)?,)* }

        impl Library {
            fn load(path: &Path) -> Option<Self> {
                let path = CString::new(path.to_str()?).ok()?;
                let library = unsafe { dlopen(path.as_ptr(), 1) };
                if library.is_null() {
                    return None;
                }
                Some(Self { $($name: {
                    let name = concat!(stringify!($name), "\0");
                    let name = CStr::from_bytes_with_nul(name.as_bytes()).ok()?;
                    let found = unsafe { dlsym(library, name.as_ptr()) };
                    if found.is_null() {
                        return None;
                    }
                    unsafe { std::mem::transmute::<*mut c_void, unsafe extern "C" fn($($kind),*) $(-> $back)?>(found) }
                },)* })
            }
        }
    };
}

library! {
    FPDF_InitLibrary: fn();
    FPDF_LoadCustomDocument: fn(*mut Access, *const c_char) -> Handle;
    FPDF_GetLastError: fn() -> c_ulong;
    FPDF_GetPageCount: fn(Handle) -> c_int;
    FPDF_LoadPage: fn(Handle, c_int) -> Handle;
    FPDF_ClosePage: fn(Handle);
    FPDF_GetPageWidthF: fn(Handle) -> f32;
    FPDF_GetPageHeightF: fn(Handle) -> f32;
    FPDFBitmap_CreateEx: fn(c_int, c_int, c_int, *mut c_void, c_int) -> Handle;
    FPDFBitmap_FillRect: fn(Handle, c_int, c_int, c_int, c_int, c_ulong) -> c_int;
    FPDFBitmap_Destroy: fn(Handle);
    FPDF_RenderPageBitmap: fn(Handle, Handle, c_int, c_int, c_int, c_int, c_int, c_int);
    FPDFText_LoadPage: fn(Handle) -> Handle;
    FPDFText_ClosePage: fn(Handle);
    FPDFText_CountChars: fn(Handle) -> c_int;
    FPDFText_GetText: fn(Handle, c_int, c_int, *mut c_ushort) -> c_int;
}

/// Four bytes for each pixel: blue, green, red, and one that nobody uses.
const FORM: c_int = 3;
/// Notes and filled fields are drawn, and the bytes come as red, green, blue.
const WAY: c_int = 0x01 | 0x10;
const POINTS: f32 = 72.0;
/// A page of a plan can be as large as a wall. More pixels than this would fill the memory.
const MOST_PIXELS: f32 = 100e6;

pub struct Document {
    library: Library,
    own: Handle,
    // The library reads from both as long as the document is open.
    _access: Box<Access>,
    _file: Box<File>,
}

unsafe extern "C" fn read(file: *mut c_void, from: c_ulong, to: *mut u8, length: c_ulong) -> c_int {
    let (file, part) = unsafe {
        (
            &*file.cast::<File>(),
            std::slice::from_raw_parts_mut(to, length as usize),
        )
    };
    c_int::from(file.read_exact_at(part, from).is_ok())
}

pub struct Page {
    pub width: u32,
    pub height: u32,
    /// Red, green, blue and one byte that nobody uses, for each pixel.
    pub pixels: Vec<u8>,
}

impl Document {
    pub fn open(library: &Path, file: File, password: &str) -> Result<Self, Failed> {
        let library = Library::load(library).ok_or(Failed::Unsupported)?;
        let length = file.metadata().map_err(|_| Failed::Damaged)?.len();
        let file = Box::new(file);
        let mut access = Box::new(Access {
            length: length as c_ulong,
            read,
            file: ptr::from_ref(&*file).cast_mut().cast(),
        });
        let password = CString::new(password).unwrap_or_default();
        let own = unsafe {
            (library.FPDF_InitLibrary)();
            (library.FPDF_LoadCustomDocument)(&raw mut *access, password.as_ptr())
        };
        if own.is_null() {
            return Err(match unsafe { (library.FPDF_GetLastError)() } {
                4 => Failed::Password,
                5 => Failed::Unsupported,
                _ => Failed::Damaged,
            });
        }
        Ok(Self {
            library,
            own,
            _access: access,
            _file: file,
        })
    }

    pub fn count(&self) -> u32 {
        unsafe { (self.library.FPDF_GetPageCount)(self.own) }.max(0) as u32
    }

    fn with_page<T>(
        &self,
        number: u32,
        work: impl FnOnce(Handle) -> Option<T>,
    ) -> Result<T, Failed> {
        let page = unsafe { (self.library.FPDF_LoadPage)(self.own, number as c_int) };
        if page.is_null() {
            return Err(Failed::Damaged);
        }
        let result = work(page);
        unsafe { (self.library.FPDF_ClosePage)(page) };
        result.ok_or(Failed::Damaged)
    }

    pub fn draw(&self, number: u32, dots: f32) -> Result<Page, Failed> {
        self.with_page(number, |page| {
            let size = unsafe {
                (
                    (self.library.FPDF_GetPageWidthF)(page),
                    (self.library.FPDF_GetPageHeightF)(page),
                )
            };
            let scale = dots / POINTS;
            let all = size.0 * size.1 * scale * scale;
            let scale = scale * (MOST_PIXELS / all.max(1.0)).sqrt().min(1.0);
            let side = |length: f32| (length * scale).round().clamp(1.0, 60_000.0) as u32;
            let (width, height) = (side(size.0), side(size.1));
            let mut pixels = vec![0u8; width as usize * height as usize * 4];
            let (wide, high) = (width as c_int, height as c_int);
            unsafe {
                let to = pixels.as_mut_ptr().cast();
                let bitmap = (self.library.FPDFBitmap_CreateEx)(wide, high, FORM, to, wide * 4);
                if bitmap.is_null() {
                    return None;
                }
                (self.library.FPDFBitmap_FillRect)(bitmap, 0, 0, wide, high, 0xffff_ffff);
                (self.library.FPDF_RenderPageBitmap)(bitmap, page, 0, 0, wide, high, 0, WAY);
                (self.library.FPDFBitmap_Destroy)(bitmap);
            }
            Some(Page {
                width,
                height,
                pixels,
            })
        })
    }

    pub fn text(&self, number: u32) -> Result<String, Failed> {
        self.with_page(number, |page| unsafe {
            let text = (self.library.FPDFText_LoadPage)(page);
            if text.is_null() {
                return None;
            }
            let count = (self.library.FPDFText_CountChars)(text).max(0);
            // The library writes one more sign for the end.
            let mut signs = vec![0u16; count as usize + 1];
            let read = (self.library.FPDFText_GetText)(text, 0, count, signs.as_mut_ptr());
            (self.library.FPDFText_ClosePage)(text);
            signs.truncate((read.max(1) - 1) as usize);
            Some(String::from_utf16_lossy(&signs))
        })
    }
}
