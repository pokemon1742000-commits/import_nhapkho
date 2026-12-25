use std::sync::Arc;

use eframe::egui::{
    self, Color32, CornerRadius, FontId, Frame, Margin, RichText, Stroke, Ui, Vec2,
};

pub const BACKGROUND: Color32 = Color32::from_rgb(246, 248, 251);
pub const CARD: Color32 = Color32::from_rgb(255, 255, 255);
pub const SUCCESS: Color32 = Color32::from_rgb(21, 162, 87);
pub const INK: Color32 = Color32::from_rgb(27, 42, 62);
pub const MUTED: Color32 = Color32::from_rgb(82, 99, 121);
pub const BORDER: Color32 = Color32::from_rgb(221, 229, 238);
pub const ACCENT: Color32 = Color32::from_rgb(25, 91, 196);
pub const ACCENT_DARK: Color32 = Color32::from_rgb(20, 72, 158);
pub const ACCENT_SOFT: Color32 = Color32::from_rgb(232, 240, 253);
pub const BUTTON_SECONDARY: Color32 = Color32::from_rgb(250, 251, 253);
pub const BUTTON_BORDER: Color32 = Color32::from_rgb(209, 220, 233);
pub const TEXTAREA: Color32 = Color32::from_rgb(249, 251, 254);
pub const TABLE_HEAD: Color32 = Color32::from_rgb(242, 246, 251);
pub const GREEN: Color32 = Color32::from_rgb(4, 113, 83);
pub const GREEN_SOFT: Color32 = Color32::from_rgb(224, 247, 239);
pub const AMBER: Color32 = Color32::from_rgb(146, 74, 10);
pub const AMBER_SOFT: Color32 = Color32::from_rgb(255, 244, 218);
pub const RED: Color32 = Color32::from_rgb(179, 40, 45);
pub const RED_SOFT: Color32 = Color32::from_rgb(253, 235, 235);
pub const WHITE: Color32 = Color32::from_rgb(255, 255, 255);

pub fn install(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "SegoeUI".to_owned(),
        Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/SegoeUI.ttf"
        ))),
    );
    fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .insert(0, "SegoeUI".to_owned());
    fonts
        .families
        .entry(egui::FontFamily::Monospace)
        .or_default()
        .push("SegoeUI".to_owned());
    ctx.set_fonts(fonts);

    let mut visuals = egui::Visuals::light();
    visuals.panel_fill = BACKGROUND;
    visuals.window_fill = CARD;
    visuals.extreme_bg_color = TEXTAREA;
    visuals.faint_bg_color = TABLE_HEAD;
    visuals.code_bg_color = TABLE_HEAD;
    visuals.warn_fg_color = AMBER;
    visuals.error_fg_color = RED;

    visuals.widgets.noninteractive.bg_fill = BUTTON_SECONDARY;
    visuals.widgets.noninteractive.weak_bg_fill = TEXTAREA;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BUTTON_BORDER);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, INK);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(10);

    visuals.widgets.inactive.bg_fill = BUTTON_SECONDARY;
    visuals.widgets.inactive.weak_bg_fill = TEXTAREA;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BUTTON_BORDER);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, INK);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(10);

    visuals.widgets.hovered.bg_fill = ACCENT_SOFT;
    visuals.widgets.hovered.weak_bg_fill = ACCENT_SOFT;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, ACCENT_DARK);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(10);

    visuals.widgets.active.bg_fill = ACCENT_SOFT;
    visuals.widgets.active.weak_bg_fill = ACCENT_SOFT;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT_DARK);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, ACCENT_DARK);
    visuals.widgets.active.corner_radius = CornerRadius::same(10);

    visuals.selection.bg_fill = ACCENT;
    visuals.selection.stroke = Stroke::new(1.0_f32, WHITE);
    ctx.set_visuals(visuals);

    ctx.style_mut(|style| {
        style.spacing.item_spacing = Vec2::new(10.0, 10.0);
        style.spacing.button_padding = Vec2::new(16.0, 10.0);
        style.spacing.interact_size = Vec2::new(44.0, 40.0);
        style
            .text_styles
            .insert(egui::TextStyle::Heading, FontId::proportional(28.0));
        style
            .text_styles
            .insert(egui::TextStyle::Body, FontId::proportional(16.0));
        style
            .text_styles
            .insert(egui::TextStyle::Button, FontId::proportional(15.0));
        style
            .text_styles
            .insert(egui::TextStyle::Small, FontId::proportional(13.0));
        style
            .text_styles
            .insert(egui::TextStyle::Monospace, FontId::monospace(13.0));
    });
}

pub fn table_header(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).color(INK).strong().size(13.0));
}

pub fn pill(ui: &mut Ui, text: &str, foreground: Color32, background: Color32) {
    Frame::NONE
        .fill(background)
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(10, 6))
        .show(ui, |ui| {
            ui.label(RichText::new(text).color(foreground).strong().size(12.0));
        });
}

pub fn helper(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).color(MUTED).size(13.0));
}

pub fn success_button(text: impl Into<String>) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text).color(WHITE).strong())
        .fill(SUCCESS)
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(10))
}

pub fn primary_button(text: impl Into<String>) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text).color(WHITE).strong())
        .fill(ACCENT)
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(10))
}
