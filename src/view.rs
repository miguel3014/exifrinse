//! What the window shows.

use eframe::egui::{
    self, pos2, vec2, Align, Align2, CentralPanel, Frame, Image, Label, Layout, Margin, Panel,
    Popup, PopupCloseBehavior, Rect, RectAlign, Response, RichText, ScrollArea, Sense, Spinner,
    Stroke, StrokeKind, ThemePreference, Ui,
};
use egui_phosphor::regular as icons;
use exifrinse::FindingKind;

use crate::app::{show_in_folder, App, Item, Status};
use crate::i18n::{fill, Language, Strings};
use crate::theme::{self, colors, Palette};
use crate::widgets::{button, chip, dashed_frame, icon_button, option, segments, switch, Look};

const THUMBNAIL: f32 = 64.0;
const VERSION: &str = env!("CARGO_PKG_VERSION");
const AUTHOR: &str = "Miguel Milán Isaac (apayuscs)";

enum Action {
    Remove(u64),
    Toggle(u64),
}

pub fn show(app: &mut App, ui: &mut Ui) {
    let t = app.settings.strings();
    let c = colors(ui.ctx());
    let side = Margin::symmetric(20, 14);
    let panel = Frame::new().fill(c.background).inner_margin(side);
    let dragging = ui.input(|i| !i.raw.hovered_files.is_empty());

    Panel::top("header")
        .frame(panel)
        .show_separator_line(false)
        .show(ui, |ui| header(app, ui));
    if !app.items.is_empty() {
        Panel::bottom("footer")
            .frame(Frame::new().fill(c.surface).inner_margin(side))
            .show_separator_line(false)
            .show(ui, |ui| footer(app, ui));
    }
    let margin = Margin {
        left: 20,
        right: if app.items.is_empty() { 20 } else { 6 },
        top: 0,
        bottom: if app.items.is_empty() { 20 } else { 0 },
    };
    CentralPanel::default()
        .frame(panel.inner_margin(margin))
        .show(ui, |ui| {
            if app.items.is_empty() {
                drop_zone(app, ui, dragging);
            } else {
                list(app, ui);
                if dragging {
                    let rect = ui.max_rect().shrink2(vec2(0.0, 8.0));
                    ui.painter()
                        .rect_filled(rect, 14, c.background.gamma_multiply(0.9));
                    dashed_frame(ui, rect.shrink(1.0), 14.0, c.text);
                    ui.painter().text(
                        rect.center(),
                        Align2::CENTER_CENTER,
                        t.drop_here,
                        theme::semibold(18.0),
                        c.text,
                    );
                }
            }
        });
}

fn header(app: &mut App, ui: &mut Ui) {
    let t = app.settings.strings();
    ui.horizontal(|ui| {
        ui.set_height(36.0);
        ui.add(Image::new(&app.logo).fit_to_exact_size(vec2(30.0, 30.0)));
        ui.label(RichText::new("ExifRinse").font(theme::semibold(18.0)));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let gear = icon_button(ui, icons::GEAR_SIX, t.settings, true);
            settings_menu(app, &gear);
            if app.items.is_empty() {
                return;
            }
            if button(ui, Look::Secondary, icons::PLUS, t.add_images, true).clicked() {
                app.pick_files();
            }
            let idle = app.counts().cleaning == 0;
            if button(ui, Look::Ghost, icons::TRASH, t.clear_list, idle).clicked() {
                app.items.clear();
            }
        });
    });
}

fn settings_menu(app: &mut App, gear: &Response) {
    let t = app.settings.strings();
    let c = colors(&gear.ctx);
    let frame = Frame::popup(&gear.ctx.style_of(gear.ctx.theme())).inner_margin(12);
    Popup::from_toggle_button_response(gear)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .align(RectAlign::BOTTOM_END)
        .align_alternatives(&[])
        .gap(6.0)
        .frame(frame)
        .show(|ui| {
            ui.set_width(236.0);
            ui.label(muted(c, t.theme, 12.5));
            let themes = [
                (ThemePreference::System, t.system),
                (ThemePreference::Light, t.light),
                (ThemePreference::Dark, t.dark),
            ];
            if let Some(chosen) = segments(ui, &themes, app.settings.theme) {
                app.settings.theme = chosen;
                theme::choose(ui.ctx(), chosen);
            }
            ui.add_space(8.0);
            ui.label(muted(c, t.language, 12.5));
            ui.spacing_mut().item_spacing.y = 1.0;
            let automatic = format!("{} ({})", t.system, Language::of_system().name());
            let languages = Language::ALL.map(|l| (Some(l), l.name()));
            for (language, name) in std::iter::once((None, automatic.as_str())).chain(languages) {
                if option(ui, name, app.settings.language == language).clicked() {
                    app.settings.language = language;
                }
            }
            ui.add_space(10.0);
            ui.label(muted(c, format!("ExifRinse {VERSION}"), 12.5));
            let author = RichText::new(fill(t.created_by, AUTHOR)).font(theme::text(12.5));
            ui.hyperlink_to(author.color(c.text), env!("CARGO_PKG_REPOSITORY"));
        });
}

fn drop_zone(app: &mut App, ui: &mut Ui, dragging: bool) {
    let t = app.settings.strings();
    let c = colors(ui.ctx());
    let rect = ui.available_rect_before_wrap();
    let glow = ui
        .ctx()
        .animate_bool_responsive(ui.scope_id().with("drop"), dragging);
    let line = c.line_strong.lerp_to_gamma(c.text, glow);
    ui.painter().rect_filled(rect, 16, c.surface);
    dashed_frame(ui, rect.shrink(1.0), 16.0, line);

    ui.vertical_centered(|ui| {
        ui.add_space(((rect.height() - 300.0) / 2.0).max(16.0));
        ui.add(Image::new(&app.logo).fit_to_exact_size(vec2(84.0, 84.0)));
        ui.add_space(14.0);
        ui.label(RichText::new(t.drop_title).font(theme::semibold(21.0)));
        ui.label(muted(c, t.drop_subtitle, 14.0));
        ui.add_space(14.0);
        if button(ui, Look::Primary, icons::IMAGES, t.choose_images, true).clicked() {
            app.pick_files();
        }
        ui.add_space(10.0);
        ui.label(muted(c, "JPEG · PNG · WebP · GIF", 13.0));
    });
    let note = pos2(rect.center().x, rect.bottom() - 18.0);
    ui.painter().text(
        note,
        Align2::CENTER_BOTTOM,
        t.privacy,
        theme::text(12.5),
        c.muted,
    );
}

fn list(app: &mut App, ui: &mut Ui) {
    let t = app.settings.strings();
    let mut action = None;
    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for item in &app.items {
                ui.push_id(item.id, |ui| row(ui, t, item, &mut action));
                ui.add_space(4.0);
            }
            ui.add_space(8.0);
        });
    match action {
        Some(Action::Remove(id)) => app.items.retain(|item| item.id != id),
        Some(Action::Toggle(id)) => {
            for item in app.items.iter_mut().filter(|item| item.id == id) {
                item.open = !item.open;
            }
        }
        None => {}
    }
}

fn row(ui: &mut Ui, t: &Strings, item: &Item, action: &mut Option<Action>) {
    let c = colors(ui.ctx());
    Frame::new()
        .fill(c.surface)
        .stroke(Stroke::new(1.0_f32, c.line))
        .corner_radius(12)
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            // Leaves a gutter for the scroll bar.
            ui.set_width(ui.available_width() - 14.0);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 14.0;
                picture(ui, item);
                ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    controls(ui, t, item, action);
                    ui.add_space(8.0);
                    ui.with_layout(Layout::top_down(Align::LEFT), |ui| summary(ui, t, item));
                });
            });
            if item.open {
                details(ui, t, item);
            }
        });
}

fn picture(ui: &mut Ui, item: &Item) {
    let c = colors(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(vec2(THUMBNAIL, THUMBNAIL), Sense::hover());
    if let Some(texture) = &item.thumbnail {
        Image::new(texture).corner_radius(8).paint_at(ui, rect);
    } else {
        ui.painter().rect_filled(rect, 8, c.raised);
        let icon = match item.status {
            Status::Failed(_) => icons::IMAGE_BROKEN,
            _ => icons::IMAGE,
        };
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            icon,
            theme::icon(24.0),
            c.muted,
        );
    }
    let edge = Stroke::new(1.0_f32, c.text.gamma_multiply(0.08));
    ui.painter().rect_stroke(rect, 8, edge, StrokeKind::Inside);
}

/// Laid out from right to left.
fn controls(ui: &mut Ui, t: &Strings, item: &Item, action: &mut Option<Action>) {
    let c = colors(ui.ctx());
    let idle = !matches!(item.status, Status::Cleaning);
    if icon_button(ui, icons::X, t.remove, idle).clicked() {
        *action = Some(Action::Remove(item.id));
    }
    if let Status::Done { output, .. } = &item.status {
        if icon_button(ui, icons::FOLDER_OPEN, t.show_in_folder, true).clicked() {
            show_in_folder(output);
        }
    }
    if !item.findings.is_empty() {
        let (icon, name) = match item.open {
            true => (icons::CARET_UP, t.hide_details),
            false => (icons::CARET_DOWN, t.show_details),
        };
        if icon_button(ui, icon, name, true).clicked() {
            *action = Some(Action::Toggle(item.id));
        }
    }
    ui.add_space(4.0);
    let (icon, text, color) = match &item.status {
        Status::Analyzing => ("", t.analyzing.into(), c.muted),
        Status::Cleaning => ("", t.cleaning.into(), c.muted),
        Status::Ready if item.findings.is_empty() => ("", t.no_traces.into(), c.muted),
        Status::Ready => ("", t.count(t.traces, item.findings.len()), c.trace),
        Status::Done { .. } => (icons::CHECK_CIRCLE, t.clean.into(), c.text),
        Status::Failed(_) => (icons::WARNING_CIRCLE, t.failed.into(), c.danger),
    };
    ui.allocate_ui_with_layout(
        vec2(0.0, 28.0),
        Layout::right_to_left(Align::Center),
        |ui| {
            ui.add(line(
                RichText::new(text).font(theme::semibold(13.5)).color(color),
            ));
            if !icon.is_empty() {
                ui.add(line(
                    RichText::new(icon).font(theme::icon(17.0)).color(color),
                ));
            } else if matches!(item.status, Status::Analyzing | Status::Cleaning) {
                ui.add(Spinner::new().size(14.0).color(c.muted));
            }
        },
    );
}

fn summary(ui: &mut Ui, t: &Strings, item: &Item) {
    let c = colors(ui.ctx());
    ui.spacing_mut().item_spacing = vec2(6.0, 2.0);
    ui.add(Label::new(RichText::new(&item.name).font(theme::semibold(15.0))).truncate());
    if let Status::Failed(error) = &item.status {
        ui.label(
            RichText::new(t.error(error))
                .font(theme::text(13.0))
                .color(c.danger),
        );
        return;
    }
    if !item.format.is_empty() {
        let mut parts = vec![item.format.to_string()];
        if let Some((width, height)) = item.dimensions {
            parts.push(format!("{width} × {height}"));
        }
        parts.push(t.size(item.bytes));
        ui.add(Label::new(muted(c, parts.join(" · "), 13.0)).truncate());
    }
    ui.add_space(5.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
        if let Status::Done { output, notes } = &item.status {
            let name = output.file_name().unwrap_or_default().to_string_lossy();
            chip(ui, icons::ARROW_RIGHT, &name, c.text).on_hover_text(output.display().to_string());
            for note in notes {
                chip(ui, icons::INFO, &t.note(*note), c.muted);
            }
        } else {
            for finding in &item.findings {
                chip(ui, icon_for(finding.kind), t.kind(finding.kind), c.text)
                    .on_hover_text(t.detail(&finding.detail));
            }
        }
    });
}

fn details(ui: &mut Ui, t: &Strings, item: &Item) {
    let c = colors(ui.ctx());
    ui.add_space(8.0);
    let width = ui.available_width();
    let (separator, _) = ui.allocate_exact_size(vec2(width, 1.0), Sense::hover());
    ui.painter().rect_filled(separator, 0, c.line);
    ui.add_space(6.0);
    let removed = matches!(item.status, Status::Done { .. });
    ui.label(muted(
        c,
        if removed {
            t.removed_from_copy
        } else {
            t.found_in_file
        },
        12.5,
    ));
    ui.add_space(2.0);
    for finding in &item.findings {
        ui.horizontal(|ui| {
            let (cell, _) = ui.allocate_exact_size(vec2(190.0, 22.0), Sense::hover());
            let y = cell.center().y;
            let icon = icon_for(finding.kind);
            let painter = ui.painter();
            painter.text(
                pos2(cell.left(), y),
                Align2::LEFT_CENTER,
                icon,
                theme::icon(15.0),
                c.muted,
            );
            painter.text(
                pos2(cell.left() + 24.0, y),
                Align2::LEFT_CENTER,
                t.kind(finding.kind),
                theme::text(13.5),
                c.muted,
            );
            ui.add(
                Label::new(RichText::new(t.detail(&finding.detail)).font(theme::text(13.5)))
                    .truncate(),
            );
        });
    }
}

fn footer(app: &mut App, ui: &mut Ui) {
    let t = app.settings.strings();
    let c = colors(ui.ctx());
    let counts = app.counts();
    if counts.cleaning > 0 {
        let total = (counts.cleaning + counts.done) as f32;
        progress(ui, counts.done as f32 / total);
    }
    ui.horizontal(|ui| {
        ui.set_height(36.0);
        let status = if counts.cleaning > 0 {
            fill(t.cleaning_left, counts.cleaning)
        } else if counts.analyzing > 0 {
            fill(t.analyzing_left, counts.analyzing)
        } else if counts.ready > 0 {
            format!(
                "{} · {}",
                t.count(t.photos, counts.ready),
                t.count(t.traces, counts.traces)
            )
        } else if counts.done > 0 {
            fill(t.saved, t.count(t.photos, counts.done))
        } else {
            t.nothing_to_clean.into()
        };
        ui.label(RichText::new(status).font(theme::semibold(14.0)));

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let finished = counts.ready == 0 && counts.cleaning == 0 && counts.analyzing == 0;
            match app.last_output() {
                Some(output) if finished => {
                    let label = t.open_folder;
                    if button(ui, Look::Primary, icons::FOLDER_OPEN, label, true).clicked() {
                        show_in_folder(output);
                    }
                }
                _ => {
                    let label = fill(t.clean_button, t.count(t.photos, counts.ready));
                    let enabled = counts.ready > 0 && counts.cleaning == 0;
                    if button(ui, Look::Primary, icons::DROP, &label, enabled).clicked() {
                        app.clean_all();
                    }
                    ui.add_space(8.0);
                    switch(ui, &mut app.settings.neutral_names, t.neutral_names)
                        .on_hover_text(t.neutral_names_hint);
                }
            }
        });
    });
    ui.label(muted(c, t.privacy, 12.5));
}

fn progress(ui: &mut Ui, value: f32) {
    let c = colors(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 3.0), Sense::hover());
    let value = ui
        .ctx()
        .animate_value_with_time(ui.scope_id().with("progress"), value, 0.2);
    let done = Rect::from_min_size(rect.min, vec2(rect.width() * value, rect.height()));
    ui.painter().rect_filled(rect, 2, c.raised);
    ui.painter().rect_filled(done, 2, c.primary);
}

fn icon_for(kind: FindingKind) -> &'static str {
    match kind {
        FindingKind::Location => icons::MAP_PIN,
        FindingKind::Device => icons::CAMERA,
        FindingKind::Date => icons::CALENDAR_BLANK,
        FindingKind::Software => icons::WRENCH,
        FindingKind::AiLabel => icons::ROBOT,
        FindingKind::ContentCredentials => icons::CERTIFICATE,
        FindingKind::FacebookId => icons::FACEBOOK_LOGO,
        FindingKind::ColorProfile => icons::PALETTE,
        FindingKind::Comment => icons::CHAT_TEXT,
        FindingKind::Text => icons::FILE_TEXT,
        FindingKind::Thumbnail => icons::IMAGE,
        FindingKind::TrailingData => icons::PAPERCLIP,
        FindingKind::Exif | FindingKind::Xmp | FindingKind::Iptc | FindingKind::Other => icons::TAG,
    }
}

fn muted(c: &Palette, text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).font(theme::text(size)).color(c.muted)
}

fn line(text: RichText) -> Label {
    Label::new(text).wrap_mode(egui::TextWrapMode::Extend)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;
    use eframe::egui::{ColorImage, Context, Event, PointerButton, Pos2, RawInput, TextureOptions};

    const GEAR: Pos2 = pos2(866.0, 32.0);
    const FOOTER: Pos2 = pos2(300.0, 640.0);
    const LANGUAGE: Pos2 = pos2(700.0, 236.0);

    #[test]
    fn the_menu_opens_and_closes_with_the_mouse() {
        let ctx = Context::default();
        theme::install(&ctx);
        let logo = ColorImage::filled([1, 1], egui::Color32::WHITE);
        let logo = ctx.load_texture("logo", logo, TextureOptions::LINEAR);
        let mut app = App::new(&ctx, logo, Settings::load(None));
        let mut time = 0.0;
        let mut frame = |events: Vec<Event>| {
            time += 0.1;
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 660.0))),
                time: Some(time),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| show(&mut app, ui));
            // egui insists on it when nothing is painted.
            output.textures_delta.clear();
            Popup::is_any_open(&ctx)
        };
        let press = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        let mut click = |pos| {
            frame(vec![Event::PointerMoved(pos)]);
            frame(vec![press(pos, true)]);
            frame(vec![press(pos, false)]);
            frame(vec![])
        };

        for _ in 0..3 {
            assert!(click(GEAR), "the gear did not open the menu");
            assert!(!click(GEAR), "the gear did not close the menu");
        }
        assert!(click(GEAR));
        assert!(click(LANGUAGE), "choosing a language closed the menu");
        assert!(!click(FOOTER), "a click outside did not close the menu");
    }
}
