#![windows_subsystem = "windows"]

mod excel;
mod theme;
mod workspace;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use eframe::egui;
use rfd::FileDialog;

use excel::{
    apply_comparison_items, manual_items, plan_import, read_comparison_items, read_qc_items,
    read_qc_sheet_options, read_sale_items, read_sale_sheet_options, save_filled_workbook,
    ComparisonItems, ImportBatch, ImportPlan, ProjectItem,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum ImportKind {
    Sale,
    Qc,
    Manual,
}

impl ImportKind {
    fn label(self) -> &'static str {
        match self {
            Self::Sale => "Sale",
            Self::Qc => "QC",
            Self::Manual => "thủ công",
        }
    }
}

#[derive(Clone)]
struct SheetChoice {
    name: String,
    count: usize,
    selected: bool,
}

#[derive(Clone)]
struct PendingImport {
    kind: ImportKind,
    path: PathBuf,
    sheet_choices: Vec<SheetChoice>,
}

struct ExcelApp {
    // None means the template embedded in the executable.
    template_path: Option<PathBuf>,
    source_path: Option<PathBuf>,
    comparison_path: Option<PathBuf>,
    comparison_items: ComparisonItems,
    source_items: Vec<ProjectItem>,
    preview: Option<ImportPlan>,
    preview_file_path: Option<PathBuf>,
    comparison_match_summary: String,
    manual_input: String,
    applied_manual_input: String,
    confirm_clear: bool,
    last_export_path: Option<PathBuf>,
    pending_import: Option<PendingImport>,
    source_mode: Option<ImportKind>,
    source_kind: ImportKind,
    source_name: String,
    source_sheet_summary: String,
    status: String,
    error: Option<String>,
}

fn default_template_path() -> Option<PathBuf> {
    let executable_dir = std::env::current_exe().ok()?.parent()?.to_path_buf();
    let adjacent = executable_dir.join("Thamkhao.xlsx");
    if adjacent.is_file() {
        return Some(adjacent);
    }

    let nested = executable_dir.join("template").join("Thamkhao.xlsx");
    if nested.is_file() {
        return Some(nested);
    }

    let relative = PathBuf::from("template").join("Thamkhao.xlsx");
    if relative.is_file() {
        return Some(relative);
    }

    None
}

fn preview_directory() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|parent| parent.join("previews")))
        .unwrap_or_else(std::env::temp_dir)
}

fn paths_equal(first: &Path, second: &Path) -> bool {
    match (fs::canonicalize(first), fs::canonicalize(second)) {
        (Ok(first), Ok(second)) => first == second,
        _ => first == second,
    }
}

impl Default for ExcelApp {
    fn default() -> Self {
        Self {
            template_path: default_template_path(),
            source_path: None,
            comparison_path: None,
            comparison_items: ComparisonItems::new(),
            source_items: Vec::new(),
            preview: None,
            preview_file_path: None,
            comparison_match_summary: String::new(),
            manual_input: String::new(),
            applied_manual_input: String::new(),
            confirm_clear: false,
            last_export_path: None,
            pending_import: None,
            source_mode: None,
            source_kind: ImportKind::Manual,
            source_name: String::new(),
            source_sheet_summary: String::new(),
            status: "Sẵn sàng. Chọn file Sale/QC hoặc nhập mã thủ công.".to_owned(),
            error: None,
        }
    }
}

impl ExcelApp {
    fn show_error(&mut self, message: impl Into<String>) {
        self.error = Some(message.into());
    }

    fn clear_error(&mut self) {
        self.error = None;
    }

    fn select_source_mode(&mut self, kind: ImportKind) {
        self.pending_import = None;
        self.confirm_clear = false;
        self.source_mode = Some(kind);
        self.clear_error();
    }

    fn back_to_sources(&mut self) {
        self.pending_import = None;
        self.confirm_clear = false;
        self.source_mode = None;
        self.clear_error();
    }

    fn manual_input_pending(&self) -> bool {
        if self.source_kind == ImportKind::Manual {
            self.manual_input != self.applied_manual_input
        } else {
            !self.manual_input.trim().is_empty()
        }
    }

    fn can_export(&self) -> bool {
        self.pending_import.is_none()
            && self.source_mode == Some(self.source_kind)
            && !self.source_items.is_empty()
            && self.preview_file_path.is_some()
            && !self.manual_input_pending()
    }

    fn export_block_reason(&self) -> Option<&'static str> {
        if self.manual_input_pending() {
            Some("Hãy áp dụng mã thủ công mới trước khi xuất.")
        } else if self.pending_import.is_some() {
            Some("Hãy đọc các sheet đã chọn trước khi xuất.")
        } else if self.source_mode != Some(self.source_kind) {
            Some("Nguồn đang chọn chưa được áp dụng. Hãy xem trước hoặc quay lại nguồn trước.")
        } else if self.source_items.is_empty() {
            Some("Hãy chọn nguồn và xem trước danh sách trước khi xuất.")
        } else if self.preview_file_path.is_none() {
            Some("Không có bản nháp Excel. Hãy thử áp dụng lại nguồn dữ liệu.")
        } else {
            None
        }
    }

    fn refresh_preview(&mut self) {
        if self.source_items.is_empty() {
            self.preview = None;
            return;
        }
        match plan_import(self.template_path.as_deref(), &self.source_items) {
            Ok(plan) => {
                self.preview = Some(plan);
                self.clear_error();
            }
            Err(message) => {
                self.preview = None;
                self.show_error(message);
            }
        }
    }

    fn apply_comparison_to_source(&mut self) {
        if self.source_kind == ImportKind::Sale
            || self.comparison_path.is_none()
            || self.source_items.is_empty()
        {
            self.comparison_match_summary.clear();
            return;
        }

        let matched = apply_comparison_items(&mut self.source_items, &self.comparison_items);
        let total = self.source_items.len();
        self.comparison_match_summary =
            format!("File so sánh: {matched}/{total} mã khớp; D = 55 + mã dự án, E lấy từ AE.");
    }

    fn choose_comparison_file(&mut self) {
        let selected = FileDialog::new()
            .add_filter("Excel Workbook", &["xlsx", "xlsm"])
            .pick_file();
        let Some(path) = selected else {
            return;
        };

        match read_comparison_items(&path) {
            Ok(items) => {
                let count = items.len();
                self.comparison_path = Some(path.clone());
                self.comparison_items = items;
                self.last_export_path = None;
                self.clear_error();
                self.apply_comparison_to_source();
                self.refresh_preview();
                if !self.source_items.is_empty() {
                    self.create_preview_file();
                }
                if self.error.is_none() {
                    self.status = format!("Đã tải {count} mã đối chiếu từ '{}'. Hãy kiểm tra kết quả khớp trước khi xuất.", path.display());
                }
            }
            Err(message) => self.show_error(message),
        }
    }

    fn choose_file(&mut self, kind: ImportKind) {
        if kind == ImportKind::Manual {
            return;
        }
        let selected = FileDialog::new()
            .add_filter("Excel Workbook", &["xlsx"])
            .pick_file();
        let Some(path) = selected else {
            return;
        };

        let options = match kind {
            ImportKind::Sale => read_sale_sheet_options(&path),
            ImportKind::Qc => read_qc_sheet_options(&path),
            ImportKind::Manual => unreachable!(),
        };
        match options {
            Ok(options) => {
                self.pending_import = Some(PendingImport {
                    kind,
                    path: path.clone(),
                    sheet_choices: options
                        .into_iter()
                        .map(|sheet| SheetChoice {
                            name: sheet.name,
                            count: sheet.count,
                            selected: true,
                        })
                        .collect(),
                });
                self.status = format!(
                    "Đã chọn '{}' ({}). Hãy tick một hoặc nhiều sheet cần lấy giá trị.",
                    path.display(),
                    kind.label()
                );
                self.clear_error();
            }
            Err(message) => {
                self.pending_import = None;
                self.show_error(message);
            }
        }
    }

    fn set_all_sheets_selected(&mut self, selected: bool) {
        if let Some(pending) = self.pending_import.as_mut() {
            for sheet in &mut pending.sheet_choices {
                sheet.selected = selected;
            }
        }
    }

    fn cancel_pending_selection(&mut self) {
        if let Some(pending) = self.pending_import.take() {
            self.status = format!("Đã hủy chọn file {}.", pending.kind.label());
        }
        self.clear_error();
    }

    fn read_selected_sheets(&mut self) {
        let Some(pending) = self.pending_import.clone() else {
            return;
        };
        let selected_sheets: Vec<String> = pending
            .sheet_choices
            .iter()
            .filter(|sheet| sheet.selected)
            .map(|sheet| sheet.name.clone())
            .collect();
        if selected_sheets.is_empty() {
            self.show_error(format!(
                "Hãy chọn ít nhất một sheet trong file {}.",
                pending.kind.label()
            ));
            return;
        }

        let result = match pending.kind {
            ImportKind::Sale => read_sale_items(&pending.path, &selected_sheets),
            ImportKind::Qc => read_qc_items(&pending.path, &selected_sheets),
            ImportKind::Manual => unreachable!(),
        };
        match result {
            Ok(import) => {
                self.accept_import(&pending.path, pending.kind, import);
                self.pending_import = None;
                self.create_preview_file();
            }
            Err(message) => self.show_error(message),
        }
    }

    fn accept_import(&mut self, path: &Path, kind: ImportKind, import: ImportBatch) {
        let source_count = import.items.len();
        self.source_name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or(match kind {
                ImportKind::Sale => "file Sale",
                ImportKind::Qc => "file QC",
                ImportKind::Manual => "Nhập thủ công",
            })
            .to_owned();
        self.source_kind = kind;
        self.source_mode = Some(kind);
        self.source_path = Some(path.to_path_buf());
        self.source_sheet_summary = import
            .sheets
            .iter()
            .map(|sheet| format!("{} ({})", sheet.name, sheet.count))
            .collect::<Vec<_>>()
            .join("; ");
        self.source_items = import.items;
        self.confirm_clear = false;
        self.manual_input.clear();
        self.applied_manual_input.clear();
        self.last_export_path = None;
        self.apply_comparison_to_source();
        self.status = match kind {
            ImportKind::Sale => format!(
                "Đã đọc {source_count} mã từ cột K, bắt đầu tại K5. Chi tiết: {}. D/E được lấy theo quy tắc 55 + mã dự án và Tên hàng (L).",
                self.source_sheet_summary
            ),
            ImportKind::Qc => format!(
                "Đã đọc {source_count} tên dự án từ tên sheet. Chi tiết: {}. D/E được lấy từ file so sánh nếu đã chọn.",
                self.source_sheet_summary
            ),
            ImportKind::Manual => format!("Đã đọc {source_count} mã thủ công."),
        };
        self.refresh_preview();
    }

    fn use_manual_codes(&mut self) {
        let items = manual_items(&self.manual_input);
        if items.is_empty() {
            self.show_error("Hãy nhập ít nhất một mã dự án.");
            return;
        }
        self.pending_import = None;
        self.confirm_clear = false;
        self.source_kind = ImportKind::Manual;
        self.source_mode = Some(ImportKind::Manual);
        let count = items.len();
        self.source_items = items;
        self.applied_manual_input = self.manual_input.clone();
        self.last_export_path = None;
        self.source_name = "Nhập thủ công".to_owned();
        self.source_path = None;
        self.source_sheet_summary.clear();
        self.status =
            format!("Đã đọc {count} mã thủ công. D/E được lấy từ file so sánh nếu đã chọn.");
        self.apply_comparison_to_source();
        self.refresh_preview();
        self.create_preview_file();
    }

    fn clear_list(&mut self) {
        self.source_items.clear();
        self.preview = None;
        self.preview_file_path = None;
        self.manual_input.clear();
        self.applied_manual_input.clear();
        self.pending_import = None;
        self.confirm_clear = false;
        self.last_export_path = None;
        self.source_mode = None;
        self.source_kind = ImportKind::Manual;
        self.source_name.clear();
        self.source_path = None;
        self.source_sheet_summary.clear();
        self.comparison_match_summary.clear();
        self.status = "Đã xóa danh sách mã.".to_owned();
        self.clear_error();
    }

    fn output_is_protected(&self, output: &Path) -> bool {
        self.template_path
            .as_deref()
            .map(|path| paths_equal(path, output))
            .unwrap_or(false)
            || self
                .source_path
                .as_deref()
                .map(|path| paths_equal(path, output))
                .unwrap_or(false)
            || self
                .comparison_path
                .as_deref()
                .map(|path| paths_equal(path, output))
                .unwrap_or(false)
    }

    fn create_preview_file(&mut self) {
        self.preview_file_path = None;
        self.last_export_path = None;
        if self.source_items.is_empty() {
            self.show_error("Chưa có mã dự án để tạo file xem trước.");
            return;
        }

        let directory = preview_directory();
        if let Err(error) = fs::create_dir_all(&directory) {
            self.show_error(format!("Không tạo được thư mục xem trước: {error}"));
            return;
        }

        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let output = directory.join(format!(
            "Phieu_nhap_kho_preview_{timestamp}_{}.xlsx",
            std::process::id()
        ));

        match save_filled_workbook(
            self.template_path.as_deref(),
            self.source_path.as_deref(),
            &self.source_items,
            &output,
        ) {
            Ok(_) => {
                self.preview_file_path = Some(output.clone());
                self.status = format!(
                    "Đã tạo file xem trước '{}'. Mở file để chỉnh sửa và lưu trước khi xuất.",
                    output.display()
                );
                self.clear_error();
            }
            Err(message) => self.show_error(message),
        }
    }

    fn open_output_folder(&mut self) {
        let Some(path) = self.last_export_path.as_ref() else {
            return;
        };
        if let Some(folder) = path.parent() {
            if let Err(error) = std::process::Command::new("explorer.exe")
                .arg(folder)
                .spawn()
            {
                self.show_error(format!("Không mở được thư mục chứa phiếu: {error}"));
            }
        }
    }

    fn open_preview_file(&mut self) {
        if let Some(reason) = self.export_block_reason() {
            self.show_error(reason);
            return;
        }
        let Some(path) = self.preview_file_path.clone() else {
            self.show_error("Chưa có file xem trước để mở.");
            return;
        };

        if let Err(error) = std::process::Command::new("explorer.exe")
            .arg(&path)
            .spawn()
        {
            self.show_error(format!("Không mở được file xem trước: {error}"));
            return;
        }

        self.status = format!(
            "Đã mở '{}' để chỉnh sửa. Hãy lưu file trong Excel trước khi xuất lại.",
            path.display()
        );
        self.clear_error();
    }

    fn save_excel(&mut self) {
        if let Some(reason) = self.export_block_reason() {
            self.show_error(reason);
            return;
        }
        let selected = FileDialog::new()
            .add_filter("Excel Workbook", &["xlsx"])
            .set_file_name("Phieu_nhap_kho.xlsx")
            .save_file();
        let Some(mut output) = selected else {
            return;
        };
        match output.extension().and_then(|extension| extension.to_str()) {
            Some(extension) if extension.eq_ignore_ascii_case("xlsx") => {}
            Some(_) => {
                self.show_error("Hãy chọn file kết quả có đuôi .xlsx.");
                return;
            }
            None => {
                output.set_extension("xlsx");
            }
        }

        if self.output_is_protected(&output) {
            self.show_error("Không được ghi đè file mẫu hoặc file nguồn.");
            return;
        }

        let preview = self
            .preview_file_path
            .clone()
            .expect("validated preview path");
        if paths_equal(&preview, &output) {
            self.show_error("Hãy chọn tên file xuất khác file xem trước.");
            return;
        }

        match fs::copy(&preview, &output) {
            Ok(_) => {
                self.last_export_path = Some(output.clone());
                self.status = format!(
                    "Đã xuất '{}' từ file xem trước. Các thay đổi đã lưu trong file xem trước được giữ nguyên.",
                    output.display()
                );
                self.clear_error();
            }
            Err(error) => self.show_error(format!("Không xuất được file xem trước: {error}")),
        }
    }
}

#[cfg(test)]
mod ui_tests {
    use super::*;

    #[test]
    fn manual_draft_blocks_export_of_previous_file_source() {
        let mut app = ExcelApp::default();
        app.source_kind = ImportKind::Sale;
        app.source_mode = Some(ImportKind::Sale);
        app.source_items = manual_items("OLD");
        app.preview_file_path = Some(PathBuf::from("old.xlsx"));
        app.manual_input = "NEW".to_owned();
        assert!(!app.can_export());
        assert!(app.export_block_reason().is_some());
        app.save_excel();
        assert!(app.error.as_ref().unwrap().contains("áp dụng"));
    }

    #[test]
    fn editing_applied_manual_codes_requires_reapplying() {
        let mut app = ExcelApp::default();
        app.manual_input = "FIRST".to_owned();
        app.use_manual_codes();
        assert_eq!(app.source_items[0].project_code, "FIRST");
        assert!(app.can_export());
        app.manual_input = "SECOND".to_owned();
        assert!(!app.can_export());
        app.use_manual_codes();
        assert_eq!(app.source_items[0].project_code, "SECOND");
        assert!(app.can_export());
    }

    #[test]
    fn switching_from_manual_to_sale_clears_draft_codes() {
        let mut app = ExcelApp::default();
        app.manual_input = "OLD".to_owned();
        app.use_manual_codes();
        let import = ImportBatch {
            items: manual_items("SALE"),
            sheets: Vec::new(),
        };
        app.accept_import(Path::new("sale.xlsx"), ImportKind::Sale, import);
        assert!(app.source_kind == ImportKind::Sale);
        assert!(app.manual_input.is_empty());
        assert!(!app.manual_input_pending());
    }

    #[test]
    fn changing_source_mode_blocks_old_preview_until_new_source_is_applied() {
        let mut app = ExcelApp::default();
        app.manual_input = "FIRST".to_owned();
        app.use_manual_codes();
        assert!(app.can_export());
        app.back_to_sources();
        assert!(!app.can_export());
        app.select_source_mode(ImportKind::Sale);
        assert!(!app.can_export());
        let import = ImportBatch {
            items: manual_items("SALE"),
            sheets: Vec::new(),
        };
        app.accept_import(Path::new("sale.xlsx"), ImportKind::Sale, import);
        app.pending_import = None;
        app.preview_file_path = Some(PathBuf::from("sale-preview.xlsx"));
        assert!(app.can_export());
    }

    #[test]
    fn back_drops_pending_sheet_selection_without_discarding_applied_source() {
        let mut app = ExcelApp::default();
        app.manual_input = "FIRST".to_owned();
        app.use_manual_codes();
        app.select_source_mode(ImportKind::Qc);
        app.pending_import = Some(PendingImport {
            kind: ImportKind::Qc,
            path: PathBuf::from("qc.xlsx"),
            sheet_choices: vec![SheetChoice {
                name: "Project".to_owned(),
                count: 1,
                selected: true,
            }],
        });
        app.back_to_sources();
        assert!(app.pending_import.is_none());
        assert_eq!(app.source_items[0].project_code, "FIRST");
        assert!(!app.can_export());
        app.select_source_mode(ImportKind::Manual);
        assert!(app.can_export());
    }

    #[test]
    fn clearing_applied_manual_input_blocks_old_export() {
        let mut app = ExcelApp::default();
        app.manual_input = "FIRST".to_owned();
        app.use_manual_codes();
        app.manual_input.clear();
        assert!(!app.can_export());
    }
}

fn warehouse_icon() -> egui::IconData {
    let image = image::load_from_memory(include_bytes!("../assets/warehouse-icon-256.png"))
        .expect("embedded warehouse icon must be a valid PNG")
        .to_rgba8();
    let (width, height) = image.dimensions();
    egui::IconData {
        rgba: image.into_raw(),
        width,
        height,
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 760.0])
            .with_min_inner_size([600.0, 520.0])
            .with_icon(std::sync::Arc::new(warehouse_icon())),
        ..Default::default()
    };
    eframe::run_native(
        "Phiếu yêu cầu nhập kho — Sale & QC",
        options,
        Box::new(|creation_context| {
            theme::install(&creation_context.egui_ctx);
            Ok(Box::new(ExcelApp::default()))
        }),
    )
}
