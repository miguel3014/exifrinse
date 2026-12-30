//! Small controls painted by hand so that they share one look.

use eframe::egui::{
    self, pos2, vec2, Align2, Color32, FontId, Rect, Response, Sense, Shape, Stroke, StrokeKind,
    Ui, WidgetInfo, WidgetType,
};

use crate::theme::{self, colors, Palette};

#[derive(Clone, Copy, PartialEq)]
pub enum Look {
    Primary,
    Secondary,
    Ghost,
}

pub fn button(ui: &mut Ui, look: Look, icon: &str, label: &str, enabled: bool) -> Response {
    let c = colors(ui.ctx());
    let font = theme::semibold(14.0);
    let text_width = width(ui, label, &font);
    let size = vec2(14.0 + 17.0 + 8.0 + text_width + 16.0, 36.0);
    let (rect, response) = ui.allocate_exact_size(size, sense(enabled));
    describe(&response, enabled, label);

    let (fill, color) = paint(c, look, &response, enabled);
    let painter = ui.painter();
    painter.rect_filled(rect, 9, fill);
    if look == Look::Secondary {
        let line = Stroke::new(1.0_f32, c.line_strong.gamma_multiply(0.6));
        painter.rect_stroke(rect, 9, line, StrokeKind::Inside);
    }
    let y = rect.center().y;
    let left = rect.left() + 14.0;
    painter.text(
        pos2(left, y),
        Align2::LEFT_CENTER,
        icon,
        theme::icon(17.0),
        color,
    );
    painter.text(
        pos2(left + 25.0, y),
        Align2::LEFT_CENTER,
        label,
        font,
        color,
    );
    focus_ring(ui, &response, rect, 9);
    response
}

pub fn icon_button(ui: &mut Ui, icon: &str, name: &str, enabled: bool) -> Response {
    let c = colors(ui.ctx());
    let (rect, response) = ui.allocate_exact_size(vec2(28.0, 28.0), sense(enabled));
    describe(&response, enabled, name);
    let (fill, color) = paint(c, Look::Ghost, &response, enabled);
    ui.painter().rect_filled(rect, 7, fill);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        icon,
        theme::icon(16.0),
        color,
    );
    focus_ring(ui, &response, rect, 7);
    response.on_hover_text(name)
}

pub fn switch(ui: &mut Ui, on: &mut bool, label: &str) -> Response {
    let c = colors(ui.ctx());
    let font = theme::text(13.5);
    let size = vec2(34.0 + 9.0 + width(ui, label, &font), 24.0);
    let (rect, mut response) = ui.allocate_exact_size(size, Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let state = *on;
    response.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, true, state, label));

    let t = ui.ctx().animate_bool_responsive(response.id, state);
    let track = Rect::from_center_size(pos2(rect.left() + 17.0, rect.center().y), vec2(34.0, 20.0));
    let fill = c.raised_hover.lerp_to_gamma(c.primary, t);
    let knob = c.muted.lerp_to_gamma(c.on_primary, t);
    let x = egui::lerp(track.left() + 10.0..=track.right() - 10.0, t);
    let painter = ui.painter();
    painter.rect_filled(track, 10, fill);
    painter.circle_filled(pos2(x, track.center().y), 7.0, knob);
    painter.text(
        pos2(track.right() + 9.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        font,
        c.text,
    );
    focus_ring(ui, &response, track, 10);
    response
}

/// A short label with an icon. It wraps like a word inside `horizontal_wrapped`.
pub fn chip(ui: &mut Ui, icon: &str, label: &str, color: Color32) -> Response {
    let c = colors(ui.ctx());
    let font = theme::text(12.5);
    let size = vec2(8.0 + 14.0 + 5.0 + width(ui, label, &font) + 9.0, 24.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, label));
    let painter = ui.painter();
    painter.rect_filled(rect, 6, c.raised);
    let y = rect.center().y;
    let left = rect.left() + 8.0;
    painter.text(
        pos2(left, y),
        Align2::LEFT_CENTER,
        icon,
        theme::icon(14.0),
        color,
    );
    painter.text(
        pos2(left + 19.0, y),
        Align2::LEFT_CENTER,
        label,
        font,
        color,
    );
    response
}

pub fn dashed_frame(ui: &Ui, rect: Rect, radius: f32, color: Color32) {
    let corners = [
        (rect.right_top() + vec2(-radius, radius), -90.0_f32),
        (rect.right_bottom() + vec2(-radius, -radius), 0.0),
        (rect.left_bottom() + vec2(radius, -radius), 90.0),
        (rect.left_top() + vec2(radius, radius), 180.0),
    ];
    let mut path = Vec::new();
    for (center, start) in corners {
        for step in 0..=8 {
            let angle = (start + step as f32 * 90.0 / 8.0).to_radians();
            path.push(center + radius * vec2(angle.cos(), angle.sin()));
        }
    }
    path.push(path[0]);
    let stroke = Stroke::new(1.5_f32, color);
    ui.painter()
        .extend(Shape::dashed_line(&path, stroke, 7.0, 6.0));
}

fn width(ui: &Ui, text: &str, font: &FontId) -> f32 {
    ui.painter()
        .layout_no_wrap(text.into(), font.clone(), Color32::PLACEHOLDER)
        .size()
        .x
}

fn sense(enabled: bool) -> Sense {
    if enabled {
        Sense::click()
    } else {
        Sense::hover()
    }
}

fn describe(response: &Response, enabled: bool, name: &str) {
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, name));
}

fn paint(c: &Palette, look: Look, response: &Response, enabled: bool) -> (Color32, Color32) {
    if !enabled {
        let fill = match look {
            Look::Ghost => Color32::TRANSPARENT,
            _ => c.raised,
        };
        return (fill, c.muted.gamma_multiply(0.6));
    }
    let active = response.hovered() && !response.is_pointer_button_down_on();
    match look {
        Look::Primary if active => (c.primary_hover, c.on_primary),
        Look::Primary => (c.primary, c.on_primary),
        Look::Secondary if active => (c.raised_hover, c.text),
        Look::Secondary => (c.raised, c.text),
        Look::Ghost if active => (c.raised, c.text),
        Look::Ghost => (Color32::TRANSPARENT, c.muted),
    }
}

fn focus_ring(ui: &Ui, response: &Response, rect: Rect, radius: u8) {
    let c = colors(ui.ctx());
    if response.has_focus() {
        let stroke = Stroke::new(2.0_f32, c.trace);
        ui.painter()
            .rect_stroke(rect.expand(3.0), radius + 3, stroke, StrokeKind::Inside);
    }
}

/// One line of a menu where a single option is active.
pub fn option(ui: &mut Ui, label: &str, selected: bool) -> Response {
    let c = colors(ui.ctx());
    let size = vec2(ui.available_width(), 30.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| WidgetInfo::selected(WidgetType::RadioButton, true, selected, label));
    let painter = ui.painter();
    if response.hovered() {
        painter.rect_filled(rect, 7, c.raised);
    }
    let y = rect.center().y;
    let left = rect.left() + 10.0;
    let color = if selected { c.text } else { c.muted };
    painter.text(
        pos2(left, y),
        Align2::LEFT_CENTER,
        label,
        theme::text(13.5),
        color,
    );
    if selected {
        let right = pos2(rect.right() - 10.0, y);
        let check = egui_phosphor::regular::CHECK;
        painter.text(
            right,
            Align2::RIGHT_CENTER,
            check,
            theme::icon(15.0),
            c.text,
        );
    }
    focus_ring(ui, &response, rect.shrink(3.0), 5);
    response
}

/// A few exclusive options side by side. Returns the one that was clicked.
pub fn segments<T: Copy + PartialEq>(ui: &mut Ui, options: &[(T, &str)], selected: T) -> Option<T> {
    let c = colors(ui.ctx());
    let (track, _) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::hover());
    ui.painter().rect_filled(track, 9, c.raised);
    let mut clicked = None;
    let width = track.width() / options.len() as f32;
    for (i, (value, label)) in options.iter().enumerate() {
        let min = pos2(track.left() + width * i as f32, track.top());
        let rect = Rect::from_min_size(min, vec2(width, track.height())).shrink(3.0);
        let response = ui.interact(rect, ui.id().with(("segment", i)), Sense::click());
        let active = *value == selected;
        response
            .widget_info(|| WidgetInfo::selected(WidgetType::RadioButton, true, active, *label));
        if active {
            ui.painter().rect_filled(rect, 7, c.surface);
            let line = Stroke::new(1.0_f32, c.line_strong.gamma_multiply(0.6));
            ui.painter().rect_stroke(rect, 7, line, StrokeKind::Inside);
        }
        let color = if active || response.hovered() {
            c.text
        } else {
            c.muted
        };
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            label,
            theme::text(13.0),
            color,
        );
        focus_ring(ui, &response, rect.shrink(3.0), 5);
        if response.clicked() {
            clicked = Some(*value);
        }
    }
    clicked
}
