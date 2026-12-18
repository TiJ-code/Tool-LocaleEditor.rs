use std::error::Error;
use std::path::{Path, PathBuf};
use crate::csv_loader::{
    load_csv_file,
    load_csv_file_with_delimiter,
    CsvDelimiter,
    LocalizationCsv
};

#[derive(Debug, Default)]
pub struct LocalizationDocument {
    path: Option<PathBuf>,
    data: Option<LocalizationCsv>
}

impl LocalizationDocument {
    pub fn new() -> Self {
        return Self::default();
    }

    pub fn load(
        &mut self,
        path: &Path
    ) -> Result<(), Box<dyn Error>> {
        let data = load_csv_file(path)?;

        self.path = Some(path.to_path_buf());
        self.data = Some(data);

        return Ok(());
    }

    pub fn load_with_delimiter(
        &mut self,
        path: &Path,
        delimiter: CsvDelimiter
    ) -> Result<(), Box<dyn Error>> {
        let data = load_csv_file_with_delimiter(path, Some(delimiter))?;

        self.path = Some(path.to_path_buf());
        self.data = Some(data);

        return Ok(());
    }

    pub fn path(&self) -> Option<&Path> {
        return self.path.as_deref();
    }

    pub fn data(&self) -> Option<&LocalizationCsv> {
        return self.data.as_ref();
    }

    pub fn clear(&mut self) {
        self.path = None;
        self.data = None;
    }
}