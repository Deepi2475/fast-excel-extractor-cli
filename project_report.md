# Fast Excel Extractor CLI Project Report

## 1. Project Overview

`xl2data` is a Rust command-line application that extracts one or more sheets from Excel workbooks and exports them to CSV or Parquet. The project targets a common data engineering problem: important source data is often delivered in `.xlsx` files, but Excel is not ideal for automated pipelines, analytics workflows, or large-scale ingestion.

The CLI provides a repeatable way to inspect Excel workbooks, select useful sheets, clean common spreadsheet issues, and convert the data into pipeline-friendly formats.

Example usage:

```powershell
cargo run -- -f aapl_complete_dataset.xlsx --list-sheets
cargo run -- -f aapl_complete_dataset.xlsx --sheet "Historical Prices" -o aapl_historical_prices.csv --trim-headers --skip-empty-rows
cargo run -- -f aapl_complete_dataset.xlsx --sheet "Historical Prices" -o aapl_historical_prices.parquet --trim-headers --skip-empty-rows
```

## 2. Problem Being Solved

Data engineers frequently receive critical datasets inside Excel files. These files are difficult to use directly in production data workflows because:

- Excel is not pipeline-friendly.
- Workbooks may contain many sheets, only one of which is useful.
- Headers can contain whitespace, blanks, or inconsistent names.
- Blank rows and mixed cell types are common.
- Python-based Excel processing can be slow on larger files.
- CSV and Parquet are much easier to ingest into databases, data lakes, and analytics tools.

This project solves that problem by converting selected Excel sheets into structured CSV or Parquet outputs using Rust.

## 3. Dataset Used

The project was tested with a real Kaggle workbook:

```text
aapl_complete_dataset.xlsx
```

This workbook contains Apple Inc. stock market and financial data. It includes historical prices, technical indicators, market comparisons, macroeconomic indicators, fundamentals, summary statistics, and metadata.

The workbook contains seven sheets:

```text
1 Historical Prices
2 Key Statistics
3 Balance Sheet
4 Income Statement
5 Cash Flow
6 Summary Stats
7 Metadata
```

The largest sheet, `Historical Prices`, contains 11,388 rows and 51 columns.

## 4. CLI Features

The application follows standard CLI best practices and supports:

```text
-h, --help
-v, --version
-f, --file <PATH>
--config <PATH>
--list-sheets
-s, --sheet <NAME|INDEX>
-o, --output <PATH>
--format <csv|parquet>
--skip-empty-rows
--trim-headers
--dry-run
--continue-on-error
--threads <N>
--verbose
--quiet
```

The CLI validates required inputs, checks file paths and extensions, validates sheet selectors, prevents invalid multi-sheet output paths, and returns meaningful errors with explicit exit codes.

## 5. Architecture

The project is organized into focused modules:

```text
src/
  main.rs              application entry point
  cli.rs               command-line argument parsing
  config.rs            TOML config loading and CLI overrides
  app.rs               main application workflow
  errors.rs            custom error types and exit codes
  logging.rs           tracing setup
  summary.rs           final run summary
  excel/               workbook and sheet reading
  transform/           header cleanup and row normalization
  writers/             CSV and Parquet writers
```

This structure separates CLI parsing, configuration, Excel reading, transformation logic, output writing, logging, and error handling. That makes the project easier to test, maintain, and extend.

## 6. Crate Choices

The project uses the following Rust crates:

```text
clap                 CLI parsing
calamine             Excel workbook reading
csv                  CSV writing
arrow/parquet        Parquet writing
tracing              structured logging
tracing-subscriber   logging configuration
thiserror            custom error types
anyhow               writer error wrapping
serde/toml           config file support
rayon                controlled multi-sheet parallelism
criterion            benchmarking
assert_cmd           CLI integration testing
predicates           CLI output assertions
tempfile             temporary test directories
zip                  generated test .xlsx fixtures
```

These choices support a production-style CLI with clear parsing, typed errors, structured logging, testability, and performance measurement.

## 7. Implementation Details

### Excel Reading

The tool uses `calamine` to open Excel workbooks and read worksheet ranges. Users can list all available sheets or select sheets by name or 1-based index.

If no sheet is provided and the command is not listing sheets, the tool defaults to the first sheet.

### CSV Output

CSV output is written row-by-row using `csv::Writer`. This avoids building a second large in-memory output structure and is the most memory-efficient export path.

### Parquet Output

Parquet output is written with Arrow and Parquet. Rows are normalized into string columns and written in chunks. This helps avoid large memory spikes and handles messy Excel data safely.

The current design stores Parquet columns as UTF-8 strings. This is intentional because Excel sheets often contain mixed types in a single column. Normalizing to strings avoids schema failures and keeps extraction reliable.

### Transformations

The tool includes common spreadsheet cleanup options:

- `--trim-headers` trims whitespace from header names.
- Blank headers are renamed to `column_N`.
- Duplicate headers are renamed with suffixes.
- `--skip-empty-rows` skips rows where all cells are empty.

### Logging and Summary

The application uses `tracing` for structured logs. It emits:

- `INFO` logs for extraction start, progress, and successful writes.
- `WARN` logs for recoverable data issues such as blank headers.
- `ERROR` logs for failed runs.

At the end of each run, the CLI prints a summary with:

```text
sheets processed
rows processed
warnings
errors
elapsed time
output files
```

## 8. Config File Support

The project supports TOML configuration. A demo config file was added:

```text
config/aapl-demo.toml
```

Example:

```toml
file = "aapl_complete_dataset.xlsx"
output = "exports_aapl_config"
sheets = ["Historical Prices", "Key Statistics", "Summary Stats"]
format = "csv"
skip_empty_rows = true
trim_headers = true
continue_on_error = false
threads = 2
verbose = false
quiet = false
```

CLI arguments override config values where applicable.

## 9. Real Dataset Demonstration

### Listing Sheets

Command:

```powershell
cargo run -- -f aapl_complete_dataset.xlsx --list-sheets
```

Output:

```text
1       Historical Prices
2       Key Statistics
3       Balance Sheet
4       Income Statement
5       Cash Flow
6       Summary Stats
7       Metadata
```

### CSV Export

Command:

```powershell
cargo run -- -f aapl_complete_dataset.xlsx --sheet "Historical Prices" -o aapl_historical_prices.csv --trim-headers --skip-empty-rows
```

Result:

```text
INFO starting extraction sheets=1 format=Csv
INFO csv progress rows=10000 output=aapl_historical_prices.csv
INFO wrote sheet sheet="Historical Prices" rows=11388 output=aapl_historical_prices.csv
summary:
  sheets processed: 1
  rows processed: 11388
  warnings: 0
  errors: 0
  elapsed: 3.37s
  - Historical Prices: 11388 rows -> aapl_historical_prices.csv
```

### Parquet Export

Command:

```powershell
cargo run -- -f aapl_complete_dataset.xlsx --sheet "Historical Prices" -o aapl_historical_prices.parquet --trim-headers --skip-empty-rows
```

Result:

```text
INFO starting extraction sheets=1 format=Parquet
INFO parquet progress rows=10000 output=aapl_historical_prices.parquet
INFO wrote sheet sheet="Historical Prices" rows=11388 output=aapl_historical_prices.parquet
summary:
  sheets processed: 1
  rows processed: 11388
  warnings: 0
  errors: 0
  elapsed: 3.76s
  - Historical Prices: 11388 rows -> aapl_historical_prices.parquet
```

### Multi-Sheet Export

Command:

```powershell
cargo run -- -f aapl_complete_dataset.xlsx --sheet "Balance Sheet" --sheet "Income Statement" --sheet "Cash Flow" -o exports_aapl --trim-headers --skip-empty-rows --threads 3
```

Result:

```text
INFO starting extraction sheets=3 format=Csv
WARN sheet="Income Statement" warning="blank header at column 1 renamed to column_1"
WARN sheet="Cash Flow" warning="blank header at column 1 renamed to column_1"
WARN sheet="Balance Sheet" warning="blank header at column 1 renamed to column_1"
INFO wrote sheet sheet="Income Statement" rows=5 output=exports_aapl\Income_Statement.csv
INFO wrote sheet sheet="Cash Flow" rows=5 output=exports_aapl\Cash_Flow.csv
INFO wrote sheet sheet="Balance Sheet" rows=5 output=exports_aapl\Balance_Sheet.csv
summary:
  sheets processed: 3
  rows processed: 15
  warnings: 3
  errors: 0
  elapsed: 7.66ms
```

The warnings show that the tool handled blank headers gracefully by renaming them to `column_1`.

### Config-Driven Export

Command:

```powershell
cargo run -- --config config\aapl-demo.toml
```

Result:

```text
INFO starting extraction sheets=3 format=Csv
INFO wrote sheet sheet="Key Statistics" rows=28 output=exports_aapl_config\Key_Statistics.csv
WARN sheet="Summary Stats" warning="blank header at column 1 renamed to column_1"
INFO wrote sheet sheet="Summary Stats" rows=8 output=exports_aapl_config\Summary_Stats.csv
INFO csv progress rows=10000 output=exports_aapl_config\Historical_Prices.csv
INFO wrote sheet sheet="Historical Prices" rows=11388 output=exports_aapl_config\Historical_Prices.csv
summary:
  sheets processed: 3
  rows processed: 11424
  warnings: 1
  errors: 0
  elapsed: 3.37s
```

## 10. Testing

The project includes unit tests and integration tests.

Command:

```powershell
cargo test
```

Result:

```text
running 11 tests
test result: ok. 11 passed; 0 failed

running 3 tests
test result: ok. 3 passed; 0 failed

running 7 tests
test result: ok. 7 passed; 0 failed
```

Total:

```text
21 passed
0 failed
```

Test coverage includes:

- CLI help behavior.
- CLI version behavior.
- Missing input file validation.
- Sheet selector parsing.
- Missing sheet errors.
- CSV extraction.
- Parquet extraction.
- Config-file extraction.
- Multi-sheet output validation.
- Header trimming.
- Blank and duplicate header handling.
- Empty row skipping.

## 11. Linting and Formatting

The project passes strict Clippy checks:

```powershell
cargo clippy --all-targets -- -D warnings
```

Result:

```text
Finished `dev` profile
```

The project also passes format checking:

```powershell
cargo fmt --all -- --check
```

No formatting issues were reported.

## 12. Benchmarking

The project uses Criterion for benchmarking.

Command:

```powershell
cargo bench -- --baseline main
```

Result:

```text
clone normalized string rows
                        time:   [11.549 ms 11.636 ms 11.732 ms]
                        change: [-1.6922% -0.6501% +0.4305%] (p = 0.23 > 0.05)
                        No change in performance detected.
```

This benchmark acts as a regression guard. A baseline can be saved with:

```powershell
cargo bench -- --save-baseline main
```

Then future performance can be compared with:

```powershell
cargo bench -- --baseline main
```

## 13. Production-Readiness Mapping

The project meets the production-ready requirements:

| Requirement | Status |
|---|---|
| CLI application | Complete |
| `--help` and `--version` | Complete |
| Clear arguments and flags | Complete |
| Input validation | Complete |
| Meaningful error messages | Complete |
| Excel parsing with Rust | Complete |
| Sheet selection | Complete |
| Multiple sheet support | Complete |
| CSV export | Complete |
| Parquet export | Complete |
| Output folder support | Complete |
| Skip empty rows | Complete |
| Trim headers | Complete |
| Config file support | Complete |
| CLI overrides config | Complete |
| Structured logging | Complete |
| Progress reporting | Complete |
| Final summary | Complete |
| Partial failure handling | Complete |
| Modular architecture | Complete |
| Unit tests | Complete |
| Integration tests | Complete |
| Negative tests | Complete |
| Benchmarking | Complete |
| Performance regression guard | Complete |

## 14. Trade-Offs and Limitations

CSV export is the fastest and most memory-efficient path because rows are written directly to disk.

Parquet is stricter because it is columnar and schema-based. To handle messy Excel files safely, this implementation normalizes values to UTF-8 string columns. This avoids failures from mixed cell types, but downstream systems may need to cast columns back to numeric or date types.

The tool uses `calamine`, which is fast and pure Rust. However, worksheet reading still follows calamine's range model rather than a custom low-level XML streaming parser. The application avoids unnecessary additional copies and uses row streaming or chunking where possible.

## 15. Conclusion

`xl2data` successfully implements a production-grade Rust CLI for extracting Excel sheets into CSV or Parquet. It provides a clean user experience, robust validation, structured logging, progress reporting, config support, tests, benchmarks, and real dataset validation.

The project is suitable for data engineering workflows where Excel files need to be converted into reliable, pipeline-friendly formats.
