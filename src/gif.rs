use crate::{Block, Error, Kind, Stripped};

pub(crate) fn strip(data: &[u8]) -> Result<Stripped, Error> {
    let flags = *data.get(10).ok_or(Error::Damaged)?;
    let mut i = 13 + color_table_size(flags);
    let mut out = data.get(..i).ok_or(Error::Damaged)?.to_vec();
    let mut removed = Vec::new();
    let mut frames = 0;

    loop {
        let start = i;
        match *data.get(i).ok_or(Error::Damaged)? {
            0x3B => {
                out.push(0x3B);
                i += 1;
                break;
            }
            0x2C => {
                let flags = *data.get(i + 9).ok_or(Error::Damaged)?;
                // Descriptor, local palette and the LZW code size byte.
                i = blocks_end(data, i + 10 + color_table_size(flags) + 1)?;
                out.extend_from_slice(&data[start..i]);
                frames += 1;
            }
            0x21 => {
                let label = *data.get(i + 1).ok_or(Error::Damaged)?;
                i = blocks_end(data, i + 2)?;
                let block = &data[start..i];
                let app = block.get(3..14).unwrap_or_default();
                match label {
                    // Exactly one sub-block of four bytes: anything longer hides data.
                    0xF9 if block.len() == 8 => out.extend_from_slice(block),
                    // Only the loop counter is kept, never extra data in the block.
                    0xFF if (app == b"NETSCAPE2.0" || app == b"ANIMEXTS1.0")
                        && block.len() == 19 =>
                    {
                        out.extend_from_slice(block)
                    }
                    0xFF if app.starts_with(b"XMP Data") => {
                        removed.push(Block::new(Kind::Xmp, block))
                    }
                    0xFF if app.starts_with(b"ICCRGBG1") => {
                        removed.push(Block::new(Kind::Icc, block))
                    }
                    0xFF if app.starts_with(b"C2PA") => removed.push(Block::new(Kind::C2pa, block)),
                    0xFE => removed.push(Block::new(Kind::Comment, &text(&block[2..]))),
                    _ => removed.push(Block::new(Kind::Other, block)),
                }
            }
            _ => return Err(Error::Damaged),
        }
    }

    if i < data.len() {
        removed.push(Block::new(Kind::Trailing, &data[i..]));
    }
    Ok(Stripped {
        data: out,
        removed,
        animated: frames > 1,
    })
}

fn color_table_size(flags: u8) -> usize {
    if flags & 0x80 != 0 {
        3 << ((flags & 7) + 1)
    } else {
        0
    }
}

/// Joins the sub-blocks without their size bytes.
fn text(mut blocks: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    while let Some((&size, rest)) = blocks.split_first() {
        let (part, next) = rest.split_at(rest.len().min(size as usize));
        out.extend_from_slice(part);
        blocks = next;
    }
    out
}

/// Position after the sub-blocks that start at `i`, terminator included.
fn blocks_end(data: &[u8], mut i: usize) -> Result<usize, Error> {
    loop {
        let size = *data.get(i).ok_or(Error::Damaged)? as usize;
        i += 1 + size;
        if size == 0 {
            return Ok(i);
        }
    }
}
