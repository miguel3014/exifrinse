use crate::{Block, Error, Kind, Stripped};

const SOS: u8 = 0xDA;
const EOI: u8 = 0xD9;

struct Segment<'a> {
    marker: u8,
    payload: &'a [u8],
    /// Compressed pixels that follow a SOS segment.
    scan: &'a [u8],
}

pub(crate) fn strip(data: &[u8]) -> Result<Stripped, Error> {
    let (segments, trailing) = parse(data)?;

    let components = segments
        .iter()
        .find(|s| is_frame_header(s.marker))
        .and_then(|s| s.payload.get(5).copied())
        .ok_or(Error::Damaged)?;
    if !segments.iter().any(|s| s.marker == SOS) {
        return Err(Error::Damaged);
    }

    let has_jfif = segments.iter().any(is_jfif);
    let mut out = vec![0xFF, 0xD8];
    let mut removed = Vec::new();

    // These two markers tell decoders how colours are stored. They are rewritten
    // from scratch so that nothing else travels inside them.
    if has_jfif {
        write_segment(&mut out, 0xE0, b"JFIF\0\x01\x01\0\0\x01\0\x01\0\0");
    }
    let adobe_transform = segments.iter().find_map(adobe_transform);
    if let Some(transform) = adobe_transform {
        if components == 4 || (components == 3 && transform == 0 && !has_jfif) {
            let mut payload = b"Adobe\0\x64\0\0\0\0".to_vec();
            payload.push(transform);
            write_segment(&mut out, 0xEE, &payload);
        }
    }

    for segment in &segments {
        if is_drawing_marker(segment.marker) {
            write_segment(&mut out, segment.marker, segment.payload);
            out.extend_from_slice(segment.scan);
        } else if let Some(block) = classify(segment) {
            removed.push(block);
        }
    }
    out.extend_from_slice(&[0xFF, EOI]);

    if !trailing.is_empty() {
        removed.push(Block::new(Kind::Trailing, trailing));
    }
    Ok(Stripped {
        data: out,
        removed,
        animated: false,
    })
}

fn parse(data: &[u8]) -> Result<(Vec<Segment<'_>>, &[u8]), Error> {
    let mut segments = Vec::new();
    let mut i = 2;
    loop {
        // Skip padding and stray bytes up to the next marker.
        while i < data.len() && data[i] != 0xFF {
            i += 1;
        }
        while i < data.len() && data[i] == 0xFF {
            i += 1;
        }
        let Some(&marker) = data.get(i) else {
            // Some cameras omit the end marker; the image is still valid.
            return Ok((segments, &[]));
        };
        i += 1;
        match marker {
            EOI => return Ok((segments, &data[i..])),
            0x00 | 0x01 | 0xD0..=0xD8 => continue,
            _ => {}
        }

        let length = data
            .get(i..i + 2)
            .map(|b| u16::from_be_bytes([b[0], b[1]]) as usize)
            .filter(|&n| n >= 2)
            .ok_or(Error::Damaged)?;
        let payload = data.get(i + 2..i + length).ok_or(Error::Damaged)?;
        i += length;

        let start = i;
        if marker == SOS {
            i = scan_end(data, i);
        }
        segments.push(Segment {
            marker,
            payload,
            scan: &data[start..i],
        });
    }
}

/// Compressed data ends at the first marker that is not an escape or a restart.
fn scan_end(data: &[u8], mut i: usize) -> usize {
    while i + 1 < data.len() {
        if data[i] == 0xFF && !matches!(data[i + 1], 0x00 | 0xD0..=0xD7) {
            return i;
        }
        i += if data[i] == 0xFF { 2 } else { 1 };
    }
    data.len()
}

fn is_frame_header(marker: u8) -> bool {
    matches!(marker, 0xC0..=0xCF) && !matches!(marker, 0xC4 | 0xC8 | 0xCC)
}

fn is_drawing_marker(marker: u8) -> bool {
    is_frame_header(marker) || matches!(marker, 0xC4 | 0xCC | 0xDA..=0xDD)
}

fn is_jfif(segment: &Segment) -> bool {
    segment.marker == 0xE0 && segment.payload.starts_with(b"JFIF\0")
}

fn adobe_transform(segment: &Segment) -> Option<u8> {
    if segment.marker == 0xEE && segment.payload.starts_with(b"Adobe") {
        segment.payload.get(11).copied()
    } else {
        None
    }
}

fn write_segment(out: &mut Vec<u8>, marker: u8, payload: &[u8]) {
    out.extend_from_slice(&[0xFF, marker]);
    out.extend_from_slice(&(payload.len() as u16 + 2).to_be_bytes());
    out.extend_from_slice(payload);
}

/// Returns `None` for the technical markers that are rewritten or carry no information.
fn classify(segment: &Segment) -> Option<Block> {
    let p = segment.payload;
    let block = match segment.marker {
        0xE0 if p.starts_with(b"JFIF\0") => {
            if p.len() <= 14 {
                return None;
            }
            Block::new(Kind::Thumbnail, p)
        }
        0xE0 if p.starts_with(b"JFXX\0") => Block::new(Kind::Thumbnail, p),
        0xE1 if p.starts_with(b"Exif\0") => Block::new(Kind::Exif, p.get(6..).unwrap_or_default()),
        0xE1 if p.starts_with(b"http://ns.adobe.com/") => Block::new(Kind::Xmp, p),
        0xE2 if p.starts_with(b"ICC_PROFILE\0") => Block::new(Kind::Icc, p),
        0xEB => Block::new(Kind::C2pa, p),
        0xED => Block::new(Kind::Iptc, p),
        0xEE if p.starts_with(b"Adobe") => return None,
        0xFE => Block::new(Kind::Comment, p),
        m @ 0xE0..=0xEF => Block::named(Kind::Other, format!("APP{}", m - 0xE0), p),
        m => Block::named(Kind::Other, format!("{m:02X}"), p),
    };
    Some(block)
}
