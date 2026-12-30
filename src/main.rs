#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod i18n;
mod settings;
mod theme;
mod view;
mod widgets;
mod worker;

use std::path::PathBuf;

use app::App;
use eframe::egui::{self, ColorImage, TextureOptions};
use settings::Settings;

const ICON: &[u8] = include_bytes!("../assets/icon.png");

fn main() -> eframe::Result {
    let icon = eframe::icon_data::from_png_bytes(ICON).expect("the built-in icon is a valid PNG");
    let size = [icon.width as usize, icon.height as usize];
    let logo = ColorImage::from_rgba_unmultiplied(size, &icon.rgba);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_icon(icon)
            .with_inner_size([900.0, 660.0])
            .with_min_inner_size([640.0, 460.0])
            .with_drag_and_drop(true),
        centered: true,
        ..Default::default()
    };
    eframe::run_native(
        "ExifRinse",
        options,
        Box::new(|cc| {
            theme::install(&cc.egui_ctx);
            let settings = Settings::load(cc.storage);
            theme::choose(&cc.egui_ctx, settings.theme);
            let mipmaps = TextureOptions {
                mipmap_mode: Some(egui::TextureFilter::Linear),
                ..TextureOptions::LINEAR
            };
            let logo = cc.egui_ctx.load_texture("logo", logo, mipmaps);
            let mut app = App::new(&cc.egui_ctx, logo, settings);
            // Images dropped on the program icon arrive as arguments.
            app.add(std::env::args_os().skip(1).map(PathBuf::from));
            Ok(Box::new(app))
        }),
    )
}

impl eframe::App for App {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.settings.save(storage);
    }

    fn persist_egui_memory(&self) -> bool {
        false
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.receive(ctx);
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        self.add(dropped.into_iter().filter_map(|file| file.path));
        view::show(self, ctx);
    }
}
