pub mod csv_writer;
pub mod parquet_writer;

use std::path::Path;

use calamine::Data;

use crate::cli::OutputFormat;
use crate::errors::Result;

pub fn write_rows<'a, I>(
    headers: &[String],
    rows: I,
    path: &Path,
    format: OutputFormat,
    skip_empty_rows: bool,
) -> Result<usize>
where
    I: Iterator<Item = &'a [Data]>,
{
    match format {
        OutputFormat::Csv => csv_writer::write_csv_rows(headers, rows, path, skip_empty_rows),
        OutputFormat::Parquet => {
            parquet_writer::write_parquet_rows(headers, rows, path, skip_empty_rows)
        }
    }
}
