use std::fmt;
use std::io;

/// Why an image could not be read, cleaned or saved. The app translates these.
#[derive(Debug)]
pub enum Error {
    UnsupportedFormat,
    /// The file is cut short or does not follow its format.
    Damaged,
    /// The structure is fine but the pixels cannot be decoded.
    Decode(String),
    Encode(String),
    /// The final check still found metadata, so nothing was saved.
    NotClean,
    Read(io::Error),
    Save(io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedFormat => write!(f, "unsupported format"),
            Self::Damaged => write!(f, "the file is damaged or incomplete"),
            Self::Decode(e) => write!(f, "the image cannot be decoded: {e}"),
            Self::Encode(e) => write!(f, "the image cannot be encoded: {e}"),
            Self::NotClean => write!(f, "the result still contains metadata"),
            Self::Read(e) => write!(f, "the file cannot be read: {e}"),
            Self::Save(e) => write!(f, "the copy cannot be saved: {e}"),
        }
    }
}

impl std::error::Error for Error {}
