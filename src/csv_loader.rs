use std::error::Error;
use std::fs;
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
    let path = path.as_ref();
    let contents = fs::read_to_string(path)?;

    if contents.trim().is_empty() {
        return Err("CSV file is empty".into());
    }

    let delimiter = detect_delimiter(&contents);

    let mut reader: Reader<File> = csv::ReaderBuilder::new()
        .has_headers(false)
        .delimiter(delimiter)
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

fn detect_delimiter(contents: &str) -> u8 {
    let first_line = contents.lines().next().unwrap_or_default();

    return if first_line.matches(';').count() > first_line.matches(',').count() {
        b';'
    } else {
        b','
    }
}