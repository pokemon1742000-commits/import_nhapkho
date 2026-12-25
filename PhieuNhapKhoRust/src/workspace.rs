use super::*;
use eframe::egui::{
    Align, Color32, CornerRadius, Frame, Layout, Margin, RichText, ScrollArea, Stroke, TextEdit,
};

fn surface(ui: &mut egui::Ui, width: f32, add: impl FnOnce(&mut egui::Ui)) {
    Frame::NONE
        .fill(theme::CARD)
        .stroke(Stroke::new(1.0_f32, theme::BORDER))
        .corner_radius(CornerRadius::same(16))
        .inner_margin(Margin::same(16))
        .show(ui, |ui| {
            ui.set_width((width - 34.0).max(1.0));
            add(ui);
        });
}

fn heading(ui: &mut egui::Ui, label: &str, title: &str) {
    ui.horizontal(|ui| {
        theme::pill(ui, label, theme::ACCENT_DARK, theme::ACCENT_SOFT);
        ui.label(RichText::new(title).color(theme::INK).strong().size(19.0));
    });
    ui.add_space(4.0);
}

fn sheet_columns(width: f32) -> usize {
    if width >= 650.0 {
        3
    } else if width >= 410.0 {
        2
    } else {
        1
    }
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

impl ExcelApp {
    fn workspace_source(&mut self, ui: &mut egui::Ui, width: f32) {
        surface(ui, width, |ui| {
            heading(ui, "01 · NGUỒN", "Chuẩn bị dữ liệu");
            if let Some(mode) = self.source_mode {
                ui.horizontal_wrapped(|ui| {
                    if ui.button("← Quay lại").clicked() {
                        self.back_to_sources();
                    }
                    ui.label(
                        RichText::new(format!("Đang chọn: {}", mode.label()))
                            .color(theme::INK)
                            .strong(),
                    );
                });
            } else {
                theme::helper(ui, "Chọn một cách nhập để bắt đầu.");
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Chọn file Sale").clicked() {
                        self.select_source_mode(ImportKind::Sale);
                    }
                    if ui.button("Chọn file QC").clicked() {
                        self.select_source_mode(ImportKind::Qc);
                    }
                    if ui.button("Nhập thủ công").clicked() {
                        self.select_source_mode(ImportKind::Manual);
                    }
                });
            }

            if let Some(mode) = self.source_mode {
                if mode != ImportKind::Manual {
                    ui.add_space(8.0);
                    if ui
                        .button(format!("Chọn file {}...", mode.label()))
                        .clicked()
                    {
                        self.choose_file(mode);
                    }
                    if let Some(pending) = &self.pending_import {
                        ui.label(
                            RichText::new(format!("Đã chọn: {}", file_name(&pending.path)))
                                .color(theme::MUTED),
                        )
                        .on_hover_text(pending.path.display().to_string());
                    } else if self.source_kind == mode && !self.source_name.is_empty() {
                        theme::helper(ui, &format!("Đang dùng: {}", self.source_name));
                    }
                }
            }
        });
    }

    fn workspace_sheet_selection(&mut self, ui: &mut egui::Ui, width: f32) {
        surface(ui, width, |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button("← Quay lại").clicked() {
                    self.back_to_sources();
                }
                ui.label(
                    RichText::new("Chọn sheet cần đọc")
                        .color(theme::INK)
                        .strong()
                        .size(21.0),
                );
            });
            if let Some(pending) = self.pending_import.clone() {
                Frame::NONE
                    .fill(theme::ACCENT_SOFT)
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        ui.set_width((width - 56.0).max(1.0));
                        ui.label(
                            RichText::new(format!("Chọn sheet · {}", file_name(&pending.path)))
                                .strong()
                                .color(theme::INK),
                        )
                        .on_hover_text(pending.path.display().to_string());
                        theme::helper(
                            ui,
                            if pending.kind == ImportKind::Qc {
                                "Mỗi sheet đã chọn tương ứng một dự án."
                            } else {
                                "Lấy mã ở cột K và tên hàng ở cột L."
                            },
                        );
                        ui.horizontal(|ui| {
                            if ui.small_button("Chọn tất cả").clicked() {
                                self.set_all_sheets_selected(true);
                            }
                            if ui.small_button("Bỏ chọn").clicked() {
                                self.set_all_sheets_selected(false);
                            }
                        });
                        let columns = sheet_columns(width);
                        let rows = pending.sheet_choices.len().div_ceil(columns);
                        let show_sheets = |ui: &mut egui::Ui, app: &mut ExcelApp| {
                            egui::Grid::new("sheet-grid")
                                .num_columns(columns)
                                .min_col_width(((width - 76.0) / columns as f32).max(120.0))
                                .spacing([16.0, 12.0])
                                .show(ui, |ui| {
                                    for (index, sheet) in pending.sheet_choices.iter().enumerate() {
                                        let label = if pending.kind == ImportKind::Sale {
                                            format!("{} · {} mã", sheet.name, sheet.count)
                                        } else {
                                            sheet.name.clone()
                                        };
                                        if let Some(current) = app.pending_import.as_mut() {
                                            ui.checkbox(
                                                &mut current.sheet_choices[index].selected,
                                                label,
                                            );
                                        }
                                        if (index + 1) % columns == 0 {
                                            ui.end_row();
                                        }
                                    }
                                });
                        };
                        if rows > 8 {
                            ScrollArea::vertical()
                                .id_salt("sheets")
                                .max_height(320.0)
                                .show(ui, |ui| show_sheets(ui, self));
                        } else {
                            show_sheets(ui, self);
                        }
                        let count = self
                            .pending_import
                            .as_ref()
                            .map(|p| p.sheet_choices.iter().filter(|s| s.selected).count())
                            .unwrap_or(0);
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .add_enabled(
                                    count > 0,
                                    theme::primary_button(format!("Xem trước · {count} sheet")),
                                )
                                .clicked()
                            {
                                self.read_selected_sheets();
                            }
                            if ui.button("Chọn file khác...").clicked() {
                                self.choose_file(pending.kind);
                            }
                            if ui.button("Hủy chọn file").clicked() {
                                self.cancel_pending_selection();
                            }
                        });
                    });
            }
        });
    }

    fn workspace_mode_details(&mut self, ui: &mut egui::Ui, width: f32) {
        let Some(mode) = self.source_mode else {
            return;
        };
        if mode == ImportKind::Sale {
            return;
        }
        surface(ui, width, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("File đối chiếu").color(theme::INK).strong());
                theme::helper(ui, "Không bắt buộc · chỉ QC / nhập tay");
            });
            ui.horizontal_wrapped(|ui| {
                if ui.button("Chọn file .xlsx / .xlsm...").clicked() {
                    self.choose_comparison_file();
                }
                if let Some(path) = &self.comparison_path {
                    ui.label(
                        RichText::new(file_name(path))
                            .color(theme::MUTED)
                            .size(13.0),
                    )
                    .on_hover_text(path.display().to_string());
                }
            });
            if mode == ImportKind::Manual {
                ui.add_space(4.0);
                ui.separator();
                ui.label(RichText::new("Nhập mã thủ công").color(theme::INK).strong());
                theme::helper(
                    ui,
                    "Mỗi mã một dòng, hoặc phân tách bằng dấu phẩy / chấm phẩy.",
                );
                ui.add(
                    TextEdit::multiline(&mut self.manual_input)
                        .desired_rows(3)
                        .desired_width(f32::INFINITY)
                        .hint_text("Ví dụ: AUTM260424, AUTM260425"),
                );
                if self.manual_input_pending() {
                    ui.label(
                        RichText::new("Mã mới chưa áp dụng — không thể xuất phiếu cũ.")
                            .color(theme::AMBER)
                            .strong(),
                    );
                }
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .add_enabled(
                            !self.manual_input.trim().is_empty(),
                            theme::primary_button("Áp dụng & xem trước"),
                        )
                        .clicked()
                    {
                        self.use_manual_codes();
                    }
                    if (!self.source_items.is_empty() || !self.manual_input.is_empty())
                        && !self.confirm_clear
                    {
                        if ui.button("Xóa danh sách...").clicked() {
                            self.confirm_clear = true;
                        }
                    }
                });
                if self.confirm_clear {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new("Xóa nguồn và mã đang nhập?")
                                .color(theme::RED)
                                .strong(),
                        );
                        if ui.button("Xác nhận xóa").clicked() {
                            self.clear_list();
                        }
                        if ui.button("Hủy").clicked() {
                            self.confirm_clear = false;
                        }
                    });
                }
            }
        });
    }

    fn workspace_result(&mut self, ui: &mut egui::Ui, width: f32) {
        surface(ui, width, |ui| {
            heading(ui, "02 · KẾT QUẢ", "Kiểm tra trước khi lưu");
            if let Some(plan) = &self.preview {
                ui.horizontal_wrapped(|ui| {
                    theme::pill(
                        ui,
                        &format!("{} mã nguồn", plan.stats.source_count),
                        theme::MUTED,
                        theme::BACKGROUND,
                    );
                    theme::pill(
                        ui,
                        &format!("{} dòng sẽ ghi", plan.stats.new_count),
                        theme::ACCENT_DARK,
                        theme::ACCENT_SOFT,
                    );
                    if plan.stats.repeated_count > 0 {
                        theme::pill(
                            ui,
                            &format!("{} mã trùng đã loại", plan.stats.repeated_count),
                            theme::AMBER,
                            theme::AMBER_SOFT,
                        );
                    }
                });
                if !self.source_name.is_empty() {
                    ui.label(
                        RichText::new(format!(
                            "Nguồn xuất: {} ({})",
                            self.source_name,
                            self.source_kind.label()
                        ))
                        .color(theme::INK)
                        .strong(),
                    )
                    .on_hover_text(
                        self.source_path
                            .as_ref()
                            .map(|p| p.display().to_string())
                            .unwrap_or_default(),
                    );
                }
                if !self.source_sheet_summary.is_empty() {
                    ui.label(
                        RichText::new(format!("Sheet: {}", self.source_sheet_summary))
                            .color(theme::MUTED)
                            .size(13.0),
                    );
                }
                if !self.comparison_match_summary.is_empty() {
                    ui.label(
                        RichText::new(&self.comparison_match_summary)
                            .color(theme::AMBER)
                            .size(13.0),
                    );
                }
                ui.add_space(4.0);
                ui.separator();
                ui.label(
                    RichText::new("Danh sách dự kiến")
                        .color(theme::INK)
                        .strong(),
                );
                let height = 230.0;
                Frame::NONE
                    .fill(theme::TEXTAREA)
                    .stroke(Stroke::new(1.0_f32, theme::BORDER))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::same(8))
                    .show(ui, |ui| {
                        ScrollArea::both()
                            .id_salt("result-table")
                            .max_height(height)
                            .show(ui, |ui| {
                                egui::Grid::new("compact-projects")
                                    .num_columns(4)
                                    .spacing([14.0, 9.0])
                                    .striped(true)
                                    .show(ui, |ui| {
                                        for label in
                                            ["Dòng", "Dự án (H)", "Mã hàng (D)", "Tên hàng (E)"]
                                        {
                                            theme::table_header(ui, label);
                                        }
                                        ui.end_row();
                                        for (index, item) in plan.items.iter().enumerate() {
                                            ui.label(
                                                (plan.first_new_row + index as u32).to_string(),
                                            );
                                            ui.label(&item.project_code);
                                            ui.label(if item.item_code.is_empty() {
                                                "—"
                                            } else {
                                                &item.item_code
                                            });
                                            ui.label(if item.item_name.is_empty() {
                                                "—"
                                            } else {
                                                &item.item_name
                                            });
                                            ui.end_row();
                                        }
                                    });
                            });
                    });
                if plan.items.is_empty() {
                    ui.label(
                        RichText::new("Không có mã hợp lệ; hãy kiểm tra lại nguồn.")
                            .color(theme::RED),
                    );
                }
                if let Some(path) = &self.preview_file_path {
                    ui.label(
                        RichText::new(format!("Bản nháp: {}", file_name(path)))
                            .color(theme::MUTED)
                            .size(13.0),
                    )
                    .on_hover_text(path.display().to_string());
                }
                if plan.inserted_rows > 0 {
                    theme::helper(
                        ui,
                        &format!("Sẽ chèn {} dòng trước phần ký tên.", plan.inserted_rows),
                    );
                }
            } else {
                ui.add_space(30.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new("Chưa có dữ liệu xem trước")
                            .color(theme::INK)
                            .strong()
                            .size(19.0),
                    );
                    theme::helper(ui, "Chọn file hoặc áp dụng mã ở khung bên trái để bắt đầu.");
                });
            }
        });
    }
}

impl eframe::App for ExcelApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("workspace-header")
            .frame(
                Frame::NONE
                    .fill(theme::CARD)
                    .inner_margin(Margin::symmetric(20, 12)),
            )
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    theme::pill(ui, "PNK", Color32::WHITE, theme::ACCENT);
                    ui.label(
                        RichText::new("Phiếu yêu cầu nhập kho")
                            .strong()
                            .color(theme::INK)
                            .size(22.0),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let (label, color, fill) = if self.error.is_some() {
                            ("Cần kiểm tra", theme::RED, theme::RED_SOFT)
                        } else if (self.source_mode != Some(self.source_kind)
                            && !self.source_items.is_empty())
                            || self.manual_input_pending()
                            || self.pending_import.is_some()
                        {
                            ("Chưa áp dụng", theme::AMBER, theme::AMBER_SOFT)
                        } else if self.preview_file_path.is_some() {
                            ("Sẵn sàng xuất", theme::GREEN, theme::GREEN_SOFT)
                        } else {
                            ("Chọn nguồn dữ liệu", theme::ACCENT_DARK, theme::ACCENT_SOFT)
                        };
                        theme::pill(ui, label, color, fill);
                    });
                });
            });

        egui::TopBottomPanel::bottom("workspace-actions")
            .frame(
                Frame::NONE
                    .fill(theme::CARD)
                    .inner_margin(Margin::symmetric(20, 10))
                    .stroke(Stroke::new(1.0_f32, theme::BORDER)),
            )
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .add_enabled(
                            self.can_export(),
                            theme::success_button("Lưu phiếu hoàn tất..."),
                        )
                        .clicked()
                    {
                        self.save_excel();
                    }
                    if ui
                        .add_enabled(self.can_export(), egui::Button::new("Mở bản nháp Excel"))
                        .clicked()
                    {
                        self.open_preview_file();
                    }
                    if self.last_export_path.is_some() && ui.button("Mở thư mục đã lưu").clicked()
                    {
                        self.open_output_folder();
                    }
                });
                if let Some(error) = &self.error {
                    ui.label(RichText::new(error).color(theme::RED).strong().size(13.0));
                } else if let Some(reason) = self.export_block_reason() {
                    ui.label(RichText::new(reason).color(theme::MUTED).size(13.0));
                } else {
                    let summary: String = self.status.chars().take(110).collect();
                    let summary = if self.status.chars().count() > 110 {
                        format!("{summary}…")
                    } else {
                        summary
                    };
                    ui.label(RichText::new(summary).color(theme::MUTED).size(13.0))
                        .on_hover_text(&self.status);
                }
            });

        if ctx.screen_rect().width() >= 900.0 && self.pending_import.is_none() {
            egui::SidePanel::left("workspace-source-panel")
                .resizable(false)
                .exact_width(390.0)
                .frame(
                    Frame::NONE
                        .fill(theme::BACKGROUND)
                        .inner_margin(Margin::symmetric(12, 14)),
                )
                .show(ctx, |ui| {
                    let width = ui.available_width();
                    ScrollArea::vertical()
                        .id_salt("source-scroll")
                        .show(ui, |ui| {
                            self.workspace_source(ui, width);
                            if matches!(self.source_mode, Some(ImportKind::Qc | ImportKind::Manual))
                            {
                                ui.add_space(10.0);
                                self.workspace_mode_details(ui, width);
                            }
                        });
                });
        }

        egui::CentralPanel::default()
            .frame(
                Frame::NONE
                    .fill(theme::BACKGROUND)
                    .inner_margin(Margin::symmetric(16, 14)),
            )
            .show(ctx, |ui| {
                let width = ui.available_width();
                if self.pending_import.is_some() {
                    ScrollArea::vertical()
                        .id_salt("sheet-selection-page")
                        .show(ui, |ui| {
                            self.workspace_sheet_selection(ui, width);
                        });
                } else if ctx.screen_rect().width() >= 900.0 {
                    ScrollArea::vertical()
                        .id_salt("results-scroll")
                        .show(ui, |ui| {
                            self.workspace_result(ui, width);
                        });
                } else {
                    ScrollArea::vertical()
                        .id_salt("stacked-scroll")
                        .show(ui, |ui| {
                            self.workspace_source(ui, width);
                            if matches!(self.source_mode, Some(ImportKind::Qc | ImportKind::Manual))
                            {
                                ui.add_space(10.0);
                                self.workspace_mode_details(ui, width);
                            }
                            ui.add_space(12.0);
                            self.workspace_result(ui, width);
                        });
                }
            });
    }
}
