// Copyright (C) 2026 Murat Özçelik <mozcelik14>
// SPDX-License-Identifier: GPL-3.0-only

use std::path::PathBuf;

use chrono::{DateTime, Local, Utc};
use egui::{vec2, Align, Button, Color32, Layout, RichText, Rounding, Stroke, Ui};
use prism_core::catalog::AppId;
use prism_core::state::AppInstallState;

use crate::app::PrismApp;
use crate::theme::{
    ACCENT_INDIGO, ACCENT_RED, BG_SURFACE, BG_SURFACE_ELEVATED, BORDER_STRONG, BORDER_SUBTLE,
    R_CARD, R_CONTROL, R_TAG, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};

fn format_timestamp(unix_secs: u64) -> String {
    if unix_secs == 0 {
        return String::new();
    }
    let dt = DateTime::<Utc>::from_timestamp(unix_secs as i64, 0).map(|u| u.with_timezone(&Local));
    match dt {
        Some(local) => local.format("%Y-%m-%d %H:%M").to_string(),
        None => String::new(),
    }
}

/// Renders the Recent Projects Hub tab showing recently opened suite projects.
pub fn render_recent_projects_view(app: &mut PrismApp, ui: &mut Ui) {
    let total_width = ui.available_width();
    let max_content_width = 1040.0_f32;
    let content_width = (total_width - 40.0).min(max_content_width).max(320.0);
    let side_pad = ((total_width - content_width) * 0.5).max(20.0);

    ui.add_space(16.0);

    ui.horizontal(|ui| {
        ui.add_space(side_pad);
        ui.vertical(|ui| {
            ui.set_width(content_width);

            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(app.i18n.text("nav-recent-projects"))
                            .size(26.0)
                            .strong()
                            .color(TEXT_PRIMARY),
                    );
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new(app.i18n.text("recent-subtitle"))
                            .size(12.5)
                            .color(TEXT_MUTED),
                    );
                });

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if !app.shared_prefs.recent_projects.is_empty()
                        && ui
                            .add(
                                Button::new(
                                    RichText::new(app.i18n.text("recent-clear-all"))
                                        .size(12.0)
                                        .strong()
                                        .color(TEXT_SECONDARY),
                                )
                                .fill(BG_SURFACE_ELEVATED)
                                .stroke(Stroke::new(1.0_f32, BORDER_STRONG))
                                .rounding(Rounding::same(R_CONTROL))
                                .min_size(vec2(114.0, 34.0)),
                            )
                            .clicked()
                    {
                        app.clear_recent_projects();
                    }
                });
            });

            ui.add_space(16.0);
            ui.separator();
            ui.add_space(20.0);

            let projects = app.shared_prefs.recent_projects.clone();
            if projects.is_empty() {
                egui::Frame::none()
                    .fill(BG_SURFACE)
                    .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                    .rounding(Rounding::same(R_CARD))
                    .inner_margin(egui::Margin::same(36.0))
                    .show(ui, |ui| {
                        ui.set_width(content_width - 72.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new(app.i18n.text("recent-empty-title"))
                                    .size(16.0)
                                    .strong()
                                    .color(TEXT_PRIMARY),
                            );
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(app.i18n.text("recent-empty-desc"))
                                    .size(12.5)
                                    .color(TEXT_MUTED),
                            );
                        });
                    });
                return;
            }

            let mut open_action: Option<(AppId, PathBuf)> = None;
            let mut remove_action: Option<(AppId, PathBuf)> = None;

            for project in &projects {
                let entry = app.catalog.get(project.app_id);
                let app_name = entry
                    .map(|e| e.display_name.as_str())
                    .unwrap_or(project.app_id.as_str());
                let accent = entry
                    .map(|e| {
                        Color32::from_rgb(e.accent_color.0, e.accent_color.1, e.accent_color.2)
                    })
                    .unwrap_or(ACCENT_INDIGO);

                let is_installed = matches!(
                    app.states.get(&project.app_id),
                    Some(
                        AppInstallState::Installed { .. }
                            | AppInstallState::UpdateAvailable { .. }
                            | AppInstallState::Running
                    )
                );
                let file_exists = project.path.exists();

                egui::Frame::none()
                    .fill(BG_SURFACE)
                    .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                    .rounding(Rounding::same(R_CARD))
                    .inner_margin(egui::Margin::symmetric(18.0, 14.0))
                    .show(ui, |ui| {
                        ui.set_width(content_width - 36.0);
                        ui.horizontal(|ui| {
                            // Sharp App Tag
                            egui::Frame::none()
                                .fill(Color32::from_rgba_unmultiplied(
                                    accent.r(),
                                    accent.g(),
                                    accent.b(),
                                    32,
                                ))
                                .stroke(Stroke::new(1.0_f32, accent))
                                .rounding(Rounding::same(R_TAG))
                                .inner_margin(egui::Margin::symmetric(10.0, 4.0))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new(app_name)
                                            .size(11.5)
                                            .strong()
                                            .monospace()
                                            .color(accent),
                                    );
                                });

                            ui.add_space(12.0);

                            ui.vertical(|ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(&project.name)
                                            .size(14.5)
                                            .strong()
                                            .color(TEXT_PRIMARY),
                                    );
                                    let ts = format_timestamp(project.last_opened_unix);
                                    if !ts.is_empty() {
                                        ui.add_space(8.0);
                                        ui.label(
                                            RichText::new(ts)
                                                .size(11.0)
                                                .monospace()
                                                .color(TEXT_MUTED),
                                        );
                                    }
                                });

                                ui.label(
                                    RichText::new(project.path.display().to_string())
                                        .size(11.5)
                                        .monospace()
                                        .color(TEXT_SECONDARY),
                                );

                                if !file_exists {
                                    ui.label(
                                        RichText::new(app.i18n.text("recent-missing-file"))
                                            .size(11.5)
                                            .color(ACCENT_RED),
                                    );
                                } else if !is_installed {
                                    ui.label(
                                        RichText::new(app.i18n.text_with_arg(
                                            "recent-app-not-installed",
                                            "app",
                                            app_name,
                                        ))
                                        .size(11.5)
                                        .color(TEXT_MUTED),
                                    );
                                }
                            });

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui
                                    .add(
                                        Button::new(
                                            RichText::new(app.i18n.text("recent-remove"))
                                                .size(12.0)
                                                .strong()
                                                .color(TEXT_SECONDARY),
                                        )
                                        .fill(BG_SURFACE_ELEVATED)
                                        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                                        .rounding(Rounding::same(R_CONTROL))
                                        .min_size(vec2(76.0, 32.0)),
                                    )
                                    .clicked()
                                {
                                    remove_action = Some((project.app_id, project.path.clone()));
                                }

                                ui.add_space(6.0);

                                if ui
                                    .add_enabled(
                                        is_installed && file_exists,
                                        Button::new(
                                            RichText::new(app.i18n.text("recent-open"))
                                                .size(12.5)
                                                .strong()
                                                .color(Color32::WHITE),
                                        )
                                        .fill(if is_installed && file_exists {
                                            ACCENT_INDIGO
                                        } else {
                                            BG_SURFACE_ELEVATED
                                        })
                                        .rounding(Rounding::same(R_CONTROL))
                                        .min_size(vec2(76.0, 32.0)),
                                    )
                                    .clicked()
                                {
                                    open_action = Some((project.app_id, project.path.clone()));
                                }
                            });
                        });
                    });

                ui.add_space(10.0);
            }

            if let Some((app_id, path)) = open_action {
                app.launch_application_with_file(app_id, &path);
            }
            if let Some((app_id, path)) = remove_action {
                app.remove_recent_project(app_id, &path);
            }
        });
        ui.add_space(side_pad);
    });

    ui.add_space(24.0);
}
