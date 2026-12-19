//! The look of the app: fonts, colours, spacing and the few small custom
//! widgets (tiles, pills, keycaps) built on top of them.

use egui::{
    Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Response,
    RichText, Sense, Stroke, TextStyle, Ui, Vec2,
};
use std::sync::Arc;

use crate::config::Theme;

#[derive(Clone, Copy)]
pub struct Palette {
    pub background: Color32,
    pub surface: Color32,
    pub input: Color32,
    pub control: Color32,
    pub control_hover: Color32,
    pub control_active: Color32,
    pub border: Color32,
    pub text: Color32,
    pub text_strong: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub good: Color32,
    pub good_soft: Color32,
    pub warn: Color32,
    pub attention: Color32,
    pub bad: Color32,
}

const DARK: Palette = Palette {
    background: Color32::from_rgb(0x13, 0x16, 0x1b),
    surface: Color32::from_rgb(0x1b, 0x1f, 0x27),
    input: Color32::from_rgb(0x0e, 0x10, 0x14),
    control: Color32::from_rgb(0x27, 0x2c, 0x37),
    control_hover: Color32::from_rgb(0x31, 0x38, 0x46),
    control_active: Color32::from_rgb(0x3b, 0x44, 0x55),
    border: Color32::from_rgb(0x2e, 0x34, 0x40),
    text: Color32::from_rgb(0xdd, 0xe1, 0xe8),
    text_strong: Color32::from_rgb(0xf4, 0xf6, 0xf9),
    text_muted: Color32::from_rgb(0x8a, 0x92, 0xa2),
    accent: Color32::from_rgb(0x5b, 0xb0, 0xe8),
    good: Color32::from_rgb(0x62, 0xc9, 0x8c),
    good_soft: Color32::from_rgb(0x9a, 0xd9, 0xb2),
    warn: Color32::from_rgb(0xe6, 0xb4, 0x50),
    attention: Color32::from_rgb(0xef, 0x8f, 0x4f),
    bad: Color32::from_rgb(0xe8, 0x6c, 0x64),
};

const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

impl Theme {
    pub fn palette(self) -> Palette {
        match self {
            Self::Dark => DARK,
            Self::Ocean => Palette {
                background: rgb(0x0c1b2a),
                surface: rgb(0x12283b),
                input: rgb(0x08131f),
                control: rgb(0x1c3b50),
                control_hover: rgb(0x254d65),
                control_active: rgb(0x30607c),
                border: rgb(0x34566b),
                text: rgb(0xd7e9f1),
                text_strong: rgb(0xf0faff),
                text_muted: rgb(0x94b4c6),
                accent: rgb(0x56d4e5),
                ..DARK
            },
            Self::Forest => Palette {
                background: rgb(0x121e19),
                surface: rgb(0x1b2b23),
                input: rgb(0x0b1510),
                control: rgb(0x293e31),
                control_hover: rgb(0x34503e),
                control_active: rgb(0x40624c),
                border: rgb(0x3d5948),
                text: rgb(0xdce9df),
                text_strong: rgb(0xf2faf3),
                text_muted: rgb(0x9bb6a1),
                accent: rgb(0x83d49b),
                ..DARK
            },
            Self::Amber => Palette {
                background: rgb(0x211a12),
                surface: rgb(0x2d2419),
                input: rgb(0x171109),
                control: rgb(0x403222),
                control_hover: rgb(0x51402a),
                control_active: rgb(0x634f33),
                border: rgb(0x59462e),
                text: rgb(0xeee2cc),
                text_strong: rgb(0xfff5e3),
                text_muted: rgb(0xbda98a),
                accent: rgb(0xe9b75e),
                ..DARK
            },
            Self::Violet => Palette {
                background: rgb(0x1b1629),
                surface: rgb(0x261f38),
                input: rgb(0x120e1d),
                control: rgb(0x362b4c),
                control_hover: rgb(0x463861),
                control_active: rgb(0x564575),
                border: rgb(0x514367),
                text: rgb(0xe8dff4),
                text_strong: rgb(0xfaf3ff),
                text_muted: rgb(0xb0a0c6),
                accent: rgb(0xc0a0fa),
                ..DARK
            },
            Self::Paper => Palette {
                background: rgb(0xf3f0e8),
                surface: rgb(0xfffdf7),
                input: rgb(0xe9e5db),
                control: rgb(0xe3dfd5),
                control_hover: rgb(0xd5d0c4),
                control_active: rgb(0xc9c3b5),
                border: rgb(0xb9b2a4),
                text: rgb(0x343a40),
                text_strong: rgb(0x1c252c),
                text_muted: rgb(0x62686d),
                accent: rgb(0x17658c),
                good: rgb(0x247345),
                good_soft: rgb(0x38764f),
                warn: rgb(0x865b09),
                attention: rgb(0xa14714),
                bad: rgb(0xb32d32),
            },
        }
    }
}

pub fn palette(ctx: &egui::Context) -> Palette {
    ctx.data(|data| data.get_temp::<Theme>(egui::Id::new("app_theme")))
        .unwrap_or_default()
        .palette()
}

/// Apply a selected palette once per change.
pub fn apply(ctx: &egui::Context, theme: Theme) {
    let id = egui::Id::new("app_theme");
    if ctx.data(|data| data.get_temp::<Theme>(id)) == Some(theme) {
        return;
    }
    ctx.data_mut(|data| data.insert_temp(id, theme));
    ctx.set_theme(if theme == Theme::Paper {
        egui::Theme::Light
    } else {
        egui::Theme::Dark
    });
    ctx.all_styles_mut(|style| apply_style(style, theme.palette(), theme != Theme::Paper));
    ctx.request_repaint();
}

const SEMIBOLD: &str = "semibold";

/// Family for headings and large numbers
pub fn semibold() -> FontFamily {
    FontFamily::Name(SEMIBOLD.into())
}

/// Install fonts and the default theme. Call once at startup.
pub fn install(ctx: &egui::Context) {
    install_fonts(ctx);
    apply(ctx, Theme::default());
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let mut add = |name: &str, bytes: &'static [u8]| {
        fonts
            .font_data
            .insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    };
    add(
        "inter",
        include_bytes!("../../assets/fonts/Inter-Regular.ttf"),
    );
    add(
        "inter-semibold",
        include_bytes!("../../assets/fonts/Inter-SemiBold.ttf"),
    );
    add(
        "jetbrains-mono",
        include_bytes!("../../assets/fonts/JetBrainsMono-Medium-SlashedZero.ttf"),
    );

    // The built-in fonts stay behind ours as fallbacks for symbols
    let proportional = fonts.families.entry(FontFamily::Proportional).or_default();
    proportional.insert(0, "inter".to_owned());
    let mut semibold_fonts = proportional.clone();
    semibold_fonts.insert(0, "inter-semibold".to_owned());
    fonts.families.insert(semibold(), semibold_fonts);
    fonts
        .families
        .entry(FontFamily::Monospace)
        .or_default()
        .insert(0, "jetbrains-mono".to_owned());

    ctx.set_fonts(fonts);
}

fn apply_style(style: &mut egui::Style, p: Palette, dark: bool) {
    let radius = CornerRadius::same(6);

    let spacing = &mut style.spacing;
    spacing.item_spacing = Vec2::new(8.0, 6.0);
    spacing.button_padding = Vec2::new(10.0, 5.0);
    spacing.window_margin = Margin::same(12);
    spacing.menu_margin = Margin::same(6);
    spacing.interact_size.y = 24.0;

    let visuals = &mut style.visuals;
    visuals.dark_mode = dark;
    visuals.panel_fill = p.background;
    visuals.window_fill = p.surface;
    visuals.window_stroke = Stroke::new(1.0_f32, p.border);
    visuals.window_corner_radius = CornerRadius::same(10);
    visuals.menu_corner_radius = CornerRadius::same(8);
    visuals.extreme_bg_color = p.input;
    visuals.faint_bg_color = p.surface;
    visuals.code_bg_color = p.surface;
    visuals.hyperlink_color = p.accent;
    visuals.warn_fg_color = p.warn;
    visuals.error_fg_color = p.bad;
    visuals.weak_text_color = Some(p.text_muted);
    visuals.selection.bg_fill = p.accent.gamma_multiply(0.35);
    visuals.selection.stroke = Stroke::new(1.5_f32, p.accent);
    visuals.slider_trailing_fill = true;

    let widgets = &mut visuals.widgets;

    widgets.noninteractive.bg_fill = p.background;
    widgets.noninteractive.weak_bg_fill = p.background;
    widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border);
    widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text);
    widgets.noninteractive.corner_radius = radius;

    widgets.inactive.bg_fill = p.control;
    widgets.inactive.weak_bg_fill = p.control;
    widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border);
    widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text);
    widgets.inactive.corner_radius = radius;

    widgets.hovered.bg_fill = p.control_hover;
    widgets.hovered.weak_bg_fill = p.control_hover;
    widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.accent.gamma_multiply(0.6));
    widgets.hovered.fg_stroke = Stroke::new(1.5_f32, p.text_strong);
    widgets.hovered.corner_radius = radius;
    widgets.hovered.expansion = 0.0;

    widgets.active.bg_fill = p.control_active;
    widgets.active.weak_bg_fill = p.control_active;
    widgets.active.bg_stroke = Stroke::new(1.0_f32, p.accent);
    widgets.active.fg_stroke = Stroke::new(1.5_f32, p.text_strong);
    widgets.active.corner_radius = radius;
    widgets.active.expansion = 0.0;

    widgets.open.bg_fill = p.control_hover;
    widgets.open.weak_bg_fill = p.control_hover;
    widgets.open.bg_stroke = Stroke::new(1.0_f32, p.border);
    widgets.open.fg_stroke = Stroke::new(1.0_f32, p.text_strong);
    widgets.open.corner_radius = radius;
}

/// Scale every text style from the user's font size setting
pub fn apply_font_size(ctx: &egui::Context, size: f32) {
    ctx.all_styles_mut(|style| {
        style.text_styles = [
            (TextStyle::Small, FontId::proportional(size * 0.8)),
            (TextStyle::Body, FontId::proportional(size)),
            (TextStyle::Button, FontId::proportional(size)),
            (TextStyle::Monospace, FontId::monospace(size)),
            (TextStyle::Heading, FontId::new(size * 1.35, semibold())),
        ]
        .into();
    });
}

/// Small upper-case caption, as used above tiles and fields
pub fn caption(ui: &Ui, text: &str, font_size: f32) -> RichText {
    let p = palette(ui.ctx());
    RichText::new(text.to_uppercase())
        .size(font_size * 0.72)
        .color(p.text_muted)
}

/// A rounded panel that groups related content
pub fn card(ui: &Ui) -> egui::Frame {
    let p = palette(ui.ctx());
    egui::Frame::new()
        .fill(p.surface)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(12, 10))
}

/// A card showing one number under a caption. Fills the available width.
pub fn stat_tile(ui: &mut Ui, label: &str, value: &str, font_size: f32) {
    let p = palette(ui.ctx());
    egui::Frame::new()
        .fill(p.surface)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(caption(ui, label, font_size));
            ui.label(
                RichText::new(value)
                    .font(FontId::new(font_size * 1.6, semibold()))
                    .color(p.text_strong),
            );
        });
}

/// A rounded badge: a dot and a short message in one colour
pub fn pill(ui: &mut Ui, text: &str, color: Color32) {
    egui::Frame::new()
        .fill(color.gamma_multiply(0.14))
        .corner_radius(CornerRadius::same(255))
        .inner_margin(Margin::symmetric(10, 4))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.horizontal(|ui| {
                let dot = |ui: &mut Ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                    ui.painter().circle_filled(rect.center(), 3.5, color);
                };
                let label = |ui: &mut Ui| {
                    ui.label(RichText::new(text).color(color));
                };
                // Keep the dot on the left whichever way the parent lays out
                if ui.layout().prefer_right_to_left() {
                    label(ui);
                    dot(ui);
                } else {
                    dot(ui);
                    label(ui);
                }
            });
        });
}

/// A key drawn as a keycap with what it does beside it. Both are clickable.
/// Meant for a wrapping row: `gap` is the space left after the pair.
pub fn keycap(ui: &mut Ui, key: &str, action: &str, font_size: f32, gap: f32) -> Response {
    let p = palette(ui.ctx());
    let spacing = ui.spacing().item_spacing.x;
    let cap = ui
        .scope(|ui| {
            ui.spacing_mut().button_padding = Vec2::new(6.0, 3.0);
            ui.add(
                egui::Button::new(
                    RichText::new(key)
                        .monospace()
                        .size(font_size * 0.82)
                        .color(p.text_strong),
                )
                .corner_radius(CornerRadius::same(5))
                .min_size(Vec2::new(font_size * 1.7, 0.0)),
            )
        })
        .inner;
    let label = ui.add(
        egui::Label::new(RichText::new(action).color(p.text_muted))
            .selectable(false)
            .sense(Sense::click()),
    );
    ui.add_space((gap - spacing).max(0.0));
    cap | label
}

/// A tick or a cross, drawn so it does not depend on any font
pub fn mark(ui: &mut Ui, ok: bool, font_size: f32) {
    let p = palette(ui.ctx());
    let size = font_size * 0.85;
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let r = rect.shrink(size * 0.12);
    let painter = ui.painter();
    if ok {
        let stroke = Stroke::new(2.0_f32, p.good);
        let mid = egui::pos2(r.left() + r.width() * 0.38, r.bottom() - r.height() * 0.1);
        painter.line_segment(
            [egui::pos2(r.left(), r.top() + r.height() * 0.55), mid],
            stroke,
        );
        painter.line_segment(
            [mid, egui::pos2(r.right(), r.top() + r.height() * 0.1)],
            stroke,
        );
    } else {
        let stroke = Stroke::new(2.0_f32, p.bad);
        painter.line_segment([r.left_top(), r.right_bottom()], stroke);
        painter.line_segment([r.right_top(), r.left_bottom()], stroke);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn themes_round_trip_and_old_settings_keep_original_theme() {
        use crate::config::AppSettings;
        let mut settings = AppSettings::default();
        for theme in Theme::ALL {
            settings.user.theme = theme;
            let saved = toml::to_string(&settings).unwrap();
            let loaded: AppSettings = toml::from_str(&saved).unwrap();
            assert_eq!(loaded.user.theme, theme);
        }
        let mut old = toml::Value::try_from(&settings).unwrap();
        old["user"].as_table_mut().unwrap().remove("theme");
        let loaded: AppSettings = old.try_into().unwrap();
        assert_eq!(loaded.user.theme, Theme::Dark);
    }

    #[test]
    fn switching_themes_updates_widgets_and_custom_panels() {
        let ctx = egui::Context::default();
        install(&ctx);
        apply_font_size(&ctx, 20.0);
        for theme in Theme::ALL.into_iter().chain([Theme::Dark]) {
            apply(&ctx, theme);
            let _ = ctx.run(egui::RawInput::default(), |ctx| {
                let expected = theme.palette();
                assert_eq!(ctx.style().visuals.dark_mode, theme != Theme::Paper);
                assert_eq!(ctx.style().visuals.panel_fill, expected.background);
                assert_eq!(palette(ctx).text_strong, expected.text_strong);
                assert_eq!(ctx.style().text_styles[&TextStyle::Body].size, 20.0);
                egui::CentralPanel::default().show(ctx, |ui| {
                    assert_eq!(card(ui).fill, expected.surface);
                    stat_tile(ui, "QSOs", "12", 20.0);
                    mark(ui, true, 20.0);
                    mark(ui, false, 20.0);
                });
            });
        }
    }
}
