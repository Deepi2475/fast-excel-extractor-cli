use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::cli::{Cli, OutputFormat, SheetSelector};
use crate::errors::{io_error, Result, XlError};

#[derive(Debug, Clone)]
pub struct Settings {
    pub file: PathBuf,
    pub list_sheets: bool,
    pub sheets: Vec<SheetSelector>,
    pub output: Option<PathBuf>,
    pub format: OutputFormat,
    pub skip_empty_rows: bool,
    pub trim_headers: bool,
    pub dry_run: bool,
    pub continue_on_error: bool,
    pub threads: usize,
    pub verbose: bool,
    pub quiet: bool,
}

#[derive(Debug, Default, Deserialize)]
struct FileConfig {
    file: Option<PathBuf>,
    output: Option<PathBuf>,
    sheets: Option<Vec<String>>,
    format: Option<OutputFormat>,
    skip_empty_rows: Option<bool>,
    trim_headers: Option<bool>,
    dry_run: Option<bool>,
    continue_on_error: Option<bool>,
    threads: Option<usize>,
    verbose: Option<bool>,
    quiet: Option<bool>,
}

impl Settings {
    pub fn from_cli(cli: &Cli) -> Result<Self> {
        let config = match &cli.config {
            Some(path) => Some(load_config(path)?),
            None => None,
        };

        let file = cli
            .file
            .clone()
            .or_else(|| config.as_ref().and_then(|cfg| cfg.file.clone()))
            .ok_or_else(|| {
                XlError::Validation(
                    "--file is required unless it is provided in config".to_string(),
                )
            })?;

        let output = cli
            .output
            .clone()
            .or_else(|| config.as_ref().and_then(|cfg| cfg.output.clone()));

        let format = cli
            .format
            .or_else(|| infer_format_from_output(output.as_deref()))
            .or_else(|| config.as_ref().and_then(|cfg| cfg.format))
            .unwrap_or(OutputFormat::Csv);

        let threads = cli
            .threads
            .or_else(|| config.as_ref().and_then(|cfg| cfg.threads))
            .unwrap_or(1);

        let sheets = if !cli.sheets.is_empty() {
            cli.sheets.clone()
        } else {
            parse_config_sheets(config.as_ref().and_then(|cfg| cfg.sheets.as_deref()))?
        };

        Ok(Self {
            file,
            list_sheets: cli.list_sheets,
            sheets,
            output,
            format,
            skip_empty_rows: cli.skip_empty_rows
                || config
                    .as_ref()
                    .and_then(|cfg| cfg.skip_empty_rows)
                    .unwrap_or(false),
            trim_headers: cli.trim_headers
                || config
                    .as_ref()
                    .and_then(|cfg| cfg.trim_headers)
                    .unwrap_or(false),
            dry_run: cli.dry_run || config.as_ref().and_then(|cfg| cfg.dry_run).unwrap_or(false),
            continue_on_error: cli.continue_on_error
                || config
                    .as_ref()
                    .and_then(|cfg| cfg.continue_on_error)
                    .unwrap_or(false),
            threads,
            verbose: cli.verbose || config.as_ref().and_then(|cfg| cfg.verbose).unwrap_or(false),
            quiet: cli.quiet || config.as_ref().and_then(|cfg| cfg.quiet).unwrap_or(false),
        })
    }
}

fn load_config(path: &Path) -> Result<FileConfig> {
    let text = fs::read_to_string(path).map_err(|source| io_error(path, source))?;
    toml::from_str(&text).map_err(|source| {
        XlError::Config(format!(
            "could not parse config {}: {source}",
            path.display()
        ))
    })
}

fn infer_format_from_output(path: Option<&Path>) -> Option<OutputFormat> {
    match path
        .and_then(|path| path.extension())
        .and_then(|extension| extension.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("csv") => Some(OutputFormat::Csv),
        Some("parquet" | "parq") => Some(OutputFormat::Parquet),
        _ => None,
    }
}

fn parse_config_sheets(values: Option<&[String]>) -> Result<Vec<SheetSelector>> {
    values
        .unwrap_or_default()
        .iter()
        .map(|value| {
            value.parse::<SheetSelector>().map_err(|message| {
                XlError::Config(format!(
                    "invalid sheet selector {value:?} in config: {message}"
                ))
            })
        })
        .collect()
}
