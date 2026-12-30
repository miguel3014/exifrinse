use crate::{Block, Error, Kind, Stripped};

pub(crate) const SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";

/// Pixels, palette, transparency, animation and numeric colour information.
const KEEP: [&[u8; 4]; 13] = [
    b"IHDR", b"PLTE", b"IDAT", b"IEND", b"tRNS", b"sBIT", b"gAMA", b"cHRM", b"sRGB", b"cICP",
    b"acTL", b"fcTL", b"fdAT",
];

pub(crate) fn strip(data: &[u8]) -> Result<Stripped, Error> {
    let mut out = SIGNATURE.to_vec();
    let mut removed = Vec::new();
    let mut animated = false;
    let mut i = SIGNATURE.len();

    loop {
        let header = data.get(i..i + 8).ok_or(Error::Damaged)?;
        let length = u32::from_be_bytes([header[0], header[1], header[2], header[3]]) as usize;
        let name: [u8; 4] = [header[4], header[5], header[6], header[7]];
        let end = i
            .checked_add(12)
            .and_then(|n| n.checked_add(length))
            .filter(|&n| n <= data.len())
            .ok_or(Error::Damaged)?;
        let payload = &data[i + 8..end - 4];

        if KEEP.contains(&&name) && has_valid_size(&name, length) {
            animated |= &name == b"acTL";
            out.extend_from_slice(&data[i..end]);
        } else if let Some(block) = classify(&name, payload) {
            removed.push(block);
        }
        i = end;
        if &name == b"IEND" {
            break;
        }
    }

    if i < data.len() {
        removed.push(Block::new(Kind::Trailing, &data[i..]));
    }
    Ok(Stripped {
        data: out,
        removed,
        animated,
    })
}

/// The decoder ignores small chunks of a wrong size, so they could hide data.
fn has_valid_size(name: &[u8; 4], length: usize) -> bool {
    match name {
        b"tRNS" => length <= 256,
        b"sBIT" => length <= 4,
        b"gAMA" | b"cICP" => length == 4,
        b"cHRM" => length == 32,
        b"sRGB" => length == 1,
        b"acTL" => length == 8,
        b"fcTL" => length == 26,
        b"IEND" => length == 0,
        _ => true,
    }
}

fn classify(name: &[u8; 4], payload: &[u8]) -> Option<Block> {
    let block = match name {
        b"eXIf" => Block::new(Kind::Exif, payload),
        b"iCCP" => Block::new(Kind::Icc, payload),
        b"caBX" => Block::new(Kind::C2pa, payload),
        b"tEXt" | b"zTXt" | b"iTXt" => {
            let key = payload.split(|&b| b == 0).next().unwrap_or_default();
            let key = String::from_utf8_lossy(key).into_owned();
            let kind = if key == "XML:com.adobe.xmp" {
                Kind::Xmp
            } else {
                Kind::Text
            };
            Block::named(kind, key, payload)
        }
        b"tIME" => Block::new(Kind::Modified, payload),
        _ => Block::named(Kind::Other, String::from_utf8_lossy(name), payload),
    };
    Some(block)
}
