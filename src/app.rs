//! The list of images and what can be done with it.

use std::path::{Path, PathBuf};

use eframe::egui::{Context, TextureHandle, TextureOptions};
use exifrinse::{Error, Finding, Note};

use crate::settings::Settings;
use crate::worker::{Event, Job, Worker};

pub const EXTENSIONS: [&str; 5] = ["jpg", "jpeg", "png", "webp", "gif"];

pub enum Status {
    Analyzing,
    Ready,
    Cleaning,
    Done { output: PathBuf, notes: Vec<Note> },
    Failed(Error),
}

pub struct Item {
    pub id: u64,
    pub path: PathBuf,
    pub name: String,
    pub status: Status,
    pub format: &'static str,
    pub bytes: usize,
    pub dimensions: Option<(u32, u32)>,
    pub findings: Vec<Finding>,
    pub thumbnail: Option<TextureHandle>,
    pub open: bool,
}

pub struct App {
    pub items: Vec<Item>,
    pub settings: Settings,
    pub logo: TextureHandle,
    worker: Worker,
    next_id: u64,
}

#[derive(Default)]
pub struct Counts {
    pub analyzing: usize,
    pub ready: usize,
    pub cleaning: usize,
    pub done: usize,
    pub traces: usize,
}

impl App {
    pub fn new(ctx: &Context, logo: TextureHandle, settings: Settings) -> Self {
        Self {
            items: Vec::new(),
            settings,
            logo,
            worker: Worker::start(ctx.clone()),
            next_id: 0,
        }
    }

    pub fn add(&mut self, paths: impl IntoIterator<Item = PathBuf>) {
        for path in paths {
            if path.is_dir() {
                let files = std::fs::read_dir(&path).into_iter().flatten().flatten();
                let mut images: Vec<_> = files
                    .map(|file| file.path())
                    .filter(|p| p.is_file() && is_image(p))
                    .collect();
                images.sort();
                self.add(images);
            } else if !self.items.iter().any(|item| item.path == path) {
                self.next_id += 1;
                self.worker.send(self.next_id, Job::Analyze(path.clone()));
                self.items.push(Item {
                    id: self.next_id,
                    name: path
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned(),
                    path,
                    status: Status::Analyzing,
                    format: "",
                    bytes: 0,
                    dimensions: None,
                    findings: Vec::new(),
                    thumbnail: None,
                    open: false,
                });
            }
        }
    }

    pub fn pick_files(&mut self) {
        let files = rfd::FileDialog::new()
            .add_filter(self.settings.strings().images, &EXTENSIONS)
            .pick_files();
        self.add(files.unwrap_or_default());
    }

    pub fn clean_all(&mut self) {
        for item in &mut self.items {
            if matches!(item.status, Status::Ready) {
                item.status = Status::Cleaning;
                let job = Job::Clean {
                    path: item.path.clone(),
                    neutral_name: self.settings.neutral_names,
                };
                self.worker.send(item.id, job);
            }
        }
    }

    pub fn receive(&mut self, ctx: &Context) {
        while let Some((id, event)) = self.worker.next_event() {
            // The image may have been taken off the list in the meantime.
            let Some(item) = self.items.iter_mut().find(|item| item.id == id) else {
                continue;
            };
            match event {
                Event::Analyzed {
                    format,
                    bytes,
                    findings,
                } => {
                    item.format = format;
                    item.bytes = bytes;
                    item.findings = findings;
                    item.status = Status::Ready;
                }
                Event::Preview {
                    image,
                    width,
                    height,
                } => {
                    let name = format!("thumbnail-{id}");
                    item.thumbnail = Some(ctx.load_texture(name, image, TextureOptions::LINEAR));
                    item.dimensions = Some((width, height));
                }
                Event::Cleaned { output, notes } => item.status = Status::Done { output, notes },
                Event::Failed(error) => item.status = Status::Failed(error),
            }
        }
    }

    pub fn counts(&self) -> Counts {
        let mut counts = Counts::default();
        for item in &self.items {
            match item.status {
                Status::Analyzing => counts.analyzing += 1,
                Status::Ready => {
                    counts.ready += 1;
                    counts.traces += item.findings.len();
                }
                Status::Cleaning => counts.cleaning += 1,
                Status::Done { .. } => counts.done += 1,
                Status::Failed(_) => {}
            }
        }
        counts
    }

    pub fn last_output(&self) -> Option<&Path> {
        self.items.iter().rev().find_map(|item| match &item.status {
            Status::Done { output, .. } => Some(output.as_path()),
            _ => None,
        })
    }
}

fn is_image(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
}

#[cfg(windows)]
pub fn show_in_folder(path: &Path) {
    use std::os::windows::process::CommandExt;
    // With its full path, so that a fake explorer.exe next to this program never runs.
    let windows = std::env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into());
    // Explorer needs the quotes around the path only, not around the whole argument.
    let _ = std::process::Command::new(Path::new(&windows).join("explorer.exe"))
        .raw_arg(format!("/select,\"{}\"", path.display()))
        .spawn();
}

#[cfg(not(windows))]
pub fn show_in_folder(path: &Path) {
    let folder = path.parent().unwrap_or(path);
    let _ = std::process::Command::new("xdg-open").arg(folder).spawn();
}
