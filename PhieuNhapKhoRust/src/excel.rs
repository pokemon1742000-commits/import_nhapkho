use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};

use calamine::{open_workbook_auto, Data, Reader};
use umya_spreadsheet::{
    reader::xlsx,
    structs::{DataValidation, DataValidationValues, DataValidations},
    writer::xlsx as xlsx_writer,
    Spreadsheet, Worksheet,
};

pub const EMBEDDED_TEMPLATE: &[u8] = include_bytes!("../template/Thamkhao.xlsx");
pub const FIRST_SALE_ROW: u32 = 5;
pub const FIRST_DATA_ROW: u32 = 13;
pub const PROJECT_CODE_COLUMN: u32 = 11;
pub const SALE_ITEM_NAME_COLUMN: u32 = 12;
pub const COMPARISON_SHEET_NAME: &str = "Danh sách máy";
pub const COMPARISON_PROJECT_CODE_COLUMN: u32 = 2;
pub const COMPARISON_ITEM_NAME_COLUMN: u32 = 31;
pub const COMPARISON_FIRST_ROW: u32 = 5;
pub const TARGET_COLUMN: u32 = 8;
pub const ITEM_CODE_PREFIX: &str = "55";
pub const DEFAULT_UNIT: &str = "pcs";
pub const DEFAULT_MATERIAL_STATUS: &str = "Bình thường";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectItem {
    pub project_code: String,
    pub item_code: String,
    pub item_name: String,
}

impl ProjectItem {
    pub fn from_sale(project_code: String, item_name: String) -> Self {
        let project_code = project_code.trim().to_owned();
        Self {
            item_code: format!("{ITEM_CODE_PREFIX}{project_code}"),
            item_name: item_name.trim().to_owned(),
            project_code,
        }
    }

    /// Build D/E from the MKAC comparison sheet (B -> project code, AE -> name).
    pub fn from_comparison(project_code: String, item_name: String) -> Self {
        Self::from_sale(project_code, item_name)
    }

    /// QC uses the sheet name as the project identifier. Comparison data can be
    /// applied later when the reference workbook is selected.
    pub fn from_qc_sheet(sheet_name: String) -> Self {
        Self {
            project_code: sheet_name.trim().to_owned(),
            item_code: String::new(),
            item_name: String::new(),
        }
    }

    /// Manual entry starts without item details; comparison data can be applied later.
    pub fn from_manual(project_code: String) -> Self {
        Self {
            project_code: project_code.trim().to_owned(),
            item_code: String::new(),
            item_name: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SheetImport {
    pub name: String,
    pub count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportBatch {
    pub items: Vec<ProjectItem>,
    pub sheets: Vec<SheetImport>,
}

pub type SaleImport = ImportBatch;
pub type QcImport = ImportBatch;
pub type ComparisonItems = HashMap<String, ProjectItem>;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ImportStats {
    pub source_count: usize,
    pub repeated_count: usize,
    pub new_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportPlan {
    /// Rows imported from the source list; the template input rows are replaced.
    pub items: Vec<ProjectItem>,
    pub stats: ImportStats,
    pub sheet_name: String,
    pub original_last_row: u32,
    pub first_new_row: u32,
    pub last_row: u32,
    pub inserted_rows: u32,
    /// Unused template input rows removed before the signature block.
    pub deleted_rows: u32,
    pub next_stt: u32,
}

/// Parse one code or several codes separated by commas, semicolons, or line breaks.
pub fn parse_manual_codes(input: &str) -> Vec<String> {
    input
        .split(|character| matches!(character, ',' | ';' | '\n' | '\r'))
        .map(str::trim)
        .filter(|code| !code.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}

pub fn manual_items(input: &str) -> Vec<ProjectItem> {
    parse_manual_codes(input)
        .into_iter()
        .map(ProjectItem::from_manual)
        .collect()
}

pub fn normalize_code(value: &str) -> String {
    value.trim().to_uppercase()
}

fn read_sale_book(path: &Path) -> Result<Spreadsheet, String> {
    xlsx::read(path)
        .map_err(|error| format!("Không đọc được file Sale '{}': {error:?}", path.display()))
}

fn read_qc_book(path: &Path) -> Result<Spreadsheet, String> {
    xlsx::read(path)
        .map_err(|error| format!("Không đọc được file QC '{}': {error:?}", path.display()))
}

fn select_sheets<'a>(
    book: &'a Spreadsheet,
    selected_sheets: &[String],
    source_label: &str,
) -> Result<Vec<&'a Worksheet>, String> {
    if selected_sheets.is_empty() {
        return Err(format!(
            "Hãy chọn ít nhất một sheet trong file {source_label}."
        ));
    }

    let selected: HashSet<String> = selected_sheets.iter().cloned().collect();
    let mut found = HashSet::new();
    let mut sheets = Vec::new();
    for sheet in book.get_sheet_collection().iter() {
        let sheet_name = sheet.get_name();
        if selected.contains(sheet_name) {
            found.insert(sheet_name.to_owned());
            sheets.push(sheet);
        }
    }

    for name in selected_sheets {
        if !found.contains(name) {
            return Err(format!(
                "Không tìm thấy sheet '{name}' trong file {source_label}."
            ));
        }
    }
    Ok(sheets)
}

pub fn read_sale_sheet_options(path: &Path) -> Result<Vec<SheetImport>, String> {
    let book = read_sale_book(path)?;
    let options = collect_sale_sheet_options(&book);
    if options.is_empty() {
        Err("File Sale không có sheet nào.".to_owned())
    } else {
        Ok(options)
    }
}

pub fn read_sale_items(path: &Path, selected_sheets: &[String]) -> Result<SaleImport, String> {
    let book = read_sale_book(path)?;
    collect_sale_items(&book, selected_sheets)
}

pub fn read_qc_sheet_options(path: &Path) -> Result<Vec<SheetImport>, String> {
    let book = read_qc_book(path)?;
    let options = collect_qc_sheet_options(&book);
    if options.is_empty() {
        Err("File QC không có sheet nào.".to_owned())
    } else {
        Ok(options)
    }
}

pub fn read_qc_items(path: &Path, selected_sheets: &[String]) -> Result<QcImport, String> {
    let book = read_qc_book(path)?;
    collect_qc_items(&book, selected_sheets)
}

pub fn read_comparison_items(path: &Path) -> Result<ComparisonItems, String> {
    let mut book = open_workbook_auto(path).map_err(|error| {
        format!(
            "Không đọc được file so sánh '{}': {error:?}",
            path.display()
        )
    })?;
    let sheet_name = book
        .sheet_names()
        .into_iter()
        .find(|name| name.trim() == COMPARISON_SHEET_NAME)
        .ok_or_else(|| {
            format!("Không tìm thấy sheet '{COMPARISON_SHEET_NAME}' trong file so sánh.")
        })?;
    let range = book.worksheet_range(&sheet_name).map_err(|error| {
        format!(
            "Không đọc được sheet '{COMPARISON_SHEET_NAME}' trong '{}': {error:?}",
            path.display()
        )
    })?;

    let mut items = ComparisonItems::new();
    for row in range.rows().skip((COMPARISON_FIRST_ROW - 1) as usize) {
        let code = comparison_cell_text(row.get(COMPARISON_PROJECT_CODE_COLUMN as usize - 1));
        let item_name = comparison_cell_text(row.get(COMPARISON_ITEM_NAME_COLUMN as usize - 1));
        insert_comparison_item(&mut items, code, item_name);
    }
    ensure_comparison_items(items)
}

fn comparison_cell_text(cell: Option<&Data>) -> String {
    match cell {
        Some(Data::String(value)) => value.trim().to_owned(),
        Some(Data::Empty) | None => String::new(),
        Some(value) => value.to_string().trim().to_owned(),
    }
}

fn insert_comparison_item(items: &mut ComparisonItems, code: String, item_name: String) {
    let code = code.trim().to_owned();
    // Row 5 and similar placeholder rows contain '-' rather than a project code.
    if code.is_empty() || code == "-" {
        return;
    }
    let item = ProjectItem::from_comparison(code.clone(), item_name);
    // Keep the first occurrence if the supplied workbook contains a duplicate code.
    items.entry(normalize_code(&code)).or_insert(item);
}

fn ensure_comparison_items(items: ComparisonItems) -> Result<ComparisonItems, String> {
    if items.is_empty() {
        Err(format!(
            "Không tìm thấy mã dự án ở cột B từ dòng {COMPARISON_FIRST_ROW} trở xuống trong sheet '{COMPARISON_SHEET_NAME}'."
        ))
    } else {
        Ok(items)
    }
}

#[cfg(test)]
pub fn collect_comparison_items(book: &Spreadsheet) -> Result<ComparisonItems, String> {
    let sheet = book
        .get_sheet_collection()
        .iter()
        .find(|sheet| sheet.get_name().trim() == COMPARISON_SHEET_NAME)
        .ok_or_else(|| {
            format!("Không tìm thấy sheet '{COMPARISON_SHEET_NAME}' trong file so sánh.")
        })?;

    let mut items = ComparisonItems::new();
    for row in COMPARISON_FIRST_ROW..=sheet.get_highest_row() {
        let code = sheet
            .get_value((COMPARISON_PROJECT_CODE_COLUMN, row))
            .trim()
            .to_owned();
        let item_name = sheet
            .get_value((COMPARISON_ITEM_NAME_COLUMN, row))
            .trim()
            .to_owned();
        insert_comparison_item(&mut items, code, item_name);
    }
    ensure_comparison_items(items)
}

/// Apply comparison data to manual/QC items. D always receives the 55 prefix
/// once a comparison workbook is selected; E is filled only for a matching code.
pub fn apply_comparison_items(items: &mut [ProjectItem], comparison: &ComparisonItems) -> usize {
    let mut matched = 0;
    for item in items {
        item.item_code = format!("{ITEM_CODE_PREFIX}{}", item.project_code);
        item.item_name.clear();
        if let Some(reference) = comparison.get(&normalize_code(&item.project_code)) {
            item.item_name = reference.item_name.clone();
            matched += 1;
        }
    }
    matched
}

fn collect_sheet_items(sheet: &Worksheet) -> Vec<ProjectItem> {
    let mut items = Vec::new();
    for row in FIRST_SALE_ROW..=sheet.get_highest_row() {
        let code = sheet
            .get_value((PROJECT_CODE_COLUMN, row))
            .trim()
            .to_owned();
        if code.is_empty() {
            continue;
        }
        let item_name = sheet
            .get_value((SALE_ITEM_NAME_COLUMN, row))
            .trim()
            .to_owned();
        items.push(ProjectItem::from_sale(code, item_name));
    }
    items
}

pub fn collect_sale_sheet_options(book: &Spreadsheet) -> Vec<SheetImport> {
    book.get_sheet_collection()
        .iter()
        .map(|sheet| SheetImport {
            name: sheet.get_name().to_owned(),
            count: collect_sheet_items(sheet).len(),
        })
        .collect()
}

pub fn collect_sale_items(
    book: &Spreadsheet,
    selected_sheets: &[String],
) -> Result<SaleImport, String> {
    let sheets = select_sheets(book, selected_sheets, "Sale")?;
    let mut result = SaleImport {
        items: Vec::new(),
        sheets: Vec::new(),
    };

    for sheet in sheets {
        let sheet_name = sheet.get_name();
        let items = collect_sheet_items(sheet);
        let count = items.len();
        result.items.extend(items);
        result.sheets.push(SheetImport {
            name: sheet_name.to_owned(),
            count,
        });
    }

    if result.items.is_empty() {
        return Err(format!(
            "Không tìm thấy mã dự án ở cột K từ dòng {FIRST_SALE_ROW} trở xuống trong các sheet đã chọn."
        ));
    }
    Ok(result)
}

pub fn collect_qc_sheet_options(book: &Spreadsheet) -> Vec<SheetImport> {
    book.get_sheet_collection()
        .iter()
        .map(|sheet| SheetImport {
            name: sheet.get_name().to_owned(),
            count: 1,
        })
        .collect()
}

pub fn collect_qc_items(
    book: &Spreadsheet,
    selected_sheets: &[String],
) -> Result<QcImport, String> {
    let sheets = select_sheets(book, selected_sheets, "QC")?;
    let mut result = QcImport {
        items: Vec::new(),
        sheets: Vec::new(),
    };

    for sheet in sheets {
        let sheet_name = sheet.get_name().trim().to_owned();
        if sheet_name.is_empty() {
            return Err("Tên sheet QC không được để trống.".to_owned());
        }
        result.items.push(ProjectItem::from_qc_sheet(sheet_name));
        result.sheets.push(SheetImport {
            name: sheet.get_name().to_owned(),
            count: 1,
        });
    }

    if result.items.is_empty() {
        return Err("File QC không có sheet nào để lấy tên dự án.".to_owned());
    }
    Ok(result)
}

pub fn load_template(template_path: Option<&Path>) -> Result<Spreadsheet, String> {
    match template_path {
        Some(path) => xlsx::read(path)
            .map_err(|error| format!("Không đọc được mẫu '{}': {error:?}", path.display())),
        None => xlsx::read_reader(Cursor::new(EMBEDDED_TEMPLATE), true)
            .map_err(|error| format!("Không đọc được mẫu tích hợp: {error:?}")),
    }
}

fn find_data_end_row(sheet: &Worksheet) -> Result<u32, String> {
    for row in FIRST_DATA_ROW..=sheet.get_highest_row() {
        let is_signature_row = (1..=11).any(|column| {
            let value = sheet.get_value((column, row));
            value.contains("Phụ trách bộ phận")
                || value.contains("Người lập phiếu")
                || value.contains("Thủ kho")
        });
        if is_signature_row {
            return row
                .checked_sub(1)
                .filter(|last_row| *last_row >= FIRST_DATA_ROW)
                .ok_or_else(|| "Không xác định được vùng nhập liệu từ dòng 13.".to_owned());
        }
    }
    Err("Không tìm thấy dòng ký tên để xác định vùng nhập liệu.".to_owned())
}

fn plan_from_book(book: &Spreadsheet, items: &[ProjectItem]) -> Result<ImportPlan, String> {
    if items.is_empty() {
        return Err("Danh sách mã dự án đang trống.".to_owned());
    }
    let sheet = book
        .get_sheet(&0)
        .ok_or_else(|| "Mẫu Excel không có sheet nào.".to_owned())?;
    let sheet_name = sheet.get_name().to_owned();
    let original_last_row = find_data_end_row(sheet)?;

    let mut stats = ImportStats {
        source_count: items.len(),
        ..ImportStats::default()
    };
    let mut seen = HashSet::new();
    let mut new_items = Vec::new();
    for item in items {
        let normalized = normalize_code(&item.project_code);
        if normalized.is_empty() {
            continue;
        }
        if !seen.insert(normalized) {
            stats.repeated_count += 1;
            continue;
        }
        new_items.push(item.clone());
    }
    stats.new_count = new_items.len();
    if new_items.is_empty() {
        return Err("Không có mã dự án hợp lệ trong danh sách nhập.".to_owned());
    }

    // Template project rows are replaced; source rows always start at row 13.
    let first_new_row = FIRST_DATA_ROW;
    let required_last_row = first_new_row + new_items.len() as u32 - 1;
    let inserted_rows = required_last_row.saturating_sub(original_last_row);
    let deleted_rows = original_last_row.saturating_sub(required_last_row);

    Ok(ImportPlan {
        items: new_items,
        stats,
        sheet_name,
        original_last_row,
        first_new_row,
        last_row: required_last_row,
        inserted_rows,
        deleted_rows,
        next_stt: 1,
    })
}

/// Calculate source rows and layout; template project rows are replaced.
pub fn plan_import(
    template_path: Option<&Path>,
    items: &[ProjectItem],
) -> Result<ImportPlan, String> {
    let book = load_template(template_path)?;
    plan_from_book(&book, items)
}

fn clear_cell(sheet: &mut Worksheet, column: u32, row: u32) {
    sheet.get_cell_value_mut((column, row)).set_blank();
}

fn set_string(sheet: &mut Worksheet, column: u32, row: u32, value: &str) {
    sheet
        .get_cell_value_mut((column, row))
        .set_value_string(value.to_owned());
}

fn add_list_validation(sheet: &mut Worksheet, range: String, values: &[&str]) {
    let mut validation = DataValidation::default();
    validation
        .set_type(DataValidationValues::List)
        .set_allow_blank(true)
        .set_show_error_message(true)
        .set_error_title("Giá trị không hợp lệ")
        .set_error_message("Hãy chọn một giá trị trong danh sách.")
        .set_formula1(format!("\"{}\"", values.join(",")));
    validation.get_sequence_of_references_mut().set_sqref(range);

    if sheet.get_data_validations().is_none() {
        sheet.set_data_validations(DataValidations::default());
    }
    if let Some(validations) = sheet.get_data_validations_mut() {
        validations.add_data_validation_list(validation);
    }
}

fn add_input_validations(sheet: &mut Worksheet, last_row: u32) {
    add_list_validation(
        sheet,
        format!("G{FIRST_DATA_ROW}:G{last_row}"),
        &["1", "2", "3", "4", "5"],
    );
    add_list_validation(
        sheet,
        format!("I{FIRST_DATA_ROW}:I{last_row}"),
        &[DEFAULT_MATERIAL_STATUS, "Bất thường", "Chưa hoàn thành"],
    );
    add_list_validation(
        sheet,
        format!("K{FIRST_DATA_ROW}:K{last_row}"),
        &["STI", "PMA", "FBT", "MKAC", "Trung Hưng"],
    );
}

fn apply_plan(book: &mut Spreadsheet, plan: &ImportPlan) -> Result<(), String> {
    let row_height = book
        .get_sheet(&0)
        .and_then(|sheet| sheet.get_row_dimension(&plan.original_last_row))
        .map(|row| *row.get_height());

    // Clear the original input range before changing row indexes. Otherwise a
    // removal can make this loop erase signature rows that moved upward.
    {
        let sheet = book
            .get_sheet_mut(&0)
            .ok_or_else(|| "Mẫu Excel không có sheet nào.".to_owned())?;
        for row in FIRST_DATA_ROW..=plan.original_last_row {
            for column in 3..=11 {
                clear_cell(sheet, column, row);
            }
        }
    }

    if plan.inserted_rows > 0 {
        book.insert_new_row(
            &plan.sheet_name,
            &(plan.original_last_row + 1),
            &plan.inserted_rows,
        );
    } else if plan.deleted_rows > 0 {
        book.remove_row(&plan.sheet_name, &(plan.last_row + 1), &plan.deleted_rows);
    }

    let sheet = book
        .get_sheet_mut(&0)
        .ok_or_else(|| "Mẫu Excel không có sheet nào.".to_owned())?;
    if plan.inserted_rows > 0 {
        for row in (plan.original_last_row + 1)..=(plan.original_last_row + plan.inserted_rows) {
            sheet.copy_row_styling(&plan.original_last_row, &row, Some(&1), Some(&11));
            if let Some(height) = row_height {
                sheet.get_row_dimension_mut(&row).set_height(height);
            }
        }
    }

    for (index, item) in plan.items.iter().enumerate() {
        let row = plan.first_new_row + index as u32;
        // Do not leave stale values in a previously blank or inserted row.
        for column in 3..=11 {
            clear_cell(sheet, column, row);
        }
        sheet
            .get_cell_value_mut((3, row))
            .set_value_number((plan.next_stt + index as u32) as f64);
        set_string(sheet, 4, row, &item.item_code);
        set_string(sheet, 5, row, &item.item_name);
        set_string(sheet, 6, row, DEFAULT_UNIT);
        set_string(sheet, 9, row, DEFAULT_MATERIAL_STATUS);
        // G defaults to 1 and retains its dropdown; K remains editable and blank.
        set_string(sheet, 7, row, "1");
        set_string(sheet, TARGET_COLUMN, row, &item.project_code);
        clear_cell(sheet, 10, row); // J: editable and blank by default.
    }

    add_input_validations(sheet, plan.last_row);
    Ok(())
}

/// Load a fresh template and replace its project rows with unique source projects.
pub fn create_filled_workbook(
    template_path: Option<&Path>,
    items: &[ProjectItem],
) -> Result<(Spreadsheet, ImportPlan), String> {
    if items.is_empty() {
        return Err("Danh sách mã dự án đang trống.".to_owned());
    }
    let mut book = load_template(template_path)?;
    let plan = plan_from_book(&book, items)?;
    apply_plan(&mut book, &plan)?;
    Ok((book, plan))
}

fn normalized_path(path: &Path) -> PathBuf {
    if let Ok(path) = fs::canonicalize(path) {
        return path;
    }
    if let (Some(parent), Some(file_name)) = (path.parent(), path.file_name()) {
        if let Ok(parent) = fs::canonicalize(parent) {
            return parent.join(file_name);
        }
    }
    path.to_path_buf()
}

fn write_workbook(book: &Spreadsheet, output: &Path) -> Result<(), String> {
    let file_name = output
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| "Tên file kết quả không hợp lệ.".to_owned())?;
    let temporary = output.with_file_name(format!(".{file_name}.{}.tmp.xlsx", std::process::id()));
    if temporary.exists() {
        fs::remove_file(&temporary).map_err(|error| format!("Không xóa được file tạm: {error}"))?;
    }

    xlsx_writer::write(book, &temporary)
        .map_err(|error| format!("Không ghi được file Excel: {error:?}"))?;
    let copy_result = fs::copy(&temporary, output).map(|_| ());
    let _ = fs::remove_file(&temporary);
    copy_result.map_err(|error| format!("Không lưu được file '{}': {error}", output.display()))
}

pub fn save_filled_workbook(
    template_path: Option<&Path>,
    source_path: Option<&Path>,
    items: &[ProjectItem],
    output: &Path,
) -> Result<ImportPlan, String> {
    if let Some(template) = template_path {
        if normalized_path(template) == normalized_path(output) {
            return Err("Không được ghi đè file mẫu. Hãy chọn tên file kết quả khác.".to_owned());
        }
    }
    if let Some(source) = source_path {
        if normalized_path(source) == normalized_path(output) {
            return Err(
                "Không được ghi đè file nguồn (Sale/QC). Hãy chọn tên file kết quả khác."
                    .to_owned(),
            );
        }
    }

    let (book, plan) = create_filled_workbook(template_path, items)?;
    write_workbook(&book, output)?;
    Ok(plan)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_manual_codes_and_trims_whitespace() {
        assert_eq!(
            parse_manual_codes(" AUTM1, AUTM2;;\nAUTM3\r\n, ,"),
            vec!["AUTM1", "AUTM2", "AUTM3"]
        );
        let items = manual_items("AUTM1, AUTM2");
        assert_eq!(items[0].project_code, "AUTM1");
        assert!(items[0].item_code.is_empty());
        assert!(items[0].item_name.is_empty());
    }

    #[test]
    fn collects_sale_items_from_columns_k_and_l() {
        let mut book = umya_spreadsheet::new_file();
        let sheet = book.get_sheet_mut(&0).unwrap();
        sheet.set_name("Sale");
        sheet
            .get_cell_value_mut((PROJECT_CODE_COLUMN, 5))
            .set_value_string(" AUTM1 ");
        sheet
            .get_cell_value_mut((SALE_ITEM_NAME_COLUMN, 5))
            .set_value_string(" Tên hàng 1 ");
        sheet
            .get_cell_value_mut((PROJECT_CODE_COLUMN, 6))
            .set_blank();
        sheet
            .get_cell_value_mut((PROJECT_CODE_COLUMN, 7))
            .set_value_string("AUTM2");
        sheet
            .get_cell_value_mut((SALE_ITEM_NAME_COLUMN, 7))
            .set_value_string("Tên hàng 2");

        let selected = vec!["Sale".to_owned()];
        let imported = collect_sale_items(&book, &selected).unwrap();
        assert_eq!(imported.items.len(), 2);
        assert_eq!(imported.items[0].project_code, "AUTM1");
        assert_eq!(imported.items[0].item_code, "55AUTM1");
        assert_eq!(imported.items[0].item_name, "Tên hàng 1");
        assert_eq!(imported.items[1].item_code, "55AUTM2");
        assert_eq!(imported.sheets[0].count, 2);
    }

    #[test]
    fn collects_only_selected_sale_sheets() {
        let mut book = umya_spreadsheet::new_file();
        {
            let sheet = book.get_sheet_mut(&0).unwrap();
            sheet.set_name("Sheet1");
            sheet
                .get_cell_value_mut((PROJECT_CODE_COLUMN, 5))
                .set_value_string("A1");
            sheet
                .get_cell_value_mut((SALE_ITEM_NAME_COLUMN, 5))
                .set_value_string("Tên A1");
        }
        book.new_sheet("Sheet2").unwrap();
        {
            let sheet = book.get_sheet_mut(&1).unwrap();
            sheet
                .get_cell_value_mut((PROJECT_CODE_COLUMN, 5))
                .set_value_string("B1");
            sheet
                .get_cell_value_mut((SALE_ITEM_NAME_COLUMN, 5))
                .set_value_string("Tên B1");
        }
        book.new_sheet("Sheet3").unwrap();
        {
            let sheet = book.get_sheet_mut(&2).unwrap();
            sheet
                .get_cell_value_mut((PROJECT_CODE_COLUMN, 5))
                .set_value_string("C1");
            sheet
                .get_cell_value_mut((SALE_ITEM_NAME_COLUMN, 5))
                .set_value_string("Tên C1");
        }

        let options = collect_sale_sheet_options(&book);
        assert_eq!(options.len(), 3);
        assert_eq!(options[0].name, "Sheet1");
        assert_eq!(options[0].count, 1);
        assert_eq!(options[1].name, "Sheet2");
        assert_eq!(options[2].name, "Sheet3");

        let selected = vec!["Sheet1".to_owned(), "Sheet3".to_owned()];
        let imported = collect_sale_items(&book, &selected).unwrap();
        assert_eq!(imported.items.len(), 2);
        assert_eq!(imported.items[0].project_code, "A1");
        assert_eq!(imported.items[1].project_code, "C1");
        assert_eq!(imported.sheets.len(), 2);
        assert_eq!(imported.sheets[0].name, "Sheet1");
        assert_eq!(imported.sheets[1].name, "Sheet3");

        let one_sheet = collect_sale_items(&book, &["Sheet2".to_owned()]).unwrap();
        assert_eq!(one_sheet.items.len(), 1);
        assert_eq!(one_sheet.items[0].project_code, "B1");
        assert_eq!(one_sheet.sheets[0].name, "Sheet2");

        let error = collect_sale_items(&book, &[]).unwrap_err();
        assert!(error.contains("ít nhất một sheet"));
        let error = collect_sale_items(&book, &["Missing".to_owned()]).unwrap_err();
        assert!(error.contains("Không tìm thấy sheet"));
    }

    #[test]
    fn collects_qc_projects_from_selected_sheet_names() {
        let mut book = umya_spreadsheet::new_file();
        book.get_sheet_mut(&0).unwrap().set_name(" AUTM1 ");
        book.new_sheet("AUTM2").unwrap();
        book.new_sheet("AUTM3").unwrap();

        let options = collect_qc_sheet_options(&book);
        assert_eq!(options.len(), 3);
        assert_eq!(options[0].name, " AUTM1 ");
        assert!(options.iter().all(|sheet| sheet.count == 1));

        let imported =
            collect_qc_items(&book, &[" AUTM1 ".to_owned(), "AUTM3".to_owned()]).unwrap();
        assert_eq!(imported.items.len(), 2);
        assert_eq!(imported.items[0].project_code, "AUTM1");
        assert_eq!(imported.items[1].project_code, "AUTM3");
        assert!(imported.items.iter().all(|item| item.item_code.is_empty()));
        assert!(imported.items.iter().all(|item| item.item_name.is_empty()));
        assert_eq!(imported.sheets.len(), 2);
        assert_eq!(imported.sheets[0].name, " AUTM1 ");
        assert_eq!(imported.sheets[1].name, "AUTM3");

        let one_sheet = collect_qc_items(&book, &["AUTM2".to_owned()]).unwrap();
        assert_eq!(one_sheet.items.len(), 1);
        assert_eq!(one_sheet.items[0].project_code, "AUTM2");
        assert_eq!(one_sheet.sheets[0].count, 1);
    }

    #[test]
    fn qc_selection_validates_sheet_names() {
        let mut book = umya_spreadsheet::new_file();
        book.get_sheet_mut(&0).unwrap().set_name("AUTM1");

        let error = collect_qc_items(&book, &[]).unwrap_err();
        assert!(error.contains("ít nhất một sheet"));
        let error = collect_qc_items(&book, &["Missing".to_owned()]).unwrap_err();
        assert!(error.contains("Không tìm thấy sheet"));
        assert!(error.contains("QC"));
    }

    #[test]
    fn collects_comparison_items_from_columns_b_and_ae() {
        let mut book = umya_spreadsheet::new_file();
        let sheet = book.get_sheet_mut(&0).unwrap();
        sheet.set_name(COMPARISON_SHEET_NAME);
        sheet
            .get_cell_value_mut((COMPARISON_PROJECT_CODE_COLUMN, 5))
            .set_value_string("-");
        sheet
            .get_cell_value_mut((COMPARISON_ITEM_NAME_COLUMN, 5))
            .set_value_string("Dòng placeholder");
        sheet
            .get_cell_value_mut((COMPARISON_PROJECT_CODE_COLUMN, 6))
            .set_value_string(" AUTM1 ");
        sheet
            .get_cell_value_mut((COMPARISON_ITEM_NAME_COLUMN, 6))
            .set_value_string(" Tên từ AE ");
        sheet
            .get_cell_value_mut((COMPARISON_PROJECT_CODE_COLUMN, 7))
            .set_value_string("AUTM2");
        sheet
            .get_cell_value_mut((COMPARISON_ITEM_NAME_COLUMN, 7))
            .set_value_string("Tên thứ hai");
        sheet
            .get_cell_value_mut((COMPARISON_PROJECT_CODE_COLUMN, 8))
            .set_value_string("autm1");
        sheet
            .get_cell_value_mut((COMPARISON_ITEM_NAME_COLUMN, 8))
            .set_value_string("Dòng trùng bị bỏ qua");

        let items = collect_comparison_items(&book).unwrap();
        assert_eq!(items.len(), 2);
        assert_eq!(items["AUTM1"].item_code, "55AUTM1");
        assert_eq!(items["AUTM1"].item_name, "Tên từ AE");
        assert_eq!(items["AUTM2"].item_name, "Tên thứ hai");

        let error = collect_comparison_items(&umya_spreadsheet::new_file()).unwrap_err();
        assert!(error.contains(COMPARISON_SHEET_NAME));
    }

    #[test]
    fn applies_comparison_to_manual_and_qc_items() {
        let mut book = umya_spreadsheet::new_file();
        let sheet = book.get_sheet_mut(&0).unwrap();
        sheet.set_name(COMPARISON_SHEET_NAME);
        sheet
            .get_cell_value_mut((COMPARISON_PROJECT_CODE_COLUMN, 6))
            .set_value_string("AUTM1");
        sheet
            .get_cell_value_mut((COMPARISON_ITEM_NAME_COLUMN, 6))
            .set_value_string("Tên so sánh");
        let comparison = collect_comparison_items(&book).unwrap();
        let mut items = vec![
            ProjectItem::from_manual("AUTM1".to_owned()),
            ProjectItem::from_qc_sheet("AUTM2".to_owned()),
            ProjectItem::from_manual("UNKNOWN".to_owned()),
        ];

        let matched = apply_comparison_items(&mut items, &comparison);
        assert_eq!(matched, 1);
        assert_eq!(items[0].item_code, "55AUTM1");
        assert_eq!(items[0].item_name, "Tên so sánh");
        assert_eq!(items[1].item_code, "55AUTM2");
        assert!(items[1].item_name.is_empty());
        assert_eq!(items[2].item_code, "55UNKNOWN");
        assert!(items[2].item_name.is_empty());

        let (book, plan) = create_filled_workbook(None, &items).unwrap();
        let sheet = book.get_sheet(&0).unwrap();
        let row = plan.first_new_row;
        assert_eq!(sheet.get_value((4, row)), "55AUTM1");
        assert_eq!(sheet.get_value((5, row)), "Tên so sánh");
        assert_eq!(sheet.get_value((6, row)), "pcs");
        assert_eq!(sheet.get_value((9, row)), "Bình thường");
        assert_eq!(sheet.get_value((7, row)), "1");
        assert!(sheet.get_value((10, row)).is_empty());
    }

    #[test]
    fn writes_qc_project_without_item_details() {
        let items = vec![ProjectItem::from_qc_sheet(" AUTM_QC ".to_owned())];
        let (book, plan) = create_filled_workbook(None, &items).unwrap();
        let sheet = book.get_sheet(&0).unwrap();
        let row = plan.first_new_row;

        assert_eq!(sheet.get_value((TARGET_COLUMN, row)), "AUTM_QC");
        assert!(sheet.get_value((4, row)).is_empty());
        assert!(sheet.get_value((5, row)).is_empty());
    }

    #[test]
    fn filters_repeated_projects_and_starts_at_first_data_row() {
        let items = vec![
            ProjectItem::from_sale(" AUTM260424 ".to_owned(), "Đã có".to_owned()),
            ProjectItem::from_sale("AUTMNEW1".to_owned(), "Mới 1".to_owned()),
            ProjectItem::from_sale(" autmnew1 ".to_owned(), "Trùng".to_owned()),
            ProjectItem::from_sale("AUTMNEW2".to_owned(), "Mới 2".to_owned()),
        ];
        let plan = plan_import(None, &items).unwrap();
        assert_eq!(plan.stats.source_count, 4);
        assert_eq!(plan.stats.repeated_count, 1);
        assert_eq!(plan.stats.new_count, 3);
        assert_eq!(plan.items[0].project_code, "AUTM260424");
        assert_eq!(plan.items[1].project_code, "AUTMNEW1");
        assert_eq!(plan.items[2].project_code, "AUTMNEW2");
        assert_eq!(plan.first_new_row, 13);
        assert_eq!(plan.last_row, 15);
        assert_eq!(plan.inserted_rows, 0);
        assert_eq!(plan.deleted_rows, 16);
        assert_eq!(plan.next_stt, 1);
    }

    #[test]
    fn replaces_existing_template_rows_with_source_rows() {
        let items = vec![
            ProjectItem::from_sale("AUTM260424".to_owned(), "Đã có".to_owned()),
            ProjectItem::from_sale("AUTMNEW1".to_owned(), "Tên mới 1".to_owned()),
            ProjectItem::from_sale("AUTMNEW2".to_owned(), "Tên mới 2".to_owned()),
        ];
        let (book, plan) = create_filled_workbook(None, &items).unwrap();
        let sheet = book.get_sheet(&0).unwrap();

        assert_eq!(plan.stats.new_count, 3);
        assert_eq!(sheet.get_value((TARGET_COLUMN, 13)), "AUTM260424");
        assert_eq!(sheet.get_value((4, 13)), "55AUTM260424");
        assert_eq!(sheet.get_value((TARGET_COLUMN, 14)), "AUTMNEW1");
        assert_eq!(sheet.get_value((4, 14)), "55AUTMNEW1");
        assert_eq!(sheet.get_value((5, 14)), "Tên mới 1");
        assert_eq!(sheet.get_value((6, 14)), "pcs");
        assert_eq!(sheet.get_value((7, 14)), "1");
        assert_eq!(sheet.get_value((9, 14)), "Bình thường");
        assert!(sheet.get_value((10, 14)).is_empty());
        assert_eq!(sheet.get_value((3, 14)), "2");
        assert_eq!(sheet.get_value((TARGET_COLUMN, 15)), "AUTMNEW2");
        assert_eq!(plan.deleted_rows, 16);
        assert!(sheet.get_value((2, 16)).contains("Phụ trách"));
    }

    #[test]
    fn adds_dropdown_validations_for_quantity_status_and_note() {
        let items = vec![ProjectItem::from_sale(
            "AUTMNEW1".to_owned(),
            "Tên mới".to_owned(),
        )];
        let (book, plan) = create_filled_workbook(None, &items).unwrap();
        let sheet = book.get_sheet(&0).unwrap();
        let validations = sheet.get_data_validations().unwrap();
        let list = validations.get_data_validation_list();
        assert_eq!(list.len(), 3);
        assert_eq!(list[0].get_type(), &DataValidationValues::List);
        assert_eq!(list[0].get_formula1(), "\"1,2,3,4,5\"");
        assert_eq!(
            list[0].get_sequence_of_references().get_sqref(),
            format!("G13:G{}", plan.last_row)
        );
        assert_eq!(
            list[1].get_formula1(),
            "\"Bình thường,Bất thường,Chưa hoàn thành\""
        );
        assert_eq!(list[2].get_formula1(), "\"STI,PMA,FBT,MKAC,Trung Hưng\"");
    }

    #[test]
    fn inserts_many_rows_before_signatures() {
        let items = (1..=25)
            .map(|number| {
                ProjectItem::from_sale(format!("CODE{number:02}"), format!("Tên {number}"))
            })
            .collect::<Vec<_>>();
        let (book, plan) = create_filled_workbook(None, &items).unwrap();
        let sheet = book.get_sheet(&0).unwrap();

        assert_eq!(plan.inserted_rows, 6);
        assert_eq!(plan.deleted_rows, 0);
        assert_eq!(plan.last_row, 37);
        assert_eq!(sheet.get_value((TARGET_COLUMN, 37)), "CODE25");
        assert!(sheet.get_value((2, 38)).contains("Phụ trách"));
    }

    #[test]
    fn refuses_to_overwrite_source() {
        let path = std::env::temp_dir().join("phieu_nhap_kho_source_guard.xlsx");
        let items = vec![ProjectItem::from_manual("AUTM1".to_owned())];
        let error = save_filled_workbook(None, Some(&path), &items, &path).unwrap_err();
        assert!(error.contains("file nguồn"));
    }
}
