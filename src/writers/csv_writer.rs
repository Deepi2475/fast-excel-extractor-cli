use std::fs::File;
use std::path::Path;

use calamine::Data;
use tracing::info;

use crate::errors::{io_error, Result, XlError};
use crate::transform::rows::{is_empty_row, normalize_row};

const PROGRESS_EVERY_ROWS: usize = 10_000;

pub fn write_csv_rows<'a, I>(
    headers: &[String],
    rows: I,
    path: &Path,
    skip_empty_rows: bool,
) -> Result<usize>
where
    I: Iterator<Item = &'a [Data]>,
{
    let file = File::create(path).map_err(|source| io_error(path, source))?;
    let mut writer = csv::Writer::from_writer(file);

    writer
        .write_record(headers)
        .map_err(|source| XlError::Write {
            path: path.to_path_buf(),
            source: source.into(),
        })?;

    let mut written = 0;
    for row in rows {
        if skip_empty_rows && is_empty_row(row) {
            continue;
        }

        let normalized = normalize_row(row, headers.len());
        writer
            .write_record(&normalized)
            .map_err(|source| XlError::Write {
                path: path.to_path_buf(),
                source: source.into(),
            })?;
        written += 1;

        if written % PROGRESS_EVERY_ROWS == 0 {
            info!(rows = written, output = %path.display(), "csv progress");
        }
    }

    writer.flush().map_err(|source| XlError::Write {
        path: path.to_path_buf(),
        source: source.into(),
    })?;

    Ok(written)
}
