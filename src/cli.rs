use std::path::PathBuf;
use std::str::FromStr;

use clap::{ArgAction, Parser, ValueEnum};

#[derive(Debug, Parser, Clone)]
#[command(
    name = "xl2data",
    version,
    disable_version_flag = true,
    about = "Extract Excel sheets to CSV or Parquet",
    long_about = "Reads .xlsx/.xlsm workbooks and exports selected sheets to CSV or Parquet with validation, logging, and summary metrics."
)]
pub struct Cli {
    #[arg(
        short = 'v',
        long = "version",
        action = ArgAction::SetTrue,
        help = "Print version"
    )]
    pub version: bool,

    #[arg(short = 'f', long = "file", value_name = "PATH")]
    pub file: Option<PathBuf>,

    #[arg(long = "config", value_name = "PATH")]
    pub config: Option<PathBuf>,

    #[arg(long = "list-sheets", action = ArgAction::SetTrue)]
    pub list_sheets: bool,

    #[arg(short = 's', long = "sheet", value_name = "NAME|INDEX")]
    pub sheets: Vec<SheetSelector>,

    #[arg(short = 'o', long = "output", value_name = "PATH")]
    pub output: Option<PathBuf>,

    #[arg(long = "format", value_enum)]
    pub format: Option<OutputFormat>,

    #[arg(long = "skip-empty-rows", action = ArgAction::SetTrue)]
    pub skip_empty_rows: bool,

    #[arg(long = "trim-headers", action = ArgAction::SetTrue)]
    pub trim_headers: bool,

    #[arg(long = "dry-run", action = ArgAction::SetTrue)]
    pub dry_run: bool,

    #[arg(long = "continue-on-error", action = ArgAction::SetTrue)]
    pub continue_on_error: bool,

    #[arg(long = "threads", value_name = "N")]
    pub threads: Option<usize>,

    #[arg(long = "verbose", action = ArgAction::SetTrue, conflicts_with = "quiet")]
    pub verbose: bool,

    #[arg(long = "quiet", action = ArgAction::SetTrue)]
    pub quiet: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OutputFormat {
    Csv,
    Parquet,
}

impl OutputFormat {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Csv => "csv",
            Self::Parquet => "parquet",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SheetSelector {
    Name(String),
    Index(usize),
}

impl FromStr for SheetSelector {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            return Err("sheet selector cannot be empty".to_string());
        }

        match trimmed.parse::<usize>() {
            Ok(0) => Err("sheet index is 1-based; use 1 for the first sheet".to_string()),
            Ok(index) => Ok(Self::Index(index)),
            Err(_) => Ok(Self::Name(trimmed.to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sheet_name() {
        assert_eq!(
            "Revenue".parse::<SheetSelector>().unwrap(),
            SheetSelector::Name("Revenue".to_string())
        );
    }

    #[test]
    fn parses_sheet_index() {
        assert_eq!(
            "2".parse::<SheetSelector>().unwrap(),
            SheetSelector::Index(2)
        );
    }

    #[test]
    fn rejects_zero_index() {
        assert!("0".parse::<SheetSelector>().is_err());
    }
}
