use std::error::Error;
use std::fs::File;
use std::path::Path;
use csv::{Reader, StringRecord};

pub type CsvRow = Vec<String>;

pub fn load_csv_file(path: impl AsRef<Path>) -> Result<Vec<CsvRow>, Box<dyn Error>> {
    let mut reader: Reader<File> = csv::ReaderBuilder::new()
        .has_headers(false)
        .from_path(path)?;
    let mut rows: Vec<CsvRow> = Vec::new();

    for result in reader.records() {
        let record: StringRecord = result?;
        rows.push(record.iter().map(str::to_owned).collect());
    }

    return Ok(rows);
}