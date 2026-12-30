use std::io::Cursor;

use exifrinse::{analyze, clean, save, thumbnail, Detail, Error, FindingKind, Format, Note};
use image::{DynamicImage, ImageFormat, Rgb, RgbImage};

const SECRETS: [&str; 6] = [
    "trainedAlgorithmicMedia",
    "FBMD01",
    "jumbf",
    "Negative prompt",
    "CamMaker",
    "hidden-tail",
];

fn picture() -> DynamicImage {
    RgbImage::from_fn(24, 16, |x, y| Rgb([x as u8 * 10, y as u8 * 15, 90])).into()
}

fn encoded(format: ImageFormat) -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    picture().write_to(&mut out, format).unwrap();
    out.into_inner()
}

/// TIFF block with Make, Orientation and a GPS position.
fn exif(orientation: u16) -> Vec<u8> {
    let mut t = b"II*\0\x08\0\0\0".to_vec();
    let entry = |t: &mut Vec<u8>, tag: u16, kind: u16, count: u32, value: u32| {
        t.extend(tag.to_le_bytes());
        t.extend(kind.to_le_bytes());
        t.extend(count.to_le_bytes());
        t.extend(value.to_le_bytes());
    };
    t.extend(3u16.to_le_bytes());
    entry(&mut t, 0x010F, 2, 9, 50);
    entry(&mut t, 0x0112, 3, 1, orientation as u32);
    entry(&mut t, 0x8825, 4, 1, 60);
    t.extend(0u32.to_le_bytes());
    assert_eq!(t.len(), 50);
    t.extend(b"CamMaker\0\0");
    t.extend(1u16.to_le_bytes());
    entry(&mut t, 2, 5, 3, 78);
    t.extend(0u32.to_le_bytes());
    for n in [19u32, 1, 26, 1, 0, 1] {
        t.extend(n.to_le_bytes());
    }
    t
}

fn segment(marker: u8, payload: &[u8]) -> Vec<u8> {
    let mut s = vec![0xFF, marker];
    s.extend((payload.len() as u16 + 2).to_be_bytes());
    s.extend(payload);
    s
}

fn dirty_jpeg(orientation: u16) -> Vec<u8> {
    let clean = encoded(ImageFormat::Jpeg);
    let mut out = clean[..2].to_vec();
    out.extend(segment(
        0xE1,
        &[b"Exif\0\0".as_slice(), &exif(orientation)].concat(),
    ));
    out.extend(segment(
        0xE1,
        b"http://ns.adobe.com/xap/1.0/\0<x>trainedAlgorithmicMedia</x>",
    ));
    out.extend(segment(0xED, b"Photoshop 3.0\x008BIM FBMD01000abc"));
    out.extend(segment(0xEB, b"JP\0\x01 jumbf c2pa"));
    out.extend(segment(0xFE, b"Negative prompt: blurry"));
    out.extend(&clean[2..]);
    out.extend(b"hidden-tail");
    out
}

fn png_chunk(name: &[u8; 4], payload: &[u8]) -> Vec<u8> {
    let mut crc = u32::MAX;
    for byte in name.iter().chain(payload) {
        crc ^= *byte as u32;
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xEDB8_8320 & (crc & 1).wrapping_neg());
        }
    }
    let mut c = (payload.len() as u32).to_be_bytes().to_vec();
    c.extend(name);
    c.extend(payload);
    c.extend((!crc).to_be_bytes());
    c
}

fn dirty_png(exif: &[u8]) -> Vec<u8> {
    let clean = encoded(ImageFormat::Png);
    let after_header = 8 + 25;
    let mut out = clean[..after_header].to_vec();
    out.extend(png_chunk(b"tEXt", b"parameters\0Negative prompt: blurry"));
    out.extend(png_chunk(b"eXIf", exif));
    out.extend(png_chunk(b"caBX", b"jumbf c2pa"));
    out.extend(png_chunk(
        b"iTXt",
        b"XML:com.adobe.xmp\0\0\0\0\0trainedAlgorithmicMedia",
    ));
    out.extend(png_chunk(b"zzZz", b"FBMD01"));
    out.extend(&clean[after_header..]);
    out.extend(b"hidden-tail");
    out
}

fn riff(name: &[u8; 4], payload: &[u8]) -> Vec<u8> {
    let mut c = name.to_vec();
    c.extend((payload.len() as u32).to_le_bytes());
    c.extend(payload);
    if payload.len() % 2 == 1 {
        c.push(0);
    }
    c
}

fn dirty_webp(exif: &[u8]) -> Vec<u8> {
    let clean = encoded(ImageFormat::WebP);
    let mut body = b"WEBP".to_vec();
    body.extend(riff(b"VP8X", &[0x0C, 0, 0, 0, 23, 0, 0, 15, 0, 0]));
    body.extend(&clean[12..]);
    body.extend(riff(b"EXIF", exif));
    body.extend(riff(b"XMP ", b"<x>trainedAlgorithmicMedia</x>"));
    body.extend(riff(b"C2PA", b"jumbf c2pa"));
    let mut out = b"RIFF".to_vec();
    out.extend((body.len() as u32).to_le_bytes());
    out.extend(body);
    out.extend(b"hidden-tail");
    out
}

fn dirty_gif() -> Vec<u8> {
    let clean = encoded(ImageFormat::Gif);
    let mut out = clean[..clean.len() - 1].to_vec();
    out.extend(b"\x21\xFE\x06FBMD01\0");
    out.extend(b"\x21\xFF\x0BXMP DataXMP\x17trainedAlgorithmicMedia\0");
    out.push(0x3B);
    out.extend(b"hidden-tail");
    out
}

fn pixels(data: &[u8]) -> DynamicImage {
    image::load_from_memory(data).unwrap()
}

fn kinds(data: &[u8]) -> Vec<FindingKind> {
    let findings = analyze(data).unwrap().findings;
    findings.into_iter().map(|f| f.kind).collect()
}

fn assert_clean(dirty: &[u8], format: Format) {
    assert!(!kinds(dirty).is_empty());
    let result = clean(dirty).unwrap();
    assert_eq!(result.format, format);
    assert_eq!(kinds(&result.data), Vec::new());
    for secret in SECRETS {
        let found = result
            .data
            .windows(secret.len())
            .any(|w| w == secret.as_bytes());
        assert!(!found, "{secret} is still in the {format:?}");
    }
    assert_eq!(pixels(dirty), pixels(&result.data), "pixels changed");
    assert_eq!(clean(&result.data).unwrap().data, result.data);
}

#[test]
fn cleans_every_format_without_touching_pixels() {
    assert_clean(&dirty_jpeg(1), Format::Jpeg);
    assert_clean(&dirty_png(&exif(1)), Format::Png);
    assert_clean(&dirty_webp(&exif(1)), Format::WebP);
    assert_clean(&dirty_gif(), Format::Gif);
}

#[test]
fn reports_what_was_found() {
    let found = kinds(&dirty_jpeg(1));
    for kind in [
        FindingKind::Exif,
        FindingKind::Device,
        FindingKind::Location,
        FindingKind::Xmp,
        FindingKind::Iptc,
        FindingKind::FacebookId,
        FindingKind::ContentCredentials,
        FindingKind::AiLabel,
        FindingKind::Comment,
        FindingKind::TrailingData,
    ] {
        assert!(found.contains(&kind), "{kind:?} missing in {found:?}");
    }
}

#[test]
fn rotation_moves_into_the_pixels() {
    let prefixed = [b"Exif\0\0".as_slice(), &exif(6)].concat();
    for dirty in [
        dirty_jpeg(6),
        dirty_png(&exif(6)),
        dirty_webp(&exif(6)),
        dirty_webp(&prefixed),
    ] {
        let result = clean(&dirty).unwrap();
        let image = pixels(&result.data);
        assert_eq!(
            (image.width(), image.height()),
            (16, 24),
            "{:?}",
            result.format
        );
        assert!(kinds(&result.data).is_empty());
    }
}

#[test]
fn wide_gamut_profile_is_converted_and_srgb_is_only_removed() {
    let with_profile = |profile: moxcms::ColorProfile| {
        let clean = encoded(ImageFormat::Jpeg);
        let icc = [
            b"ICC_PROFILE\0\x01\x01".as_slice(),
            &profile.encode().unwrap(),
        ]
        .concat();
        [&clean[..2], &segment(0xE2, &icc), &clean[2..]].concat()
    };
    let srgb = with_profile(moxcms::ColorProfile::new_srgb());
    let result = clean(&srgb).unwrap();
    assert!(result.notes.is_empty(), "{:?}", result.notes);
    assert_eq!(pixels(&srgb), pixels(&result.data));

    let p3 = with_profile(moxcms::ColorProfile::new_display_p3());
    let result = clean(&p3).unwrap();
    assert!(result.notes.contains(&Note::ConvertedToSrgb));
    assert_ne!(pixels(&p3), pixels(&result.data));
    assert!(kinds(&result.data).is_empty());
}

#[test]
fn damaged_files_give_an_error_and_never_panic() {
    for dirty in [
        dirty_jpeg(6),
        dirty_png(&exif(1)),
        dirty_webp(&exif(1)),
        dirty_gif(),
    ] {
        for end in 0..dirty.len() {
            let _ = clean(&dirty[..end]);
        }
        for i in 0..dirty.len() {
            let mut broken = dirty.clone();
            broken[i] ^= 0xFF;
            let _ = analyze(&broken);
        }
    }
    assert!(clean(b"not an image").is_err());
}

#[test]
fn saving_never_replaces_a_file() {
    let folder = std::env::temp_dir().join(format!("exifrinse-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let original = folder.join("ChatGPT Image.jpeg");
    let result = clean(&dirty_jpeg(1)).unwrap();

    let names: Vec<_> = [true, true, false, false]
        .into_iter()
        .map(|neutral| save::save(&result, &original, neutral).unwrap())
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    std::fs::remove_dir_all(&folder).unwrap();
    assert_eq!(
        names,
        [
            "image-001.jpg",
            "image-002.jpg",
            "ChatGPT Image.jpg",
            "ChatGPT Image-2.jpg"
        ]
    );
}

#[test]
fn preview_is_square_and_already_turned() {
    let preview = thumbnail(&dirty_jpeg(6), 8).unwrap();
    assert_eq!((preview.width, preview.height), (16, 24));
    assert_eq!(preview.image.dimensions(), (8, 8));
}

#[test]
fn a_tiny_file_cannot_claim_a_huge_picture() {
    let mut bomb = encoded(ImageFormat::Jpeg);
    let frame = bomb.windows(2).position(|w| w == [0xFF, 0xC0]).unwrap();
    bomb[frame + 5..frame + 9].copy_from_slice(&[0xFF, 0xDC, 0xFF, 0xDC]);
    assert!(matches!(thumbnail(&bomb, 8), Err(Error::Decode(_))));
    assert!(matches!(clean(&bomb), Err(Error::Decode(_))));
}

#[test]
fn hostile_names_stay_short() {
    let png = encoded(ImageFormat::Png);
    let with = |chunks: Vec<u8>| [&png[..33], &chunks, &png[33..]].concat();
    let long_key = with(png_chunk(b"tEXt", &[b'A'; 100_000]));
    let many = (0..2_000u32).flat_map(|n| {
        let letter = |place: u32| b'a' + (n / 26u32.pow(place) % 26) as u8;
        png_chunk(&[letter(0), letter(1), letter(2), b'x'], b"")
    });
    for dirty in [long_key, with(many.collect())] {
        for finding in analyze(&dirty).unwrap().findings {
            if let Detail::Text(text) = finding.detail {
                assert!(text.chars().count() < 300, "{} characters", text.len());
            }
        }
        assert!(kinds(&clean(&dirty).unwrap().data).is_empty());
    }
}

#[test]
fn drawing_blocks_cannot_carry_hidden_data() {
    let secret = b"SECRET-TRACKING-ID";
    let hidden = |data: &[u8]| data.windows(secret.len()).any(|w| w == secret);

    let gif = encoded(ImageFormat::Gif);
    let table = 13 + (3 << ((gif[10] & 7) + 1)) * usize::from(gif[10] >> 7);
    let mut control = vec![0x21, 0xF9, 4, 0, 0, 0, 0, secret.len() as u8];
    control.extend(secret);
    control.push(0);
    let gif = [&gif[..table], &control, &gif[table..]].concat();

    let png = encoded(ImageFormat::Png);
    let png = [&png[..33], &png_chunk(b"gAMA", secret), &png[33..]].concat();

    for dirty in [gif, png] {
        assert!(hidden(&dirty));
        assert!(!hidden(&clean(&dirty).unwrap().data));
        assert!(kinds(&dirty).contains(&FindingKind::Other));
    }
}
