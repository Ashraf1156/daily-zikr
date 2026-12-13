//! Zikr Counter: a zikr library, a counter on the ` key, and daily and all-time totals.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod arabic;
mod store;

use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui::{self, RichText};
use store::{today_key, Store};

struct ZikrApp {
    store: Store,
    new_title: String,
    new_text: String,
    status: Option<String>,
}

fn data_path() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("ZikrCounter")
        .join("data.json")
}

/// egui has no Arabic font of its own, so load Arial (ships with Windows, has Arabic).
fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".to_string());
    if let Ok(bytes) = std::fs::read(format!("{windir}\\Fonts\\arial.ttf")) {
        fonts.font_data.insert(
            "arial".to_owned(),
            Arc::new(egui::FontData::from_owned(bytes)),
        );
        for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
            fonts.families.entry(family).or_default().push("arial".to_owned());
        }
    }
    ctx.set_fonts(fonts);
}

/// 1234567 -> "1,234,567"
fn fmt(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

impl ZikrApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        setup_fonts(&cc.egui_ctx);
        Self {
            store: Store::open(data_path()),
            new_title: String::new(),
            new_text: String::new(),
            status: None,
        }
    }

    fn save(&mut self) {
        match self.store.save() {
            Ok(()) => self.status = None,
            Err(e) => {
                self.status = Some(format!(
                    "Could not save to {}: {e}",
                    self.store.path().display()
                ))
            }
        }
    }

    fn count(&mut self) {
        if let Some(id) = self.store.selected_zikr().map(|z| z.id) {
            self.store.count(id, &today_key());
            self.save();
        }
    }
}

impl eframe::App for ZikrApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // The ` key counts, unless a text box is being typed in.
        let mut count = !ctx.wants_keyboard_input()
            && ctx.input(|i| i.key_pressed(egui::Key::Backtick));
        let mut undo = false;
        let mut select: Option<u64> = None;
        let mut remove: Option<u64> = None;
        let mut add = false;

        let today = today_key();
        let selected = self.store.selected_zikr().cloned();
        let current_id = selected.as_ref().map(|z| z.id);

        // Library on the left: the zikr list and the add form.
        egui::SidePanel::left("library")
            .exact_width(280.0)
            .resizable(false)
            .show(ctx, |ui| {
                ui.heading("Zikr library");
                ui.add_space(4.0);
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for z in &self.store.data.zikrs {
                        if ui
                            .selectable_label(current_id == Some(z.id), &z.title)
                            .clicked()
                        {
                            select = Some(z.id);
                        }
                    }
                    ui.add_space(12.0);
                    ui.collapsing("Add a zikr", |ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.new_title)
                                .hint_text("Name (optional)")
                                .desired_width(f32::INFINITY),
                        );
                        ui.add_space(4.0);
                        ui.add(
                            egui::TextEdit::multiline(&mut self.new_text)
                                .hint_text("Paste the zikr here")
                                .desired_rows(4)
                                .desired_width(f32::INFINITY),
                        );
                        ui.add_space(4.0);
                        if ui.button("Add to library").clicked() {
                            add = true;
                        }
                    });
                    ui.add_space(12.0);
                    if let Some(z) = &selected {
                        if ui.button("Remove from library").clicked() {
                            remove = Some(z.id);
                        }
                        ui.weak("Past counts are kept in the totals.");
                    }
                });
            });

        // Totals on the right.
        let rows: Vec<(String, u64, u64)> = self
            .store
            .data
            .zikrs
            .iter()
            .map(|z| {
                (
                    z.title.clone(),
                    self.store.today_count(z.id, &today),
                    self.store.all_time(z.id),
                )
            })
            .collect();
        let today_total = self.store.day_total(&today);
        let all_total = self.store.all_time_total();
        let recent = self.store.recent_totals(7);

        egui::SidePanel::right("stats")
            .exact_width(270.0)
            .resizable(false)
            .show(ctx, |ui| {
                ui.heading("Totals");
                ui.add_space(4.0);
                ui.label(RichText::new("Today").weak());
                ui.label(RichText::new(fmt(today_total)).size(28.0).strong());
                ui.add_space(6.0);
                ui.label(RichText::new("All time").weak());
                ui.label(RichText::new(fmt(all_total)).size(28.0).strong());
                ui.separator();

                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.label(RichText::new("By zikr").strong());
                    egui::Grid::new("per_zikr")
                        .num_columns(3)
                        .striped(true)
                        .spacing([10.0, 4.0])
                        .show(ui, |ui| {
                            ui.label(RichText::new("Zikr").weak());
                            ui.label(RichText::new("Today").weak());
                            ui.label(RichText::new("All time").weak());
                            ui.end_row();
                            for (title, today_n, all_n) in &rows {
                                ui.label(title);
                                ui.label(fmt(*today_n));
                                ui.label(fmt(*all_n));
                                ui.end_row();
                            }
                        });
                    ui.add_space(10.0);
                    ui.label(RichText::new("Last 7 days").strong());
                    egui::Grid::new("recent")
                        .num_columns(2)
                        .striped(true)
                        .spacing([10.0, 4.0])
                        .show(ui, |ui| {
                            for (date, total) in &recent {
                                ui.label(date);
                                ui.label(fmt(*total));
                                ui.end_row();
                            }
                        });
                });
            });

        // The counter in the middle.
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(16.0);
                match &selected {
                    None => {
                        ui.label("Add a zikr to your library to start counting.");
                    }
                    Some(z) => {
                        ui.label(RichText::new(arabic::display(&z.text)).size(34.0));
                        ui.label(RichText::new(&z.title).weak());
                        ui.add_space(14.0);
                        let n = self.store.today_count(z.id, &today);
                        ui.label(RichText::new(fmt(n)).size(96.0).strong());
                        ui.label("today");
                        ui.add_space(14.0);
                        if ui
                            .add_sized(
                                [280.0, 84.0],
                                egui::Button::new(RichText::new("Count  `").size(24.0)),
                            )
                            .clicked()
                        {
                            count = true;
                        }
                        ui.add_space(8.0);
                        if ui.button("Undo last count").clicked() {
                            undo = true;
                        }
                        ui.add_space(14.0);
                        ui.label(format!("All time: {}", fmt(self.store.all_time(z.id))));
                        ui.add_space(10.0);
                        ui.weak("Press ` (the key above Tab) while this window is focused.");
                    }
                }
            });
        });

        if let Some(msg) = &self.status {
            egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
                ui.colored_label(egui::Color32::LIGHT_RED, msg);
            });
        }

        // Apply what the user did this frame.
        if count {
            self.count();
        }
        if undo {
            if let Some(id) = current_id {
                if self.store.undo(id, &today) {
                    self.save();
                }
            }
        }
        if let Some(id) = select {
            self.store.select(id);
            self.save();
        }
        if let Some(id) = remove {
            self.store.remove_zikr(id);
            self.save();
        }
        if add {
            let title = self.new_title.clone();
            let text = self.new_text.clone();
            if self.store.add_zikr(&title, &text).is_some() {
                self.new_title.clear();
                self.new_text.clear();
                self.save();
            }
        }
    }
}

fn main() -> eframe::Result {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Zikr Counter")
        .with_inner_size([940.0, 600.0])
        .with_min_inner_size([760.0, 460.0]);
    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "Zikr Counter",
        options,
        Box::new(|cc| Ok(Box::new(ZikrApp::new(cc)))),
    )
}
