<div align="center">

<img src="assets/icon.png" width="112" alt="ExifRinse logo: a water drop with mountains inside">

# ExifRinse

**Remove EXIF, GPS and hidden metadata from your photos. Offline, free and open source.**

[![CI](https://github.com/miguel3014/exifrinse/actions/workflows/ci.yml/badge.svg)](https://github.com/miguel3014/exifrinse/actions/workflows/ci.yml)
[![Latest release](https://img.shields.io/github/v/release/miguel3014/exifrinse)](https://github.com/miguel3014/exifrinse/releases/latest)
[![License: Apache 2.0](https://img.shields.io/badge/license-Apache%202.0-blue)](LICENSE)

[**Download for Windows**](https://github.com/miguel3014/exifrinse/releases/latest) · [Why](#why-exifrinse) · [How it works](#how-it-works) · [Contribute](CONTRIBUTING.md)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/list-dark.png">
  <img src="docs/screenshots/list-light.png" width="820" alt="ExifRinse showing the metadata found in four photos: GPS location, device, date, color profile and more">
</picture>

</div>

## Why ExifRinse?

A photo says more than what you see in it. The file can also carry **where you were, when, and with which phone**, the programs you used, notes you forgot about and IDs added by social networks. Anyone who receives the original file can read all of that.

Many tools that remove it ask you to upload your photos to a website, or need the command line. ExifRinse is a small window where you drop your photos:

- **Private.** It never connects to the internet. Your photos do not leave your PC.
- **Clear.** It shows what each photo carries before you clean it.
- **Careful.** It writes new copies and never touches the originals.
- **Faithful.** Pixels stay identical whenever possible, and photos do not end up sideways or with odd colors.
- **Light.** One program of about 11 MB. No browser inside.

## What it removes

| | |
| --- | --- |
| **Camera and place** | EXIF, GPS location, phone or camera model, dates |
| **Editing** | XMP, IPTC, software names, comments, custom text, embedded thumbnails |
| **Origin labels** | C2PA Content Credentials, AI-generation labels, Facebook IDs |
| **Everything else** | ICC color profiles, unknown blocks, data hidden after the image |

It works with **JPEG, PNG, WebP and GIF**, including animations.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/done-dark.png">
  <img src="docs/screenshots/done-light.png" width="820" alt="ExifRinse after cleaning: every photo is marked as clean, with the name of its new copy">
</picture>

## Install

**Windows 10 and 11.** Get the installer from the [latest release](https://github.com/miguel3014/exifrinse/releases/latest). It needs no administrator rights. There is also a portable version that runs without installing.

> [!NOTE]
> The program is not signed yet, so Windows may show "Windows protected your PC". Compare the file with `SHA256SUMS.txt` from the release, then choose **More info → Run anyway**.

**From source**, with [Rust](https://rustup.rs) 1.95 or newer:

```bash
git clone https://github.com/miguel3014/exifrinse
cd exifrinse
cargo run --release
```

macOS and Linux are not tested yet. If you try them, please [tell us how it went](https://github.com/miguel3014/exifrinse/issues).

## Use it

1. Drop photos or folders on the window.
2. See what each one carries. Open the arrow for details.
3. Press **Clean**. The copies go to an `ExifRinse` folder next to the originals.

With **Neutral names**, copies are called `image-001.jpg`, because names like `IMG_20260814_Paris.jpg` give clues too.

The app follows the theme and language of your system. You can change both in Settings: English, Spanish, Portuguese, French, German or Italian, in light or dark.

## How it works

Most cleaners look for known metadata and delete it. ExifRinse does the opposite: it copies **only the blocks needed to draw the image** and leaves everything else behind, including metadata nobody has heard of yet.

Two things in the metadata do change how a photo looks: rotation and color profile. ExifRinse applies them to the pixels before removing them. That is the only case in which a JPEG is compressed again, at quality 95, and the app tells you.

Each copy is checked before it is saved. If any metadata is left, nothing is written.

## What it does not do

- **It does not remove invisible watermarks**, such as SynthID. They are part of the pixels, not of the metadata.
- **It does not hide what the photo shows.** Faces, street signs and reflections are still there.
- **It does not replace disclosure.** Removing a label does not change how an image was made. If a site or the law asks you to say that an image was made with AI, you still have to.
- HEIC, AVIF, TIFF and RAW are not supported yet.

## Contribute

Bug reports, ideas, translations and code are welcome. Start with [CONTRIBUTING.md](CONTRIBUTING.md). To report a security problem, see [SECURITY.md](SECURITY.md).

## Disclaimer

**You use ExifRinse at your own risk.** It is provided "as is", without warranties of any kind. To the extent the law allows, the author is not liable for any damage or loss that comes from using it, from errors in the program, or from metadata that was not detected or removed. Keep your originals, and check the copies before you share anything sensitive.

**You are responsible for how you use it.** That includes having the rights to the images you process and following the law and the rules of the sites where you publish them. The author does not endorse using it to deceive others, infringe copyright or hide evidence.

The full legal terms are in sections 7 (Disclaimer of Warranty) and 8 (Limitation of Liability) of the [license](LICENSE).

## License and credit

Created by **Miguel Milán Isaac (apayuscs)**, [@miguel3014](https://github.com/miguel3014).

Released under the [Apache License 2.0](LICENSE). You can use, change and share it, also in commercial products, as long as you keep the license and the credit in the [NOTICE](NOTICE) file.

Made with [egui](https://github.com/emilk/egui), [image](https://github.com/image-rs/image), [moxcms](https://github.com/awxkee/moxcms) and [Phosphor Icons](https://phosphoricons.com). See all [third-party licenses](THIRD-PARTY-LICENSES.html).
