use std::fs::File;
use std::io::Write;
use std::path::Path;

use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::tempdir;
use zip::write::SimpleFileOptions;

#[test]
fn lists_sheets_from_xlsx() {
    let dir = tempdir().unwrap();
    let workbook = dir.path().join("sample.xlsx");
    create_minimal_xlsx(&workbook, &[("Sheet1", &[["name", "amount"], ["a", "10"]])]);

    let mut cmd = Command::cargo_bin("xl2data").unwrap();
    cmd.args(["-f", workbook.to_str().unwrap(), "--list-sheets"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Sheet1"));
}

#[test]
fn extracts_sheet_to_csv() {
    let dir = tempdir().unwrap();
    let workbook = dir.path().join("sample.xlsx");
    let output = dir.path().join("out.csv");
    create_minimal_xlsx(
        &workbook,
        &[("Sheet1", &[[" name ", "amount"], ["a", "10"]])],
    );

    let mut cmd = Command::cargo_bin("xl2data").unwrap();
    cmd.args([
        "-f",
        workbook.to_str().unwrap(),
        "--sheet",
        "Sheet1",
        "-o",
        output.to_str().unwrap(),
        "--trim-headers",
    ])
    .assert()
    .success();

    let csv = std::fs::read_to_string(output).unwrap();
    assert!(csv.contains("name,amount"));
    assert!(csv.contains("a,10"));
}

#[test]
fn extracts_sheet_to_parquet() {
    let dir = tempdir().unwrap();
    let workbook = dir.path().join("sample.xlsx");
    let output = dir.path().join("out.parquet");
    create_minimal_xlsx(&workbook, &[("Sheet1", &[["name", "amount"], ["a", "10"]])]);

    let mut cmd = Command::cargo_bin("xl2data").unwrap();
    cmd.args([
        "-f",
        workbook.to_str().unwrap(),
        "--sheet",
        "Sheet1",
        "-o",
        output.to_str().unwrap(),
    ])
    .assert()
    .success();

    assert!(output.exists());
    assert!(std::fs::metadata(output).unwrap().len() > 0);
}

#[test]
fn config_file_can_drive_extraction() {
    let dir = tempdir().unwrap();
    let workbook = dir.path().join("sample.xlsx");
    let output = dir.path().join("from_config.csv");
    let config = dir.path().join("xl2data.toml");
    create_minimal_xlsx(
        &workbook,
        &[("Sheet1", &[[" name ", "amount"], ["a", "10"]])],
    );

    std::fs::write(
        &config,
        format!(
            r#"
file = "{}"
output = "{}"
sheets = ["Sheet1"]
trim_headers = true
"#,
            workbook.display().to_string().replace('\\', "\\\\"),
            output.display().to_string().replace('\\', "\\\\")
        ),
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("xl2data").unwrap();
    cmd.args(["--config", config.to_str().unwrap()])
        .assert()
        .success();

    let csv = std::fs::read_to_string(output).unwrap();
    assert!(csv.contains("name,amount"));
}

#[test]
fn missing_sheet_is_clear_validation_error() {
    let dir = tempdir().unwrap();
    let workbook = dir.path().join("sample.xlsx");
    create_minimal_xlsx(&workbook, &[("Sheet1", &[["name", "amount"], ["a", "10"]])]);

    let mut cmd = Command::cargo_bin("xl2data").unwrap();
    cmd.args([
        "-f",
        workbook.to_str().unwrap(),
        "--sheet",
        "Missing",
        "-o",
        dir.path().join("out.csv").to_str().unwrap(),
    ])
    .assert()
    .code(2)
    .stderr(predicate::str::contains("sheet not found: Missing"));
}

#[test]
fn multiple_sheets_require_output_directory() {
    let dir = tempdir().unwrap();
    let workbook = dir.path().join("multi.xlsx");
    create_minimal_xlsx(
        &workbook,
        &[
            ("Sheet1", &[["name", "amount"], ["a", "10"]]),
            ("Sheet2", &[["name", "amount"], ["b", "20"]]),
        ],
    );

    let mut cmd = Command::cargo_bin("xl2data").unwrap();
    cmd.args([
        "-f",
        workbook.to_str().unwrap(),
        "--sheet",
        "Sheet1",
        "--sheet",
        "Sheet2",
        "-o",
        dir.path().join("out.csv").to_str().unwrap(),
    ])
    .assert()
    .code(2)
    .stderr(predicate::str::contains(
        "when extracting multiple sheets, --output must be a directory",
    ));
}

#[test]
fn skip_empty_rows_omits_blank_rows() {
    let dir = tempdir().unwrap();
    let workbook = dir.path().join("empty_rows.xlsx");
    let output = dir.path().join("out.csv");
    create_minimal_xlsx(
        &workbook,
        &[("Sheet1", &[["name", "amount"], ["", ""], ["a", "10"]])],
    );

    let mut cmd = Command::cargo_bin("xl2data").unwrap();
    cmd.args([
        "-f",
        workbook.to_str().unwrap(),
        "--sheet",
        "Sheet1",
        "-o",
        output.to_str().unwrap(),
        "--skip-empty-rows",
    ])
    .assert()
    .success();

    let csv = std::fs::read_to_string(output).unwrap();
    assert!(!csv.contains("\n,\n"));
    assert!(csv.contains("a,10"));
}

fn create_minimal_xlsx(path: &Path, sheets: &[(&str, &[[&str; 2]])]) {
    let file = File::create(path).unwrap();
    let mut zip = zip::ZipWriter::new(file);
    let options = SimpleFileOptions::default();

    zip.start_file("[Content_Types].xml", options).unwrap();
    let content_types = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
<Default Extension="xml" ContentType="application/xml"/>
<Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>
{}
</Types>"#,
        (1..=sheets.len())
            .map(|index| format!(
                r#"<Override PartName="/xl/worksheets/sheet{index}.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>"#
            ))
            .collect::<Vec<_>>()
            .join("\n")
    );
    zip.write_all(content_types.as_bytes()).unwrap();

    zip.add_directory("_rels/", options).unwrap();
    zip.start_file("_rels/.rels", options).unwrap();
    zip.write_all(
        br#"<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/>
</Relationships>"#,
    )
    .unwrap();

    zip.add_directory("xl/_rels/", options).unwrap();
    zip.start_file("xl/_rels/workbook.xml.rels", options)
        .unwrap();
    let workbook_rels = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
{}
</Relationships>"#,
        (1..=sheets.len())
            .map(|index| format!(
                r#"<Relationship Id="rId{index}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet{index}.xml"/>"#
            ))
            .collect::<Vec<_>>()
            .join("\n")
    );
    zip.write_all(workbook_rels.as_bytes()).unwrap();

    zip.add_directory("xl/", options).unwrap();
    zip.start_file("xl/workbook.xml", options).unwrap();
    write!(
        zip,
        r#"<?xml version="1.0" encoding="UTF-8"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
<sheets>{}</sheets>
</workbook>"#
,
        sheets
            .iter()
            .enumerate()
            .map(|(index, (name, _))| {
                let id = index + 1;
                format!(r#"<sheet name="{name}" sheetId="{id}" r:id="rId{id}"/>"#)
            })
            .collect::<Vec<_>>()
            .join("")
    )
    .unwrap();

    zip.add_directory("xl/worksheets/", options).unwrap();
    for (sheet_index, (_, rows)) in sheets.iter().enumerate() {
        zip.start_file(
            format!("xl/worksheets/sheet{}.xml", sheet_index + 1),
            options,
        )
        .unwrap();
        write!(
            zip,
            r#"<?xml version="1.0" encoding="UTF-8"?>
<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
<sheetData>"#
        )
        .unwrap();

        for (row_idx, row) in rows.iter().enumerate() {
            write!(zip, r#"<row r="{}">"#, row_idx + 1).unwrap();
            for (col_idx, value) in row.iter().enumerate() {
                let col = if col_idx == 0 { 'A' } else { 'B' };
                write!(
                    zip,
                    r#"<c r="{col}{}" t="inlineStr"><is><t>{}</t></is></c>"#,
                    row_idx + 1,
                    value
                )
                .unwrap();
            }
            zip.write_all(b"</row>").unwrap();
        }

        zip.write_all(b"</sheetData></worksheet>").unwrap();
    }
    zip.finish().unwrap();
}
