use std::error::Error;
use std::fs::File;
use std::path::Path;
use csv::{Reader, StringRecord};

pub type CsvRow = Vec<String>;

#[derive(Debug, PartialEq, Eq)]
pub struct LocalizationCsv {
    pub headers: Vec<String>,
    pub rows: Vec<CsvRow>,
}

pub fn load_csv_file(path: impl AsRef<Path>) -> Result<LocalizationCsv, Box<dyn Error>> {
    let mut reader: Reader<File> = csv::ReaderBuilder::new()
        .has_headers(false)
        .from_path(path)?;

    let mut records = reader.records();

    let headers = records
        .next()
        .transpose()?
        .ok_or("CSV file is empty")?
        .iter()
        .map(|value| value.to_owned())
        .collect();

    let mut rows: Vec<CsvRow> = Vec::new();

    for result in records {
        let record = result?;
        rows.push(record.iter().map(str::to_owned).collect());
    }

    return Ok(LocalizationCsv { headers, rows });
}