use std::fs;
use std::path::{Path, PathBuf};

use rayon::prelude::*;
use tracing::{debug, info, warn};

use crate::cli::Cli;
use crate::config::Settings;
use crate::errors::{io_error, Result, XlError};
use crate::excel::sheets::{resolve_sheet_selectors, ResolvedSheet};
use crate::excel::{list_sheet_names, read_sheet_range};
use crate::logging;
use crate::summary::{RunSummary, SheetSummary};
use crate::transform::headers::build_headers;
use crate::writers::write_rows;

pub fn run(cli: Cli) -> Result<()> {
    let settings = Settings::from_cli(&cli)?;
    logging::init(settings.verbose, settings.quiet);
    validate_input(&settings)?;

    let sheet_names = list_sheet_names(&settings.file)?;
    if settings.list_sheets {
        for (index, sheet) in sheet_names.iter().enumerate() {
            println!("{}\t{}", index + 1, sheet);
        }
        return Ok(());
    }

    let selected = resolve_sheet_selectors(&sheet_names, &settings.sheets)?;
    validate_output(&settings, selected.len())?;

    info!(
        sheets = selected.len(),
        format = ?settings.format,
        "starting extraction"
    );

    if settings.dry_run {
        print_dry_run(&settings, &selected)?;
        return Ok(());
    }

    if selected.len() > 1 && settings.threads > 1 {
        run_parallel(&settings, &selected)
    } else {
        run_sequential(&settings, &selected)
    }
}

fn run_sequential(settings: &Settings, selected: &[ResolvedSheet]) -> Result<()> {
    let mut summary = RunSummary::start();

    for sheet in selected {
        match extract_one(settings, sheet) {
            Ok(sheet_summary) => summary.push(sheet_summary),
            Err(error) if settings.continue_on_error => {
                summary.push_error(format!("{}: {error}", sheet.name));
                warn!(sheet = sheet.name, error = %error, "sheet extraction failed");
            }
            Err(error) => return Err(error),
        }
    }

    summary.print();
    Ok(())
}

fn run_parallel(settings: &Settings, selected: &[ResolvedSheet]) -> Result<()> {
    let mut summary = RunSummary::start();
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(settings.threads)
        .build()
        .map_err(|source| XlError::Validation(format!("invalid thread pool settings: {source}")))?;

    let summaries = pool.install(|| {
        selected
            .par_iter()
            .map(|sheet| (sheet.name.clone(), extract_one(settings, sheet)))
            .collect::<Vec<_>>()
    });

    for (sheet_name, result) in summaries {
        match result {
            Ok(sheet) => summary.push(sheet),
            Err(error) if settings.continue_on_error => {
                summary.push_error(format!("{sheet_name}: {error}"));
                warn!(sheet = sheet_name, error = %error, "sheet extraction failed");
            }
            Err(error) => return Err(error),
        }
    }
    summary.print();
    Ok(())
}

fn extract_one(settings: &Settings, sheet: &ResolvedSheet) -> Result<SheetSummary> {
    debug!(sheet = sheet.name, "reading sheet");
    let range = read_sheet_range(&settings.file, &sheet.name)?;
    let mut rows = range.rows();
    let mut warnings = Vec::new();
    let mut headers = match rows.next() {
        Some(header_row) => {
            let (headers, header_warnings) = build_headers(header_row, settings.trim_headers);
            warnings.extend(header_warnings);
            headers
        }
        None => {
            warnings.push("sheet is empty".to_string());
            vec!["column_1".to_string()]
        }
    };

    if headers.is_empty() {
        warnings.push("sheet has no usable headers; using column_1".to_string());
        headers.push("column_1".to_string());
    }

    for warning in &warnings {
        warn!(sheet = sheet.name, warning = warning.as_str());
    }

    let output = output_path(settings, &sheet.name)?;
    if let Some(parent) = output.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|source| io_error(parent, source))?;
        }
    }

    let written = write_rows(
        &headers,
        rows,
        &output,
        settings.format,
        settings.skip_empty_rows,
    )?;
    info!(sheet = sheet.name, rows = written, output = %output.display(), "wrote sheet");

    Ok(SheetSummary {
        sheet: sheet.name.clone(),
        rows: written,
        output: Some(output),
        warnings,
    })
}

fn validate_input(settings: &Settings) -> Result<()> {
    if settings.threads == 0 {
        return Err(XlError::Validation(
            "--threads must be greater than zero".to_string(),
        ));
    }

    if !settings.file.exists() {
        return Err(XlError::Validation(format!(
            "input file does not exist: {}",
            settings.file.display()
        )));
    }

    if !settings.file.is_file() {
        return Err(XlError::Validation(format!(
            "input path is not a file: {}",
            settings.file.display()
        )));
    }

    match settings
        .file
        .extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("xlsx" | "xlsm" | "xls" | "ods") => Ok(()),
        _ => Err(XlError::Validation(
            "input file must be .xlsx, .xlsm, .xls, or .ods".to_string(),
        )),
    }?;

    Ok(())
}

fn validate_output(settings: &Settings, selected_count: usize) -> Result<()> {
    if selected_count == 0 {
        return Err(XlError::Validation("no sheets selected".to_string()));
    }

    if settings.list_sheets {
        return Ok(());
    }

    let Some(output) = &settings.output else {
        return Err(XlError::Validation(
            "--output is required unless --list-sheets is used".to_string(),
        ));
    };

    if selected_count > 1 && looks_like_file(output) {
        return Err(XlError::Validation(
            "when extracting multiple sheets, --output must be a directory".to_string(),
        ));
    }

    if selected_count == 1 && output.exists() && output.is_dir() {
        return Ok(());
    }

    if selected_count > 1 && output.exists() && !output.is_dir() {
        return Err(XlError::Validation(format!(
            "output path must be a directory for multiple sheets: {}",
            output.display()
        )));
    }

    Ok(())
}

fn print_dry_run(settings: &Settings, selected: &[ResolvedSheet]) -> Result<()> {
    println!("dry run:");
    println!("  input: {}", settings.file.display());
    println!("  format: {:?}", settings.format);
    println!("  skip empty rows: {}", settings.skip_empty_rows);
    println!("  trim headers: {}", settings.trim_headers);
    println!("  continue on error: {}", settings.continue_on_error);
    println!("  threads: {}", settings.threads);

    for sheet in selected {
        println!(
            "  - sheet {} ({}) -> {}",
            sheet.index + 1,
            sheet.name,
            output_path(settings, &sheet.name)?.display()
        );
    }

    Ok(())
}

fn output_path(settings: &Settings, sheet_name: &str) -> Result<PathBuf> {
    let output = settings.output.as_ref().ok_or_else(|| {
        XlError::Validation("--output is required unless --list-sheets is used".to_string())
    })?;

    if output.exists() && output.is_dir() {
        return Ok(output.join(format!(
            "{}.{}",
            sanitize_file_stem(sheet_name),
            settings.format.extension()
        )));
    }

    if looks_like_file(output) {
        return Ok(output.clone());
    }

    Ok(output.join(format!(
        "{}.{}",
        sanitize_file_stem(sheet_name),
        settings.format.extension()
    )))
}

fn looks_like_file(path: &Path) -> bool {
    path.extension().is_some()
}

fn sanitize_file_stem(sheet_name: &str) -> String {
    let mut out = String::with_capacity(sheet_name.len());
    for ch in sheet_name.chars() {
        if ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_') {
            out.push(ch);
        } else {
            out.push('_');
        }
    }

    let trimmed = out.trim_matches('_');
    if trimmed.is_empty() {
        "sheet".to_string()
    } else {
        trimmed.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::OutputFormat;

    #[test]
    fn sanitizes_sheet_name_for_output() {
        assert_eq!(sanitize_file_stem("Revenue 2026/Q1"), "Revenue_2026_Q1");
    }

    #[test]
    fn detects_file_like_output() {
        assert!(looks_like_file(Path::new("sales.csv")));
        assert!(!looks_like_file(Path::new("exports")));
    }

    #[test]
    fn rejects_zero_threads() {
        let settings = Settings {
            file: PathBuf::from("missing.xlsx"),
            list_sheets: false,
            sheets: Vec::new(),
            output: Some(PathBuf::from("out.csv")),
            format: OutputFormat::Csv,
            skip_empty_rows: false,
            trim_headers: false,
            dry_run: false,
            continue_on_error: false,
            threads: 0,
            verbose: false,
            quiet: false,
        };

        assert!(validate_input(&settings).is_err());
    }
}
