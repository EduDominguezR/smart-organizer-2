//! Historial: lotes organizados, con deshacer y exportacion.

use eframe::egui::{self, Align, Layout, RichText};

use super::App;
use super::theme;
use super::widgets;
use crate::i18n::{self, Key};
use crate::journal::format_stamp;

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let palette = theme::palette(ui, &app.settings);
    let mut export = false;

    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                RichText::new(i18n::t(app.lang, Key::HistoryTitle))
                    .size(22.0)
                    .strong()
                    .color(palette.text),
            );
            ui.add_space(2.0);
            widgets::small_muted(
                ui,
                &palette,
                &i18n::files_label(app.lang, app.totals.files as usize),
            );
        });

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let available = !app.history.is_empty();
            let response = widgets::ghost_button_enabled(
                ui,
                &palette,
                i18n::t(app.lang, Key::ExportCsv),
                available,
            );
            if !available {
                response.on_disabled_hover_text(i18n::t(app.lang, Key::SaveListEmptyHint));
            } else if response.clicked() {
                export = true;
            }
        });
    });

    ui.add_space(12.0);

    // Sin clonar el historial en cada frame: se trabaja por indices y solo
    // se copia el identificador del lote cuya accion se pulsa.
    let count = app.history.len();

    if count == 0 {
        widgets::empty_state(
            ui,
            &palette,
            i18n::t(app.lang, Key::HistoryEmptyTitle),
            i18n::t(app.lang, Key::HistoryEmpty),
            |_ui| {},
        );
        if export {
            app.export_csv();
        }
        return;
    }

    let row_height = 128.0;
    let mut pending_undo: Option<(String, usize)> = None;
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show_rows(ui, row_height, count, |ui, range| {
            for index in range {
                let Some(batch) = app.history.get(index) else {
                    continue;
                };
                let mut undo = false;

                widgets::card(ui, &palette, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format_stamp(&batch.at))
                                        .size(13.0)
                                        .strong()
                                        .color(palette.text),
                                );
                                widgets::pill(
                                    ui,
                                    &palette,
                                    &i18n::files_label(app.lang, batch.files),
                                    palette.accent_text,
                                );
                                if batch.bytes > 0 {
                                    widgets::pill(
                                        ui,
                                        &palette,
                                        &i18n::bytes_size(app.lang, batch.bytes),
                                        palette.muted,
                                    );
                                }
                                if batch.trashed > 0 {
                                    widgets::pill(
                                        ui,
                                        &palette,
                                        &i18n::trashed_label(app.lang, batch.trashed),
                                        palette.muted,
                                    );
                                }
                                if batch.undone {
                                    widgets::pill(
                                        ui,
                                        &palette,
                                        i18n::t(app.lang, Key::Undone),
                                        palette.muted,
                                    );
                                }
                                if batch.review > 0 {
                                    widgets::pill(
                                        ui,
                                        &palette,
                                        &i18n::review_label(app.lang, batch.review),
                                        palette.error,
                                    );
                                }
                            });

                            ui.add_space(4.0);

                            ui.horizontal_wrapped(|ui| {
                                // Una fila logica: hasta tres destinos como
                                // pildoras y el resto como conteo; el detalle
                                // completo queda en el tooltip y en el lote.
                                let shown = batch.destinations.iter().take(3);
                                for destination in shown {
                                    widgets::pill(ui, &palette, destination, palette.success);
                                }
                                if batch.destinations.len() > 3 {
                                    let extra = batch.destinations.len() - 3;
                                    let label = ui.label(
                                        RichText::new(format!("+{extra}"))
                                            .size(12.0)
                                            .color(palette.muted),
                                    );
                                    label.on_hover_text(batch.destinations.join(", "));
                                }
                            });

                            if batch.review > 0 {
                                ui.add_space(2.0);
                                ui.label(
                                    RichText::new(i18n::t(app.lang, Key::HistoryReviewHint))
                                        .size(12.0)
                                        .color(palette.error),
                                );
                            }
                        });

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if !batch.undone
                                && batch.files > 0
                                && widgets::ghost_button(
                                    ui,
                                    &palette,
                                    i18n::t(app.lang, Key::HistoryUndo),
                                )
                                .clicked()
                            {
                                undo = true;
                            }
                        });
                    });
                });

                if undo {
                    pending_undo = Some((batch.id.clone(), batch.files));
                }

                ui.add_space(8.0);
            }
        });

    if let Some((batch_id, files)) = pending_undo {
        app.ask_undo_batch(&batch_id, files);
    }

    if export {
        app.export_csv();
    }
}
