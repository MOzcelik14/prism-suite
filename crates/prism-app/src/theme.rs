// Copyright (C) 2026 Murat Özçelik <mozcelik14>
// SPDX-License-Identifier: GPL-3.0-only

use egui::{Color32, Rounding, Stroke, Visuals};

// Sharp architectural corner radii
pub const R_NONE: f32 = 0.0;
pub const R_TAG: f32 = 1.0;
pub const R_CONTROL: f32 = 2.0;
pub const R_CARD: f32 = 2.0;
pub const R_WINDOW: f32 = 2.0;

// Neutral obsidian / carbon surface hierarchy
pub const BG_CANVAS: Color32 = Color32::from_rgb(9, 9, 11);
pub const BG_SIDEBAR: Color32 = Color32::from_rgb(13, 13, 16);
pub const BG_SURFACE: Color32 = Color32::from_rgb(17, 17, 21);
pub const BG_SURFACE_ELEVATED: Color32 = Color32::from_rgb(24, 24, 30);
pub const BG_SURFACE_HOVER: Color32 = Color32::from_rgb(34, 34, 42);

// Crisp structural borders
pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(36, 36, 44);
pub const BORDER_STRONG: Color32 = Color32::from_rgb(66, 66, 80);

// High-contrast ink typography
pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(248, 248, 250);
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(168, 168, 180);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(112, 112, 126);

// Bold studio accents
pub const ACCENT_INDIGO: Color32 = Color32::from_rgb(99, 102, 241);
pub const ACCENT_CYAN: Color32 = Color32::from_rgb(34, 211, 238);
pub const ACCENT_EMERALD: Color32 = Color32::from_rgb(16, 185, 129);
pub const ACCENT_VIOLET: Color32 = Color32::from_rgb(168, 85, 247);
pub const ACCENT_AMBER: Color32 = Color32::from_rgb(245, 158, 11);
pub const ACCENT_ORANGE: Color32 = Color32::from_rgb(255, 138, 36);
pub const ACCENT_RED: Color32 = Color32::from_rgb(239, 68, 68);

/// Configures egui visuals and spacing with a sharp, bold, high-contrast obsidian theme.
pub fn configure_dark_theme(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();

    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(14.0, 7.0);
    style.spacing.window_margin = egui::Margin::same(20.0);
    style.spacing.scroll.bar_width = 5.0;
    style.spacing.scroll.bar_inner_margin = 2.0;

    let mut visuals = Visuals::dark();

    visuals.panel_fill = BG_CANVAS;
    visuals.window_fill = BG_SIDEBAR;
    visuals.extreme_bg_color = Color32::from_rgb(6, 6, 8);
    visuals.faint_bg_color = BG_SURFACE;

    visuals.window_stroke = Stroke::new(1.0_f32, BORDER_STRONG);
    visuals.window_rounding = Rounding::same(R_WINDOW);
    visuals.window_shadow = egui::epaint::Shadow {
        offset: egui::vec2(0.0, 12.0),
        blur: 28.0,
        spread: 0.0,
        color: Color32::from_black_alpha(160),
    };

    visuals.selection.bg_fill = ACCENT_INDIGO.linear_multiply(0.38);
    visuals.selection.stroke = Stroke::new(1.0_f32, ACCENT_INDIGO);

    visuals.widgets.noninteractive.bg_fill = BG_SURFACE;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.noninteractive.rounding = Rounding::same(R_CARD);

    visuals.widgets.inactive.bg_fill = BG_SURFACE_ELEVATED;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.inactive.rounding = Rounding::same(R_CONTROL);

    visuals.widgets.hovered.bg_fill = BG_SURFACE_HOVER;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, BORDER_STRONG);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    visuals.widgets.hovered.rounding = Rounding::same(R_CONTROL);

    visuals.widgets.active.bg_fill = ACCENT_INDIGO;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT_INDIGO);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    visuals.widgets.active.rounding = Rounding::same(R_CONTROL);

    style.visuals = visuals;
    ctx.set_style(style);
}
