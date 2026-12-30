# Contributing

Thanks for your help! Bug reports, translations and code are all welcome.

## Set up

You need [Rust](https://rustup.rs) 1.95 or newer. On Windows, also the Visual Studio C++ Build Tools.

```bash
cargo run              # open the app
cargo test             # run the tests
cargo fmt              # format
cargo clippy --all-targets -- -D warnings
```

Build the Windows installer with [NSIS](https://nsis.sourceforge.io) (`winget install NSIS.NSIS`):

```powershell
pwsh installer/build.ps1   # dist/ExifRinse-Setup-<version>.exe
```

## Where things are

| Path | What it does |
| --- | --- |
| `src/lib.rs` | `analyze()`, `clean()` and `thumbnail()`. Knows nothing about the window |
| `src/jpeg.rs`, `png.rs`, `webp.rs`, `gif.rs` | Which blocks each format keeps |
| `src/pixels.rs` | Applies rotation and color profile before they are removed |
| `src/report.rs` | Turns the removed blocks into findings |
| `src/save.rs` | Writes the clean copy |
| `src/app.rs`, `worker.rs` | List of photos and background work |
| `src/view.rs`, `widgets.rs`, `theme.rs` | What the window shows |
| `src/i18n.rs` | Texts in every language |
| `src/settings.rs` | Choices kept between sessions |

## Rules of the project

- **Keep a list of what stays, not of what goes.** Only blocks needed to draw the image are copied. Unknown data is removed.
- **Never touch the original**, and never overwrite a file.
- **Do not recompress** unless rotation or color has to be applied.
- **No network access.** The app must work fully offline.
- A change in behavior needs a test in `tests/clean.rs`.

## Add a language

1. Add it to `Language` in `src/i18n.rs`, with its code and its own name.
2. Copy the `ENGLISH` texts and translate them. The compiler tells you if one is missing.
3. Add it to `installer/setup.nsi` if NSIS supports it.

## Pull requests

Keep each one about a single thing, explain why it is needed, and add a line to `CHANGELOG.md`. By contributing you agree that your work is released under the [Apache License 2.0](LICENSE).
