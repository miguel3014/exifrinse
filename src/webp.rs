use crate::{Block, Error, Kind, Stripped};

const FLAG_ANIMATION: u8 = 0x02;
const FLAG_ALPHA: u8 = 0x10;

struct Chunk<'a> {
    name: [u8; 4],
    payload: &'a [u8],
}

pub(crate) fn strip(data: &[u8]) -> Result<Stripped, Error> {
    let size = data
        .get(4..8)
        .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
        .ok_or(Error::Damaged)?;
    let end = size
        .checked_add(8)
        .filter(|&n| n >= 12)
        .ok_or(Error::Damaged)?;
    let body = data.get(12..end).ok_or(Error::Damaged)?;

    let mut out = b"RIFF\0\0\0\0WEBP".to_vec();
    let mut removed = Vec::new();
    let mut animated = false;
    let mut has_image = false;

    for chunk in chunks(body)? {
        match &chunk.name {
            b"VP8X" => {
                let mut header = chunk.payload.get(..10).ok_or(Error::Damaged)?.to_vec();
                header[0] &= FLAG_ANIMATION | FLAG_ALPHA;
                header[1..4].fill(0);
                animated = header[0] & FLAG_ANIMATION != 0;
                write_chunk(&mut out, b"VP8X", &header);
            }
            b"ANMF" => {
                has_image = true;
                let frame = clean_frame(chunk.payload, &mut removed)?;
                write_chunk(&mut out, b"ANMF", &frame);
            }
            b"VP8 " | b"VP8L" | b"ALPH" | b"ANIM" => {
                has_image |= chunk.name.starts_with(b"VP8");
                write_chunk(&mut out, &chunk.name, chunk.payload);
            }
            _ => removed.push(classify(&chunk)),
        }
    }
    if !has_image {
        return Err(Error::Damaged);
    }
    let riff_size = (out.len() - 8) as u32;
    out[4..8].copy_from_slice(&riff_size.to_le_bytes());

    // RIFF pads odd sizes with one zero byte, which is not hidden data.
    let trailing = &data[end..];
    if !trailing.is_empty() && trailing != [0] {
        removed.push(Block::new(Kind::Trailing, trailing));
    }
    Ok(Stripped {
        data: out,
        removed,
        animated,
    })
}

/// Animation frames may carry their own unknown chunks after a 16-byte header.
fn clean_frame(payload: &[u8], removed: &mut Vec<Block>) -> Result<Vec<u8>, Error> {
    let mut frame = payload.get(..16).ok_or(Error::Damaged)?.to_vec();
    for chunk in chunks(&payload[16..])? {
        if matches!(&chunk.name, b"VP8 " | b"VP8L" | b"ALPH") {
            write_chunk(&mut frame, &chunk.name, chunk.payload);
        } else {
            removed.push(classify(&chunk));
        }
    }
    Ok(frame)
}

fn chunks(body: &[u8]) -> Result<Vec<Chunk<'_>>, Error> {
    let mut list = Vec::new();
    let mut i = 0;
    while i + 8 <= body.len() {
        let name = [body[i], body[i + 1], body[i + 2], body[i + 3]];
        let size =
            u32::from_le_bytes([body[i + 4], body[i + 5], body[i + 6], body[i + 7]]) as usize;
        let start = i + 8;
        let end = start
            .checked_add(size)
            .filter(|&n| n <= body.len())
            .ok_or(Error::Damaged)?;
        list.push(Chunk {
            name,
            payload: &body[start..end],
        });
        i = end + (size & 1);
    }
    Ok(list)
}

fn write_chunk(out: &mut Vec<u8>, name: &[u8; 4], payload: &[u8]) {
    out.extend_from_slice(name);
    out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    out.extend_from_slice(payload);
    if payload.len() % 2 == 1 {
        out.push(0);
    }
}

fn classify(chunk: &Chunk) -> Block {
    match &chunk.name {
        b"EXIF" => {
            // Some tools keep the JPEG prefix in front of the TIFF data.
            let p = chunk.payload;
            Block::new(Kind::Exif, p.strip_prefix(b"Exif\0\0").unwrap_or(p))
        }
        b"XMP " => Block::new(Kind::Xmp, chunk.payload),
        b"ICCP" => Block::new(Kind::Icc, chunk.payload),
        b"C2PA" => Block::new(Kind::C2pa, chunk.payload),
        name => Block::named(Kind::Other, String::from_utf8_lossy(name), chunk.payload),
    }
}
