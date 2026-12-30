//! Metadata removal for JPEG, PNG, WebP and GIF.
//!
//! Every format uses an allowlist: only the blocks needed to draw the image are
//! copied, so unknown metadata is dropped too.

mod error;
mod gif;
mod jpeg;
mod pixels;
mod png;
mod report;
pub mod save;
mod webp;

pub use error::Error;
pub use pixels::Preview;
pub use report::{Detail, Finding, FindingKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Jpeg,
    Png,
    WebP,
    Gif,
}

impl Format {
    /// Looks at the content, never at the file extension.
    pub fn detect(data: &[u8]) -> Option<Self> {
        if data.starts_with(&[0xFF, 0xD8, 0xFF]) {
            Some(Self::Jpeg)
        } else if data.starts_with(png::SIGNATURE) {
            Some(Self::Png)
        } else if data.starts_with(b"RIFF") && data.get(8..12) == Some(b"WEBP") {
            Some(Self::WebP)
        } else if data.starts_with(b"GIF87a") || data.starts_with(b"GIF89a") {
            Some(Self::Gif)
        } else {
            None
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            Self::Jpeg => "jpg",
            Self::Png => "png",
            Self::WebP => "webp",
            Self::Gif => "gif",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Jpeg => "JPEG",
            Self::Png => "PNG",
            Self::WebP => "WebP",
            Self::Gif => "GIF",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Exif,
    Xmp,
    Iptc,
    Icc,
    C2pa,
    Comment,
    Text,
    Modified,
    Thumbnail,
    Trailing,
    Other,
}

/// A piece of the file that is not needed to draw the image.
#[derive(Debug)]
pub(crate) struct Block {
    pub kind: Kind,
    /// Name inside the file: a PNG text key or the type of an unknown block.
    pub name: String,
    pub payload: Vec<u8>,
}

impl Block {
    pub fn new(kind: Kind, payload: &[u8]) -> Self {
        Self::named(kind, "", payload)
    }

    pub fn named(kind: Kind, name: impl Into<String>, payload: &[u8]) -> Self {
        Self {
            kind,
            name: name.into(),
            payload: payload.to_vec(),
        }
    }
}

pub(crate) struct Stripped {
    pub data: Vec<u8>,
    pub removed: Vec<Block>,
    pub animated: bool,
}

pub struct Analysis {
    pub format: Format,
    pub findings: Vec<Finding>,
}

pub struct Cleaned {
    pub format: Format,
    pub data: Vec<u8>,
    pub findings: Vec<Finding>,
    pub notes: Vec<Note>,
}

/// What the user should know about the result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Note {
    /// The EXIF rotation was applied to the pixels.
    Rotated,
    ConvertedToSrgb,
    /// The JPEG had to be compressed again, with this quality.
    Recompressed(u8),
    /// A CMYK or grey profile was removed without converting the colours.
    ProfileDropped,
    /// Rotation or colour profile of an animation, removed without applying it.
    AnimationNotAdjusted,
}

fn detect(data: &[u8]) -> Result<Format, Error> {
    Format::detect(data).ok_or(Error::UnsupportedFormat)
}

fn strip(data: &[u8], format: Format) -> Result<Stripped, Error> {
    match format {
        Format::Jpeg => jpeg::strip(data),
        Format::Png => png::strip(data),
        Format::WebP => webp::strip(data),
        Format::Gif => gif::strip(data),
    }
}

pub fn analyze(data: &[u8]) -> Result<Analysis, Error> {
    let format = detect(data)?;
    let stripped = strip(data, format)?;
    Ok(Analysis {
        format,
        findings: report::findings(&stripped.removed),
    })
}

/// Square preview, turned the way a viewer would show it.
pub fn thumbnail(data: &[u8], side: u32) -> Result<Preview, Error> {
    let stripped = strip(data, detect(data)?)?;
    pixels::thumbnail(data, &stripped, side)
}

pub fn clean(data: &[u8]) -> Result<Cleaned, Error> {
    let format = detect(data)?;
    let first = strip(data, format)?;
    let findings = report::findings(&first.removed);

    // Orientation and colour live in the metadata: move them into the pixels first.
    let baked = pixels::bake(data, format, &first)?;
    let output = match baked.data {
        Some(encoded) => strip(&encoded, format)?.data,
        None => first.data,
    };

    let check = strip(&output, format)?;
    if !check.removed.is_empty() || check.data != output {
        return Err(Error::NotClean);
    }
    pixels::decode(&output)?;

    Ok(Cleaned {
        format,
        data: output,
        findings,
        notes: baked.notes,
    })
}
