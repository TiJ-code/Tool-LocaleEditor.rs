use std::error::Error;
use std::path::{Path, PathBuf};
use crate::csv_loader::{load_csv_file, load_csv_file_with_delimiter, CsvDelimiter, LocalizationCsv, save_csv_file};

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
    ) -> Result<(), Box<dyn Error>> {
        let data: LocalizationCsv = load_csv_file(path)?;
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
    ) -> Result<(), Box<dyn Error>> {
        let data = load_csv_file_with_delimiter(path, Some(delimiter))?;

        self.path = Some(path.to_path_buf());
        self.data = Some(data);
        self.delimiter = Some(delimiter);
        self.dirty = false;

        return Ok(());
    }
    
    pub fn save(&mut self) -> Result<(), Box<dyn Error>> {
        let path = self
            .path
            .clone()
            .ok_or("cannot save without a document path")?;
        
        let data = self
            .data
            .as_ref()
            .ok_or("cannot save without a loaded document data")?;
        
        save_csv_file(path, data)?;
        self.dirty = false;
        
        return Ok(());
    }
    
    pub fn save_as(&mut self, path: &Path) -> Result<(), Box<dyn Error>> {
        let data = self
            .data
            .as_ref()
            .ok_or("cannot save without a loaded document")?;
        
        save_csv_file(path, data)?;
        
        self.path = Some(path.to_path_buf());
        self.dirty = false;
        
        return Ok(());
    }

    pub fn update_value(
        &mut self,
        row_index: usize,
        locale_index: usize,
        value: String
    ) -> Result<(), Box<dyn Error>> {
        let data = self
            .data
            .as_mut()
            .ok_or("cannot edit without a loaded document")?;

        let row = data
            .rows
            .get_mut(row_index)
            .ok_or("translation row index is out of range")?;

        let translation = row
            .values
            .get_mut(locale_index)
            .ok_or("locale column index is out of range")?;
        
        if *translation != value {
            *translation = value;
            self.dirty = true;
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