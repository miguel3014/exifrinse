# Changelog

This project follows [Semantic Versioning](https://semver.org).

## [1.0.1] - 2026-12-30

### Security
- A tiny image that claims a huge size no longer uses up the memory and the processor.
- Images with thousands of unknown blocks or very long names no longer freeze the analysis.
- Files over 1 GB are rejected instead of being loaded into memory.
- GIF control blocks and small PNG chunks of a wrong size are removed: they could hide data.
- Windows libraries and Explorer always come from the Windows folder, never from the folder of the program.

### Changed
- Updated every dependency, including egui 0.38. Building from source needs Rust 1.95.

## [1.0.0] - 2026-12-29

First public release.

### Added
- Removes EXIF, GPS, XMP, IPTC, C2PA Content Credentials, ICC profiles, comments, text blocks, thumbnails and data hidden after the image.
- JPEG, PNG, WebP and GIF, including animations.
- Shows what each photo carries before cleaning it.
- Drag and drop of files and folders, thumbnails and batch cleaning.
- Applies rotation and color profile to the pixels first, so photos look the same.
- Light and dark themes that follow the system.
- English, Spanish, Portuguese, French, German and Italian.
- Windows installer that needs no administrator rights.

[1.0.1]: https://github.com/miguel3014/exifrinse/releases/tag/v1.0.1
[1.0.0]: https://github.com/miguel3014/exifrinse/releases/tag/v1.0.0
