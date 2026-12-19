use std::collections::HashSet;
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::path::{Path, PathBuf};
use crate::csv_loader::{load_csv_file, load_csv_file_with_delimiter, CsvDelimiter, LocalizationCsv, save_csv_file};

#[derive(Debug)]
pub enum DocumentError {
    NoDocumentLoaded,
    NoDocumentPath,
    Validation(String),
    Io(std::io::Error),
    Csv(Box<dyn Error>),
}

#[derive(Debug, Default)]
pub struct LocalizationDocument {
    path: Option<PathBuf>,
    data: Option<LocalizationCsv>,
    delimiter: Option<CsvDelimiter>,
    dirty: bool,
}

impl LocalizationDocument {
    pub fn new() -> Self {
        return Self::default();
    }

    pub fn load(
        &mut self,
        path: &Path
    ) -> Result<(), DocumentError> {
        let data: LocalizationCsv = load_csv_file(path).map_err(DocumentError::Csv)?;
        let delimiter = data.delimiter;

        self.path = Some(path.to_path_buf());
        self.data = Some(data);
        self.delimiter = Some(delimiter);
        self.dirty = false;

        return Ok(());
    }

    pub fn load_with_delimiter(
        &mut self,
        path: &Path,
        delimiter: CsvDelimiter
    ) -> Result<(), DocumentError> {
        let data = load_csv_file_with_delimiter(path, Some(delimiter))
            .map_err(DocumentError::Csv)?;

        self.path = Some(path.to_path_buf());
        self.data = Some(data);
        self.delimiter = Some(delimiter);
        self.dirty = false;

        return Ok(());
    }
    
    pub fn save(&mut self) -> Result<(), DocumentError> {
        let path = self
            .path
            .clone()
            .ok_or(DocumentError::NoDocumentPath)?;
        
        let data = self
            .data
            .as_ref()
            .ok_or(DocumentError::NoDocumentLoaded)?;

        self.validate()?;
        
        save_csv_file(path, data).map_err(DocumentError::Csv)?;
        self.dirty = false;
        
        return Ok(());
    }
    
    pub fn save_as(&mut self, path: &Path) -> Result<(), DocumentError> {
        self.validate()?;

        let data = self
            .data
            .as_ref()
            .ok_or(DocumentError::NoDocumentLoaded)?;
        
        save_csv_file(path, data).map_err(DocumentError::Csv)?;
        
        self.path = Some(path.to_path_buf());
        self.dirty = false;
        
        return Ok(());
    }

    pub fn update_value(
        &mut self,
        row_index: usize,
        locale_index: usize,
        value: String
    ) -> Result<(), DocumentError> {
        let data = self
            .data
            .as_mut()
            .ok_or(DocumentError::NoDocumentLoaded)?;

        let row = data
            .rows
            .get_mut(row_index)
            .ok_or_else(|| {
                DocumentError::Validation(
                    "translation row index is out of range".to_owned(),
                )
            })?;

        let translation = row
            .values
            .get_mut(locale_index)
            .ok_or_else(|| {
                DocumentError::Validation(
                    "locale column index is out of range".to_owned(),
                )
            })?;
        
        if *translation != value {
            *translation = value;
            self.dirty = true;
        }
        
        return Ok(());
    }

    pub fn validate(&self) -> Result<(), DocumentError> {
        let data: &LocalizationCsv = self
            .data
            .as_ref()
            .ok_or(DocumentError::NoDocumentLoaded)?;

        if data.key_header.trim().is_empty() {
            return Err(DocumentError::Validation(
                "CSV key header cannot be empty".to_owned(),
            ));
        }

        if data.locale_headers.is_empty() ||
            data.locale_headers.iter().any(|header| header.trim().is_empty()) {
            return Err(DocumentError::Validation(
                "CSV locale headers cannot be empty".to_owned(),
            ));
        }

        let mut keys: HashSet<&String> = HashSet::new();

        for row in &data.rows {
            if row.key.trim().is_empty() {
                return Err(DocumentError::Validation(
                    "CSV contains an empty translation key".to_owned(),
                ));
            }

            if !keys.insert(&row.key) {
                return Err(DocumentError::Validation(format!(
                    "CSV contains duplicate translation key: {}",
                    row.key
                )));
            }

            if row.values.iter().len() != data.locale_headers.len() {
                return Err(DocumentError::Validation(format!(
                    "Translation key '{}' has an invalid number of locale values",
                    row.key
                )));
            }
        }

        return Ok(());
    }

    pub fn path(&self) -> Option<&Path> {
        return self.path.as_deref();
    }

    pub fn data(&self) -> Option<&LocalizationCsv> {
        return self.data.as_ref();
    }

    pub fn is_dirty(&self) -> bool {
        return self.dirty;
    }

    pub fn clear(&mut self) {
        self.path = None;
        self.data = None;
        self.delimiter = None;
        self.dirty = false;
    }
}

impl Display for DocumentError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        return match self {
            Self::NoDocumentLoaded => write!(formatter, "no document is loaded"),
            Self::NoDocumentPath => write!(formatter, "the document has no file path"),
            Self::Validation(message) => write!(formatter, "{message}"),
            Self::Io(error) => write!(formatter, "{error}"),
            Self::Csv(error) => write!(formatter, "{error}"),
        };
    }
}

impl std::error::Error for DocumentError {}
