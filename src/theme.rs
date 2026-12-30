//! Colours and fonts. Neutral greys on purpose: a tinted frame changes how photos look.

use std::sync::Arc;

use eframe::egui::{
    self, Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, FontTweak,
    Stroke, SystemTheme, Theme, ThemePreference, ViewportCommand,
};

pub struct Palette {
    pub background: Color32,
    pub surface: Color32,
    pub raised: Color32,
    pub raised_hover: Color32,
    pub line: Color32,
    pub line_strong: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub primary: Color32,
    pub primary_hover: Color32,
    pub on_primary: Color32,
    /// Only used to say that a photo carries metadata.
    pub trace: Color32,
    pub danger: Color32,
}

const DARK: Palette = Palette {
    background: Color32::from_rgb(16, 16, 18),
    surface: Color32::from_rgb(26, 26, 29),
    raised: Color32::from_rgb(39, 39, 43),
    raised_hover: Color32::from_rgb(51, 51, 56),
    line: Color32::from_rgb(43, 43, 47),
    line_strong: Color32::from_rgb(80, 80, 87),
    text: Color32::from_rgb(237, 239, 241),
    muted: Color32::from_rgb(161, 161, 170),
    primary: Color32::from_rgb(242, 243, 245),
    primary_hover: Color32::WHITE,
    on_primary: Color32::from_rgb(20, 22, 24),
    trace: Color32::from_rgb(240, 179, 90),
    danger: Color32::from_rgb(242, 122, 125),
};

const LIGHT: Palette = Palette {
    background: Color32::from_rgb(243, 243, 245),
    surface: Color32::WHITE,
    raised: Color32::from_rgb(237, 237, 240),
    raised_hover: Color32::from_rgb(224, 224, 229),
    line: Color32::from_rgb(224, 224, 228),
    line_strong: Color32::from_rgb(172, 172, 180),
    text: Color32::from_rgb(24, 24, 27),
    muted: Color32::from_rgb(95, 95, 104),
    primary: Color32::from_rgb(24, 24, 27),
    primary_hover: Color32::from_rgb(58, 58, 64),
    on_primary: Color32::WHITE,
    trace: Color32::from_rgb(146, 84, 0),
    danger: Color32::from_rgb(190, 40, 48),
};

pub fn colors(ctx: &Context) -> &'static Palette {
    of(ctx.theme())
}

fn of(theme: Theme) -> &'static Palette {
    match theme {
        Theme::Dark => &DARK,
        Theme::Light => &LIGHT,
    }
}

pub fn text(size: f32) -> FontId {
    FontId::proportional(size)
}

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}

pub fn icon(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("icons".into()))
}

pub fn install(ctx: &Context) {
    ctx.set_fonts(fonts());
    for theme in [Theme::Dark, Theme::Light] {
        let c = of(theme);
        ctx.style_mut_of(theme, |style| {
            style.spacing.item_spacing = egui::vec2(8.0, 6.0);
            style.interaction.selectable_labels = false;
            let v = &mut style.visuals;
            v.override_text_color = Some(c.text);
            v.panel_fill = c.background;
            v.window_fill = c.surface;
            v.window_stroke = Stroke::new(1.0_f32, c.line_strong.gamma_multiply(0.6));
            v.menu_corner_radius = CornerRadius::same(10);
            v.extreme_bg_color = c.background;
        });
    }
}

/// Changes the window contents and its title bar.
pub fn choose(ctx: &Context, preference: ThemePreference) {
    ctx.set_theme(preference);
    ctx.send_viewport_cmd(ViewportCommand::SetTheme(match preference {
        ThemePreference::System => SystemTheme::SystemDefault,
        ThemePreference::Light => SystemTheme::Light,
        ThemePreference::Dark => SystemTheme::Dark,
    }));
}

/// Uses the Windows interface font; egui's own font covers any other system.
fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let windows = std::env::var("WINDIR").unwrap_or_else(|_| "C:/Windows".into());
    let mut load = |name: &str, file: &str| {
        let Ok(bytes) = std::fs::read(format!("{windows}/Fonts/{file}")) else {
            return false;
        };
        // Segoe UI sits a little low next to the icons.
        let tweak = FontTweak {
            y_offset_factor: -0.1,
            ..Default::default()
        };
        let data = FontData::from_owned(bytes).tweak(tweak);
        fonts.font_data.insert(name.into(), Arc::new(data));
        true
    };
    let has_regular = load("segoe", "segoeui.ttf");
    let has_semibold = load("segoe-semibold", "seguisb.ttf");

    let proportional = fonts.families.entry(FontFamily::Proportional).or_default();
    if has_regular {
        proportional.insert(0, "segoe".into());
    }
    let mut semibold = proportional.clone();
    if has_semibold {
        semibold.insert(0, "segoe-semibold".into());
    }
    fonts
        .families
        .insert(FontFamily::Name("semibold".into()), semibold);

    // Icons are drawn on their own, so they do not need the shift that aligns them with text.
    let icons = egui_phosphor::Variant::Regular
        .font_data()
        .tweak(FontTweak::default());
    fonts.font_data.insert("phosphor".into(), Arc::new(icons));
    fonts
        .families
        .insert(FontFamily::Name("icons".into()), vec!["phosphor".into()]);
    fonts
}
