use std::path::Path;

use calamine::{open_workbook_auto, Data, Range, Reader};

use crate::errors::{Result, XlError};

pub fn list_sheet_names(path: &Path) -> Result<Vec<String>> {
    let workbook = open_workbook_auto(path).map_err(|source| XlError::ExcelParse {
        path: path.to_path_buf(),
        message: source.to_string(),
    })?;

    Ok(workbook.sheet_names().to_vec())
}

pub fn read_sheet_range(path: &Path, sheet_name: &str) -> Result<Range<Data>> {
    let mut workbook = open_workbook_auto(path).map_err(|source| XlError::ExcelParse {
        path: path.to_path_buf(),
        message: source.to_string(),
    })?;

    workbook
        .worksheet_range(sheet_name)
        .map_err(|source| XlError::ExcelParse {
            path: path.to_path_buf(),
            message: format!("could not read sheet {sheet_name:?}: {source}"),
        })
}
