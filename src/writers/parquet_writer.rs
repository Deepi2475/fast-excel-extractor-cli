use std::fs::File;
use std::path::Path;
use std::sync::Arc;

use arrow::array::{ArrayRef, StringBuilder};
use arrow::datatypes::{DataType, Field, Schema};
use arrow::record_batch::RecordBatch;
use parquet::arrow::ArrowWriter;
use parquet::file::properties::WriterProperties;

use calamine::Data;
use tracing::info;

use crate::errors::{io_error, Result, XlError};
use crate::transform::rows::{is_empty_row, normalize_row};

const PARQUET_CHUNK_ROWS: usize = 10_000;

pub fn write_parquet_rows<'a, I>(
    headers: &[String],
    rows: I,
    path: &Path,
    skip_empty_rows: bool,
) -> Result<usize>
where
    I: Iterator<Item = &'a [Data]>,
{
    let file = File::create(path).map_err(|source| io_error(path, source))?;
    let schema = Arc::new(Schema::new(
        headers
            .iter()
            .map(|name| Field::new(name, DataType::Utf8, true))
            .collect::<Vec<_>>(),
    ));

    let props = WriterProperties::builder().build();
    let mut writer =
        ArrowWriter::try_new(file, Arc::clone(&schema), Some(props)).map_err(|source| {
            XlError::Write {
                path: path.to_path_buf(),
                source: source.into(),
            }
        })?;

    let mut written = 0;
    let mut chunk = Vec::with_capacity(PARQUET_CHUNK_ROWS);

    for row in rows {
        if skip_empty_rows && is_empty_row(row) {
            continue;
        }

        chunk.push(normalize_row(row, headers.len()));
        written += 1;

        if chunk.len() == PARQUET_CHUNK_ROWS {
            flush_chunk(&mut writer, Arc::clone(&schema), headers, &chunk, path)?;
            chunk.clear();
            info!(rows = written, output = %path.display(), "parquet progress");
        }
    }

    if !chunk.is_empty() {
        flush_chunk(&mut writer, Arc::clone(&schema), headers, &chunk, path)?;
    }

    writer.close().map_err(|source| XlError::Write {
        path: path.to_path_buf(),
        source: source.into(),
    })?;

    Ok(written)
}

fn flush_chunk<W: std::io::Write + Send>(
    writer: &mut ArrowWriter<W>,
    schema: Arc<Schema>,
    headers: &[String],
    chunk: &[Vec<String>],
    path: &Path,
) -> Result<()> {
    let batch = build_batch(schema, headers, chunk).map_err(|source| XlError::Write {
        path: path.to_path_buf(),
        source,
    })?;

    writer.write(&batch).map_err(|source| XlError::Write {
        path: path.to_path_buf(),
        source: source.into(),
    })?;

    Ok(())
}

fn build_batch(
    schema: Arc<Schema>,
    headers: &[String],
    rows: &[Vec<String>],
) -> anyhow::Result<RecordBatch> {
    let mut arrays: Vec<ArrayRef> = Vec::with_capacity(headers.len());

    for column_index in 0..headers.len() {
        let mut builder = StringBuilder::new();
        for row in rows {
            let value = row.get(column_index).map(String::as_str).unwrap_or("");
            if value.is_empty() {
                builder.append_null();
            } else {
                builder.append_value(value);
            }
        }
        arrays.push(Arc::new(builder.finish()) as ArrayRef);
    }

    Ok(RecordBatch::try_new(schema, arrays)?)
}
