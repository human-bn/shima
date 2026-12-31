//! The parts of File Converter that both of its programs share: the main program, which knows the files,
//! and the small one, which reads a single file from a stranger and may reach nothing else.

pub mod containers;
pub mod details;
pub mod kinds;
pub mod message;
#[cfg(feature = "program")]
pub mod pdf;
