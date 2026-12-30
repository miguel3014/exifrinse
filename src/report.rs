use exif::{Context, Exif, In, Tag, Value};

use crate::{Block, Kind};

/// Something found in the file. The app puts it into words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub kind: FindingKind,
    pub detail: Detail,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FindingKind {
    Exif,
    Device,
    Location,
    Date,
    Software,
    Xmp,
    Iptc,
    ColorProfile,
    ContentCredentials,
    AiLabel,
    FacebookId,
    Comment,
    Text,
    Thumbnail,
    TrailingData,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Detail {
    /// Taken from the file as it is.
    Text(String),
    Fields(usize),
    Bytes(usize),
}

/// Longest text taken from a file. Hostile files carry names of many megabytes.
const MAX_TEXT: usize = 120;

/// Text that generators leave in XMP, C2PA, EXIF or PNG text blocks.
const AI_MARKS: [&str; 12] = [
    "trainedAlgorithmicMedia",
    "algorithmicMedia",
    "Midjourney",
    "DALL-E",
    "ChatGPT",
    "OpenAI",
    "Stable Diffusion",
    "ComfyUI",
    "Adobe Firefly",
    "Made with Google AI",
    "Negative prompt:",
    "class_type",
];

pub(crate) fn findings(blocks: &[Block]) -> Vec<Finding> {
    let mut list = Vec::new();
    for block in blocks {
        let size = Detail::Bytes(block.payload.len());
        let (kind, detail) = match block.kind {
            Kind::Exif => {
                exif(&block.payload, &mut list);
                continue;
            }
            Kind::Xmp => (FindingKind::Xmp, size),
            Kind::Iptc => (FindingKind::Iptc, size),
            Kind::Icc => (FindingKind::ColorProfile, size),
            Kind::C2pa => (FindingKind::ContentCredentials, size),
            Kind::Comment => (
                FindingKind::Comment,
                text(&String::from_utf8_lossy(&block.payload)),
            ),
            Kind::Text => (FindingKind::Text, text(&block.name)),
            Kind::Modified => (FindingKind::Date, modified(&block.payload)),
            Kind::Thumbnail => (FindingKind::Thumbnail, size),
            Kind::Trailing => (FindingKind::TrailingData, size),
            Kind::Other => (FindingKind::Other, text(&block.name)),
        };
        add(&mut list, kind, detail);
    }
    for payload in blocks.iter().map(|block| &block.payload) {
        if contains(payload, "FBMD") {
            add(&mut list, FindingKind::FacebookId, text("FBMD"));
        }
        if let Some(mark) = AI_MARKS.iter().find(|mark| contains(payload, mark)) {
            add(&mut list, FindingKind::AiLabel, text(mark));
        }
    }
    list
}

/// Long metadata is split over several blocks: one entry per kind is enough.
fn add(list: &mut Vec<Finding>, kind: FindingKind, detail: Detail) {
    let Some(found) = list.iter_mut().find(|f| f.kind == kind) else {
        list.push(Finding { kind, detail });
        return;
    };
    let lists_names = matches!(kind, FindingKind::Text | FindingKind::Other);
    if let (true, Detail::Text(names), Detail::Text(name)) =
        (lists_names, &mut found.detail, detail)
    {
        if names.len() < MAX_TEXT && !names.split(", ").any(|known| known == name) {
            names.push_str(", ");
            names.push_str(&name);
        }
    }
}

fn exif(payload: &[u8], list: &mut Vec<Finding>) {
    let Ok(data) = exif::Reader::new().read_raw(payload.to_vec()) else {
        add(list, FindingKind::Exif, Detail::Bytes(payload.len()));
        return;
    };
    let fields = data.fields().count();
    add(list, FindingKind::Exif, Detail::Fields(fields));

    let value = |tag| {
        data.get_field(tag, In::PRIMARY)
            .map(|f| f.display_value().to_string().trim_matches('"').to_string())
            .filter(|v| !v.is_empty())
    };
    let device: Vec<_> = [value(Tag::Make), value(Tag::Model)]
        .into_iter()
        .flatten()
        .collect();
    if !device.is_empty() {
        add(list, FindingKind::Device, text(&device.join(" ")));
    }
    let gps_fields = data
        .fields()
        .filter(|f| f.tag.context() == Context::Gps)
        .count();
    if gps_fields > 0 {
        let place = coordinate(&data, Tag::GPSLatitude, Tag::GPSLatitudeRef)
            .zip(coordinate(&data, Tag::GPSLongitude, Tag::GPSLongitudeRef))
            .map(|(lat, lon)| text(&format!("{lat:.5}, {lon:.5}")));
        let detail = place.unwrap_or(Detail::Fields(gps_fields));
        add(list, FindingKind::Location, detail);
    }
    if let Some(date) = value(Tag::DateTimeOriginal).or_else(|| value(Tag::DateTime)) {
        add(list, FindingKind::Date, text(&date));
    }
    if let Some(software) = value(Tag::Software) {
        add(list, FindingKind::Software, text(&software));
    }
}

/// PNG modification time: year, month, day, hour, minute and second.
fn modified(payload: &[u8]) -> Detail {
    match *payload {
        [y1, y2, month, day, hour, minute, second] => {
            let year = u16::from_be_bytes([y1, y2]);
            text(&format!(
                "{year}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02}"
            ))
        }
        _ => Detail::Bytes(payload.len()),
    }
}

/// Decimal degrees, ready to paste into a map.
fn coordinate(data: &Exif, value: Tag, reference: Tag) -> Option<f64> {
    let Value::Rational(parts) = &data.get_field(value, In::PRIMARY)?.value else {
        return None;
    };
    let [degrees, minutes, seconds] = parts.get(..3)? else {
        return None;
    };
    let total = degrees.to_f64() + minutes.to_f64() / 60.0 + seconds.to_f64() / 3600.0;
    let negative = data.get_field(reference, In::PRIMARY).is_some_and(
        |f| matches!(&f.value, Value::Ascii(v) if v.iter().any(|s| s == b"S" || s == b"W")),
    );
    total
        .is_finite()
        .then_some(if negative { -total } else { total })
}

fn text(value: &str) -> Detail {
    let printable = value
        .chars()
        .filter(|c| !c.is_control() && *c != char::REPLACEMENT_CHARACTER)
        .take(MAX_TEXT)
        .collect();
    Detail::Text(printable)
}

fn contains(haystack: &[u8], needle: &str) -> bool {
    haystack
        .windows(needle.len())
        .any(|w| w.eq_ignore_ascii_case(needle.as_bytes()))
}
