use quick_xml::{Reader, Writer};
use quick_xml::events::{BytesDecl, BytesEnd, BytesStart, Event};
use std::collections::HashMap;
use std::error::Error;
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use libxml::parser::Parser;
use libxml::schemas::{SchemaParserContext, SchemaValidationContext};
use crate::csv_loader::{load_csv_file_with_delimiter, CsvDelimiter, LocalizationCsv};

pub const PROJECT_V1_XSD: &str = include_str!("../resources/project/v1/project.xsd");

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocaleProject {
    pub version: u32,
    pub files_directory: PathBuf,
    pub files: Vec<ProjectFile>,
    pub options: HashMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectFile {
    pub path: PathBuf,
}

#[derive(Debug, PartialEq, Eq)]
pub struct LoadedProjectFile {
    pub file: ProjectFile,
    pub data: LocalizationCsv
}

impl LocaleProject {
    pub fn new() -> Self {
        return Self {
            version: 1,
            files_directory: PathBuf::from("."),
            files: Vec::new(),
            options: HashMap::new(),
        };
    }

    pub fn resolve_file_path(&self, project_path: &Path, file: &ProjectFile) -> PathBuf {
        return project_path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join(&self.files_directory)
            .join(&file.path);
    }
    
    pub fn discover_files(
        &self,
        project_path: &Path,
    ) -> Result<Vec<ProjectFile>, Box<dyn Error>> {
        let extension = self.file_format()?;

        let directory: PathBuf = project_path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join(&self.files_directory);
        
        let mut discovered: Vec<ProjectFile> = self.files.clone();
        
        for entry in fs::read_dir(&directory)? {
            let path: PathBuf = entry?.path();
            
            if !path.is_file() {
                continue;
            }
            
            let extension_matches: bool = path
                .extension()
                .and_then(|value| value.to_str())
                .map(|value| value.eq_ignore_ascii_case(extension))
                .unwrap_or(false);

            if !extension_matches {
                continue;
            }
            
            let relative_path: PathBuf = path
                .strip_prefix(&directory)?
                .to_path_buf();
            
            let file = ProjectFile {
                path: relative_path,
            };

            if !discovered.iter().any(|tracked| tracked.path == file.path) {
                discovered.push(file);
            }
        }
        
        discovered.sort_by(|left, right| left.path.cmp(&right.path));
        
        return Ok(discovered);
    }

    pub fn file_format(&self) -> Result<&str, Box<dyn Error>> {
        let extension = self
            .options
            .get("file.format")
            .ok_or("project option 'file.format' is missing")?;

        if extension.trim().is_empty() {
            return Err("project option 'file.format' is empty")?;
        }

        return Ok(extension.as_str());
    }

    pub fn load_files(
        &self,
        project_path: &Path,
    ) -> Result<Vec<LoadedProjectFile>, Box<dyn Error>> {
        let format: &str = self.file_format()?;

        if !format.eq_ignore_ascii_case("csv") {
            return Err(format!("unsupported project file format: {format}").into());
        }

        let delimiter: Option<CsvDelimiter> = self
            .options
            .get("file.csv.delimiter")
            .map(|value| match value.to_ascii_lowercase().as_str() {
                "comma" => Ok::<CsvDelimiter, Box<dyn Error>>(CsvDelimiter::Comma),
                "semicolon" => Ok::<CsvDelimiter, Box<dyn Error>>(CsvDelimiter::Semicolon),
                _ => Err(format!("unsupported project file delimiter: {value}").into())
            })
            .transpose()?;

        let files: Vec<ProjectFile> = self.discover_files(project_path)?;
        let mut loaded: Vec<LoadedProjectFile> = Vec::new();

        for file in files {
            let path: PathBuf = self.resolve_file_path(project_path, &file);

            if !path.is_file() {
                continue;
            }

            let data: LocalizationCsv = load_csv_file_with_delimiter(&path, delimiter)
                .map_err(|error| format!("could not load '{}': {error}", path.display()))?;

            if let Some(expected_key_header) = self.options.get("file.csv.key-header") {
                if expected_key_header.trim().is_empty() {
                    return Err("project CSV key header is empty".into());
                }

                if data.key_header != *expected_key_header {
                    return Err(format!(
                        "CSV file '{}' has key header '{}', expected '{}'",
                        path.display(),
                        data.key_header,
                        expected_key_header
                    ).into());
                }
            }

            loaded.push(LoadedProjectFile {
                file,
                data
            });
        }

        return Ok(loaded);
    }
}

pub fn load_project(path: impl AsRef<Path>) -> Result<LocaleProject, Box<dyn Error>> {
    let path: &Path = path.as_ref();
    let contents: String = std::fs::read_to_string(path)?;

    validate_project_xml(&contents)?;

    let mut reader: Reader<&[u8]> = Reader::from_str(&contents);
    reader.config_mut().trim_text(true);

    let mut project: LocaleProject = LocaleProject::new();
    let mut root_seen: bool = false;
    let mut files_seen: bool = false;
    let mut options_seen: bool = false;
    let mut context: Vec<String> = Vec::new();
    let mut pending_file_path: Option<String> = None;

    loop {
        match reader.read_event()? {
            Event::Start(element) if element.name().as_ref() == "project" => {
                root_seen = true;
                context.push("project".to_owned());

                for attribute in element.attributes() {
                    let attribute = attribute?;

                    match attribute.key.as_ref() {
                        "version" => {
                            project.version = attribute.value.parse::<u32>()?;
                        }
                        _ => {}
                    }
                }

                if project.version != 1 {
                    return Err(format!("unsupported project version: {}", project.version).into());
                }
            }

            Event::Start(element) if element.name().as_ref() == "files" => {
                files_seen = true;
                context.push("files".to_owned());

                for attribute in element.attributes() {
                    let attribute = attribute?;

                    if attribute.key.as_ref() == "directory" {
                        project.files_directory = PathBuf::from(attribute.value.into_owned());
                    }
                }
            }

            Event::Empty(element) if element.name().as_ref() == "files" => {
                files_seen = true;

                for attribute in element.attributes() {
                    let attribute = attribute?;

                    if attribute.key.as_ref() == "directory" {
                        project.files_directory = PathBuf::from(attribute.value.into_owned());
                    }
                }
            }

            Event::Empty(element) if element.name().as_ref() == "file" => {
                for attribute in element.attributes() {
                    let attribute = attribute?;

                    if attribute.key.as_ref() == "path" {
                        project.files.push(ProjectFile {
                            path: PathBuf::from(attribute.value.into_owned()),
                        });
                    }
                }
            }

            Event::Start(element) if element.name().as_ref() == "file" => {
                for attribute in element.attributes() {
                    let attribute = attribute?;

                    if attribute.key.as_ref() == "path" {
                        pending_file_path = Some(attribute.value.into_owned());
                    }
                }
                context.push("file".to_owned());
            }

            Event::Start(element) if element.name().as_ref() == "options" => {
                options_seen = true;
                context.push("options".to_owned());
            }

            Event::Empty(element) if element.name().as_ref() == "options" => {
                options_seen = true;
            }

            Event::Empty(element) if element.name().as_ref() == "option" => {
                let mut key = None;
                let mut value = None;

                for attribute in element.attributes() {
                    let attribute = attribute?;

                    match attribute.key.as_ref() {
                        "key" => {
                            key = Some(attribute.value.into_owned());
                        }
                        "value" => {
                            value = Some(attribute.value.into_owned());
                        }
                        _ => {}
                    }
                }

                project.options.insert(
                    key.ok_or("option key is missing")?,
                    value.ok_or("option value is missing")?,
                );
            }

            Event::End(element) if element.name().as_ref() == "files" => {
                if context.pop().as_deref() != Some("files") {
                    return Err("invalid files section".into());
                }
            }

            Event::End(element) if element.name().as_ref() == "file" => {
                if context.pop().as_deref() != Some("file") {
                    return Err("invalid file element".into());
                }

                project.files.push(ProjectFile {
                    path: PathBuf::from(
                        pending_file_path
                            .take()
                            .ok_or("file path is missing")?,
                    ),
                });
            }

            Event::End(element) if element.name().as_ref() == "options" => {
                if context.pop().as_deref() != Some("options") {
                    return Err("invalid options section".into());
                }
            }

            Event::End(element) if element.name().as_ref() == "project" => {
                if context.pop().as_deref() != Some("project") {
                    return Err("invalid project root".into());
                }
            }

            Event::Start(element) | Event::Empty(element) => {
                return Err(format!(
                    "unexpected project element: {}",
                    element.name().as_ref()
                )
                .into());
            }

            Event::Eof => break,
            _ => {}
        }
    }

    if !root_seen {
        return Err("project root element is missing".into());
    }

    if !files_seen {
        return Err("files section is missing".into());
    }

    if !options_seen {
        return Err("options section is missing".into());
    }

    return Ok(project);
}

pub fn save_project(
    path: impl AsRef<Path>,
    project: &LocaleProject
) -> Result<(), Box<dyn Error>> {
    let path: &Path = path.as_ref();
    let mut writer = Writer::new_with_indent(Cursor::new(Vec::new()), b' ', 4);

    writer.write_event(Event::Decl(BytesDecl::new(
        "1.0",
        Some("utf-8"),
        None
    )))?;

    let version: String = project.version.to_string();

    let mut project_element = BytesStart::new("project");
    project_element.push_attribute(("version", version.as_str()));
    writer.write_event(Event::Start(project_element))?;

    let directory = project.files_directory.to_string_lossy();
    let mut files_element = BytesStart::new("files");
    files_element.push_attribute(("directory", directory.as_ref()));
    writer.write_event(Event::Start(files_element))?;

    for file in &project.files {
        let file_path = file.path.to_string_lossy();

        let mut file_element = BytesStart::new("file");
        file_element.push_attribute(("path", file_path.as_ref()));
        writer.write_event(Event::Empty(file_element))?;
    }

    writer.write_event(Event::End(BytesEnd::new("files")))?;

    writer.write_event(Event::Start(BytesStart::new("options")))?;

    let mut options: Vec<(&String, &String)> = project.options.iter().collect();
    options.sort_by(|left, right| left.0.cmp(right.0));

    for (key, value) in options {
        let mut option_element = BytesStart::new("option");
        option_element.push_attribute(("key", key.as_str()));
        option_element.push_attribute(("value", value.as_str()));
        writer.write_event(Event::Empty(option_element))?;
    }

    writer.write_event(Event::End(BytesEnd::new("options")))?;
    writer.write_event(Event::End(BytesEnd::new("project")))?;

    let contents = writer.into_inner().into_inner();
    std::fs::write(path, contents)?;

    return Ok(());
}

fn validate_project_xml(contents: &str) -> Result<(), Box<dyn Error>> {
    let parser = Parser::default();
    let document = parser.parse_string(contents)?;

    let mut schema_parser = SchemaParserContext::try_from_buffer(PROJECT_V1_XSD.as_bytes())
        .map_err(|errors| format!("could not parse embedded project schema: {errors:?}"))?;

    let mut validation_context = SchemaValidationContext::from_parser(&mut schema_parser)
            .map_err(|errors| format!("could not create XSD validation context: {errors:?}"))?;

    validation_context
        .validate_document(&document)
        .map_err(|errors| map_schema_errors(&errors))?;

    Ok(())
}

fn map_schema_errors(errors: &[libxml::error::StructuredError]) -> Box<dyn Error> {
    let message = errors
        .iter()
        .map(|error| format!("{error:?}"))
        .collect::<Vec<_>>()
        .join(" ");

    let mapped = if message.contains("attribute 'version' is required") {
        "project version is missing"
    } else if message.contains("attribute 'directory' is required") {
        "files directory is missing"
    } else if message.contains("attribute 'path' is required") {
        "file path is missing"
    } else if message.contains("attribute 'key' is required") {
        "option key is missing"
    } else if message.contains("attribute 'value' is required") {
        "option value is missing"
    } else if message.contains("No matching global declaration") {
        "project root element is missing"
    } else if message.contains("Expected is ( files )") {
        "files section is missing"
    } else if message.contains("Expected is ( options )") {
        "options section is missing"
    } else {
        return format!("project XML does not match its schema: {message}").into();
    };

    mapped.into()
}
