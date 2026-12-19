use std::error::Error;
use std::fs;
use std::fs::File;
use std::path::Path;
use csv::Reader;

pub type CsvRow = Vec<String>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CsvDelimiter {
    Comma,
    Semicolon
}

impl CsvDelimiter {
    fn as_byte(self) -> u8 {
        return match self {
            Self::Comma => b',',
            Self::Semicolon => b';'
        };
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct LocalizationCsv {
    pub key_header: String,
    pub locale_headers: Vec<String>,
    pub rows: Vec<LocalizationRow>,
    pub delimiter: CsvDelimiter
}

#[derive(Debug, PartialEq, Eq)]
pub struct LocalizationRow {
    pub key: String,
    pub values: Vec<String>
}

pub fn load_csv_file(path: impl AsRef<Path>) -> Result<LocalizationCsv, Box<dyn Error>> {
    return load_csv_file_with_delimiter(path, None);
}

pub fn load_csv_file_with_delimiter(
    path: impl AsRef<Path>,
    delimiter: Option<CsvDelimiter>
) -> Result<LocalizationCsv, Box<dyn Error>> {
    let path = path.as_ref();
    let contents = fs::read_to_string(path)?;

    if contents.trim().is_empty() {
        return Err("CSV file is empty".into());
    }

    let delimiter = delimiter
        .unwrap_or_else(|| detect_delimiter(&contents));

    let mut reader: Reader<File> = csv::ReaderBuilder::new()
        .has_headers(false)
        .delimiter(delimiter.as_byte())
        .from_path(path)?;

    let mut records = reader.records();

    let headers: Vec<String> = records
        .next()
        .transpose()?
        .ok_or("CSV file is empty")?
        .iter()
        .map(|value| value.to_owned())
        .collect();
    
    if headers.len() < 2 {
        return Err("CSV file must contain a key column and at least one locale column".into());
    }
    
    let key_header = headers[0].clone();
    let locale_headers = headers[1..].to_vec();
    let mut rows: Vec<LocalizationRow> = Vec::new();

    for result in records {
        let record = result?;
        let values: Vec<String> = record.iter().map(|value| value.to_owned()).collect();
        
        if values.len() != headers.len() {
            return Err("CSV row has a different number of columns than the header".into());
        }
        
        rows.push(LocalizationRow {
            key: values[0].clone(),
            values: values[1..].to_vec()
        });
    }

    return Ok(LocalizationCsv { key_header, locale_headers, rows, delimiter });
}

pub fn save_csv_file(
    path: impl AsRef<Path>,
    data: &LocalizationCsv
) -> Result<(), Box<dyn Error>> {
    let mut writer = csv::WriterBuilder::new()
        .delimiter(data.delimiter.as_byte())
        .from_path(path)?;

    let mut headers = Vec::with_capacity(data.locale_headers.len() + 1);
    headers.push(data.key_header.clone());
    headers.extend(data.locale_headers.iter().cloned());
    writer.write_record(headers)?;

    for row in &data.rows {
        let mut values = Vec::with_capacity(row.values.len() + 1);
        values.push(row.key.clone());
        values.extend(row.values.iter().cloned());
        writer.write_record(values)?;
    }

    writer.flush()?;
    return Ok(());
}

fn detect_delimiter(contents: &str) -> CsvDelimiter {
    let first_line = contents.lines().next().unwrap_or_default();

    return if first_line.matches(';').count() > first_line.matches(',').count() {
        CsvDelimiter::Semicolon
    } else {
        CsvDelimiter::Comma
    }
}