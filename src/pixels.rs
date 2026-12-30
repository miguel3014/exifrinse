use std::fmt::Display;
use std::io::Cursor;

use image::codecs::{jpeg::JpegEncoder, webp::WebPEncoder};
use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader};
use moxcms::{ColorProfile, DataColorSpace, Layout, TransformOptions};

use crate::{Block, Error, Format, Kind, Note, Stripped};

const JPEG_QUALITY: u8 = 95;
/// Memory for one decoded picture, about 350 megapixels. A file of a few bytes can
/// claim to be much larger and exhaust the computer.
const MAX_DECODED: u64 = 1 << 30;
/// Largest per-channel difference that nobody can see.
const SAME_COLOR: u8 = 2;

#[derive(Default)]
pub(crate) struct Baked {
    /// `None` when the original pixels can be kept untouched.
    pub data: Option<Vec<u8>>,
    pub notes: Vec<Note>,
}

pub struct Preview {
    pub image: image::RgbaImage,
    /// Size of the full picture.
    pub width: u32,
    pub height: u32,
}

pub(crate) fn thumbnail(data: &[u8], stripped: &Stripped, side: u32) -> Result<Preview, Error> {
    let image = decode(data)?;
    let (width, height) = (image.width(), image.height());
    let crop = width.min(height);
    let mut small = image
        .crop_imm((width - crop) / 2, (height - crop) / 2, crop, crop)
        .thumbnail_exact(side, side);

    let orientation = orientation(&stripped.removed);
    small.apply_orientation(orientation);
    // Values from 5 to 8 lay the picture on its side.
    let (width, height) = match orientation.to_exif() {
        5..=8 => (height, width),
        _ => (width, height),
    };
    Ok(Preview {
        image: small.to_rgba8(),
        width,
        height,
    })
}

pub(crate) fn decode(data: &[u8]) -> Result<DynamicImage, Error> {
    load(reader(data)?.into_decoder().map_err(decoding)?)
}

fn load(decoder: impl ImageDecoder) -> Result<DynamicImage, Error> {
    if decoder.total_bytes() > MAX_DECODED {
        return Err(Error::Decode("the picture is too large".into()));
    }
    DynamicImage::from_decoder(decoder).map_err(decoding)
}

/// Applies the EXIF rotation and the ICC profile to the pixels, so that the image
/// looks the same once both are gone.
pub(crate) fn bake(data: &[u8], format: Format, stripped: &Stripped) -> Result<Baked, Error> {
    let mut baked = Baked::default();
    if format == Format::Gif {
        return Ok(baked);
    }
    let mut decoder = reader(data)?.into_decoder().map_err(decoding)?;
    let orientation = orientation(&stripped.removed);
    let profile = decoder
        .icc_profile()
        .ok()
        .flatten()
        .and_then(|icc| ColorProfile::new_from_slice(&icc).ok());

    let rotate = orientation != Orientation::NoTransforms;
    let is_rgb = |p: &ColorProfile| p.color_space == DataColorSpace::Rgb;
    let convert = profile.as_ref().is_some_and(|p| is_rgb(p) && !is_srgb(p));

    if profile.as_ref().is_some_and(|p| !is_rgb(p)) {
        baked.notes.push(Note::ProfileDropped);
    }
    if !rotate && !convert {
        return Ok(baked);
    }
    if stripped.animated {
        baked.notes.push(Note::AnimationNotAdjusted);
        return Ok(baked);
    }

    let mut image = load(decoder)?;
    if rotate {
        image.apply_orientation(orientation);
        baked.notes.push(Note::Rotated);
    }
    if let Some(profile) = profile.filter(|_| convert) {
        image = to_srgb(&image, &profile)?;
        baked.notes.push(Note::ConvertedToSrgb);
    }
    if format == Format::Jpeg {
        baked.notes.push(Note::Recompressed(JPEG_QUALITY));
    }
    baked.data = Some(encode(&image, format)?);
    Ok(baked)
}

/// Read here because the decoders miss it in some WebP files.
fn orientation(blocks: &[Block]) -> Orientation {
    blocks
        .iter()
        .filter(|block| block.kind == Kind::Exif)
        .filter_map(|block| exif::Reader::new().read_raw(block.payload.clone()).ok())
        .find_map(|data| {
            let field = data.get_field(exif::Tag::Orientation, exif::In::PRIMARY)?;
            Orientation::from_exif(u8::try_from(field.value.get_uint(0)?).ok()?)
        })
        .unwrap_or(Orientation::NoTransforms)
}

fn decoding(error: impl Display) -> Error {
    Error::Decode(error.to_string())
}

fn encoding(error: impl Display) -> Error {
    Error::Encode(error.to_string())
}

fn reader(data: &[u8]) -> Result<ImageReader<Cursor<&[u8]>>, Error> {
    ImageReader::new(Cursor::new(data))
        .with_guessed_format()
        .map_err(decoding)
}

/// Compares real results instead of trusting the profile name.
fn is_srgb(profile: &ColorProfile) -> bool {
    let levels = [0u8, 32, 64, 96, 128, 160, 192, 224, 255];
    let mut samples = Vec::with_capacity(levels.len().pow(3) * 3);
    for r in levels {
        for g in levels {
            for b in levels {
                samples.extend_from_slice(&[r, g, b]);
            }
        }
    }
    transform(&samples, Layout::Rgb, profile).is_ok_and(|out| {
        samples
            .iter()
            .zip(&out)
            .all(|(a, b)| a.abs_diff(*b) <= SAME_COLOR)
    })
}

fn to_srgb(image: &DynamicImage, profile: &ColorProfile) -> Result<DynamicImage, Error> {
    let (width, height) = (image.width(), image.height());
    let converted = if image.color().has_alpha() {
        let pixels = transform(image.to_rgba8().as_raw(), Layout::Rgba, profile)?;
        image::RgbaImage::from_raw(width, height, pixels).map(DynamicImage::from)
    } else {
        let pixels = transform(image.to_rgb8().as_raw(), Layout::Rgb, profile)?;
        image::RgbImage::from_raw(width, height, pixels).map(DynamicImage::from)
    };
    converted.ok_or(Error::Damaged)
}

fn transform(pixels: &[u8], layout: Layout, profile: &ColorProfile) -> Result<Vec<u8>, Error> {
    let mut out = vec![0; pixels.len()];
    profile
        .create_transform_8bit(
            layout,
            &ColorProfile::new_srgb(),
            layout,
            TransformOptions::default(),
        )
        .and_then(|t| t.transform(pixels, &mut out))
        .map_err(encoding)?;
    Ok(out)
}

fn encode(image: &DynamicImage, format: Format) -> Result<Vec<u8>, Error> {
    let mut out = Vec::new();
    match format {
        Format::Jpeg => DynamicImage::from(image.to_rgb8())
            .write_with_encoder(JpegEncoder::new_with_quality(&mut out, JPEG_QUALITY)),
        Format::WebP => DynamicImage::from(image.to_rgba8())
            .write_with_encoder(WebPEncoder::new_lossless(&mut out)),
        Format::Png | Format::Gif => image.write_to(&mut Cursor::new(&mut out), ImageFormat::Png),
    }
    .map_err(encoding)?;
    Ok(out)
}
