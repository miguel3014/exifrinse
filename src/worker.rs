//! Reads and writes images away from the window, so that it never freezes.

use std::io::ErrorKind;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;

use eframe::egui::{ColorImage, Context};
use exifrinse::{analyze, clean, save, thumbnail, Error, Finding, Note};

/// Twice the size on screen, to stay sharp on high-density displays.
const THUMBNAIL_SIDE: u32 = 128;
/// Anything can be dropped on the window, such as a video that does not fit in memory.
const MAX_FILE: u64 = 1 << 30;

pub enum Job {
    Analyze(PathBuf),
    Clean { path: PathBuf, neutral_name: bool },
}

pub enum Event {
    Analyzed {
        format: &'static str,
        bytes: usize,
        findings: Vec<Finding>,
    },
    Preview {
        image: ColorImage,
        width: u32,
        height: u32,
    },
    Cleaned {
        output: PathBuf,
        notes: Vec<Note>,
    },
    Failed(Error),
}

pub struct Worker {
    jobs: Sender<(u64, Job)>,
    events: Receiver<(u64, Event)>,
}

impl Worker {
    pub fn start(ctx: Context) -> Self {
        let (jobs, queue) = channel::<(u64, Job)>();
        let (sender, events) = channel();
        thread::spawn(move || {
            for (id, job) in queue {
                let emit = |event| {
                    let _ = sender.send((id, event));
                    ctx.request_repaint();
                };
                // A decoder bug on one image must not stop the rest of the list.
                let result = catch_unwind(AssertUnwindSafe(|| run(job, &emit)))
                    .unwrap_or_else(|_| Err(Error::Decode("the decoder stopped".into())));
                if let Err(error) = result {
                    emit(Event::Failed(error));
                }
            }
        });
        Self { jobs, events }
    }

    pub fn send(&self, id: u64, job: Job) {
        // The thread lives as long as this sender, so there is always a receiver.
        let _ = self.jobs.send((id, job));
    }

    pub fn next_event(&self) -> Option<(u64, Event)> {
        self.events.try_recv().ok()
    }
}

fn run(job: Job, emit: &dyn Fn(Event)) -> Result<(), Error> {
    match job {
        Job::Analyze(path) => {
            let data = read(&path)?;
            let analysis = analyze(&data)?;
            emit(Event::Analyzed {
                format: analysis.format.label(),
                bytes: data.len(),
                findings: analysis.findings,
            });
            let preview = thumbnail(&data, THUMBNAIL_SIDE)?;
            let size = [preview.image.width() as _, preview.image.height() as _];
            emit(Event::Preview {
                image: ColorImage::from_rgba_unmultiplied(size, preview.image.as_raw()),
                width: preview.width,
                height: preview.height,
            });
        }
        Job::Clean { path, neutral_name } => {
            let cleaned = clean(&read(&path)?)?;
            let output = save::save(&cleaned, &path, neutral_name)?;
            emit(Event::Cleaned {
                output,
                notes: cleaned.notes,
            });
        }
    }
    Ok(())
}

fn read(path: &Path) -> Result<Vec<u8>, Error> {
    let size = std::fs::metadata(path).map_err(Error::Read)?.len();
    if size > MAX_FILE {
        return Err(Error::Read(ErrorKind::FileTooLarge.into()));
    }
    std::fs::read(path).map_err(Error::Read)
}
