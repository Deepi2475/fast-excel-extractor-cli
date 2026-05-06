use std::path::PathBuf;
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct SheetSummary {
    pub sheet: String,
    pub rows: usize,
    pub output: Option<PathBuf>,
    pub warnings: Vec<String>,
}

#[derive(Debug)]
pub struct RunSummary {
    start: Instant,
    sheets: Vec<SheetSummary>,
    errors: Vec<String>,
}

impl RunSummary {
    pub fn start() -> Self {
        Self {
            start: Instant::now(),
            sheets: Vec::new(),
            errors: Vec::new(),
        }
    }

    pub fn push(&mut self, sheet: SheetSummary) {
        self.sheets.push(sheet);
    }

    pub fn push_error(&mut self, error: String) {
        self.errors.push(error);
    }

    pub fn elapsed(&self) -> Duration {
        self.start.elapsed()
    }

    pub fn print(&self) {
        let rows: usize = self.sheets.iter().map(|sheet| sheet.rows).sum();
        let warnings: usize = self.sheets.iter().map(|sheet| sheet.warnings.len()).sum();

        println!("summary:");
        println!("  sheets processed: {}", self.sheets.len());
        println!("  rows processed: {rows}");
        println!("  warnings: {warnings}");
        println!("  errors: {}", self.errors.len());
        println!("  elapsed: {:.2?}", self.elapsed());

        for sheet in &self.sheets {
            match &sheet.output {
                Some(output) => println!(
                    "  - {}: {} rows -> {}",
                    sheet.sheet,
                    sheet.rows,
                    output.display()
                ),
                None => println!("  - {}: {} rows", sheet.sheet, sheet.rows),
            }

            for warning in &sheet.warnings {
                println!("    warning: {warning}");
            }
        }

        for error in &self.errors {
            println!("  error: {error}");
        }
    }
}
