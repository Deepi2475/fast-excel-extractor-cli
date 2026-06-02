# xl2data

## Project Summary

A Rust-based command-line tool designed to extract, clean, and transform Excel workbook data into CSV or Parquet formats for analytics and data engineering workflows.

`xl2data` is a production-minded Rust CLI for extracting selected Excel sheets from `.xlsx` / `.xlsm` workbooks into CSV or Parquet.

```powershell
xl2data -f sales.xlsx --sheet Sheet1 -o sales.csv
xl2data -f finance.xlsx --sheet Revenue -o revenue.parquet
xl2data -f finance.xlsx --list-sheets
xl2data --config config/default.toml
```

## Why This Exists

Excel files are common source-system handoff artifacts, but they are awkward in data pipelines: many sheets, inconsistent headers, empty rows, and slow conversions. `xl2data` gives data engineers a repeatable command that can be scripted in ingestion jobs, scheduled tasks, or local QA workflows.

## Features

- Standard CLI behavior with `--help`, `-v` / `--version`, validation, and clear errors.
- Sheet selection by name or 1-based index.
- Multi-sheet extraction with output directory support.
- CSV streaming row-by-row.
- Parquet output through Arrow/Parquet batches.
- Header trimming and empty-row skipping.
- TOML config support with CLI overrides.
- Structured logging with `--verbose` and `--quiet`.
- Dry runs for validation and planning.
- Progress logging for large exports.
- Final run summary with sheets, rows, files, warnings, errors, and elapsed time.

## CLI

```text
Usage: xl2data [OPTIONS] --file <PATH>

Options:
  -f, --file <PATH>          Input workbook path
      --config <PATH>        Optional TOML config file
      --list-sheets          List sheets and exit
  -s, --sheet <NAME|INDEX>   Sheet name or 1-based sheet index; repeatable
  -o, --output <PATH>        Output file for one sheet, or directory for many sheets
      --format <FORMAT>      Output format: csv or parquet [default: inferred from output extension, then csv]
      --skip-empty-rows      Skip rows where every cell is empty
      --trim-headers         Trim and normalize header names
      --dry-run              Validate and print planned actions without writing
      --continue-on-error    Continue extracting remaining sheets after a sheet fails
      --threads <N>          Worker threads for multi-sheet extraction
      --verbose              Enable debug logging
      --quiet                Only print warnings/errors
  -h, --help                 Print help
  -v, --version              Print version
```

## Config

Create a TOML config file and pass it with `--config`.

```toml
file = "finance.xlsx"
output = "exports"
sheets = ["Revenue", "2"]
format = "csv"
skip_empty_rows = true
trim_headers = true
continue_on_error = true
threads = 4
verbose = false
quiet = false
```

CLI flags override config values.

## Exit Codes

- `0`: success
- `2`: usage or validation error
- `3`: IO error
- `4`: Excel parse or sheet extraction error
- `5`: writer/export error

## Development

```powershell
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
cargo bench
```

`cargo test` is the correctness gate. `cargo bench` runs the optimized benchmark harness; Rust will print the normal unit tests as `ignored` during that benchmark run, which is expected. The unit and integration tests still run through `cargo test`.

Performance regression guard:

```powershell
cargo bench -- --save-baseline main
cargo bench -- --baseline main
```

With `just` installed:

```powershell
just check
just bench-save-baseline
just bench-compare
just release-check
```

## Architecture

- `cli`: argument parsing and CLI model.
- `config`: TOML config loading and CLI override merge.
- `excel`: workbook opening, sheet listing, sheet extraction.
- `transform`: headers and row cleanup.
- `writers`: CSV and Parquet exporters.
- `summary`: run metrics and final reporting.
- `errors`: typed errors and exit code mapping.

## Skills Demonstrated

- Rust
- Data Engineering
- CLI Development
- Data Processing
- ETL
- CSV Processing
- Parquet
- Software Engineering
- Configuration Management

## Trade-Offs

CSV export streams rows directly to disk and is the fastest low-memory path. Parquet is stricter and columnar, so this implementation writes UTF-8 string columns in batches. That preserves messy Excel values reliably and avoids schema failures from mixed cell types, while still producing useful Parquet files for downstream tooling. 

## Business Value

This tool simplifies Excel-to-analytics workflows by automating data extraction and transformation, reducing manual spreadsheet processing and improving data accessibility for downstream analytics systems. 
