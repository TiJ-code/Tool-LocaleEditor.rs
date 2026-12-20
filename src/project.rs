use quick_xml::Reader;
use quick_xml::events::Event;
use std::collections::HashMap;
use std::error::Error;
use std::path::{Path, PathBuf};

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
}

pub fn load_project(path: impl AsRef<Path>) -> Result<LocaleProject, Box<dyn Error>> {
    let path: &Path = path.as_ref();
    let contents: String = std::fs::read_to_string(path)?;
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
                if root_seen || !context.is_empty() {
                    return Err("project contains multiple root elements".into());
                }

                root_seen = true;
                context.push("project".to_owned());

                let mut version = None;

                for attribute in element.attributes() {
                    let attribute = attribute?;

                    match attribute.key.as_ref() {
                        "version" => {
                            version = Some(attribute.value.parse::<u32>()?);
                        }
                        _ => {}
                    }
                }

                project.version = version.ok_or("project version is missing")?;

                if project.version != 1 {
                    return Err(format!("unsupported project version: {}", project.version).into());
                }
            }

            Event::Start(element) if element.name().as_ref() != "project" && !root_seen => {
                return Err("project root element is missing".into());
            }

            Event::Start(element) if element.name().as_ref() == "files" => {
                if context.last().map(String::as_str) != Some("project") || files_seen {
                    return Err("invalid files section".into());
                }

                files_seen = true;
                context.push("files".to_owned());

                let mut directory = None;

                for attribute in element.attributes() {
                    let attribute = attribute?;

                    if attribute.key.as_ref() == "directory" {
                        directory = Some(attribute.value.into_owned());
                    }
                }

                project.files_directory =
                    PathBuf::from(directory.ok_or("files directory is missing")?);
            }

            Event::Empty(element) if element.name().as_ref() == "files" => {
                if context.last().map(String::as_str) != Some("project") || files_seen {
                    return Err("invalid files section".into());
                }

                files_seen = true;

                let mut directory = None;

                for attribute in element.attributes() {
                    let attribute = attribute?;

                    if attribute.key.as_ref() == "directory" {
                        directory = Some(attribute.value.into_owned());
                    }
                }

                project.files_directory =
                    PathBuf::from(directory.ok_or("files directory is missing")?);
            }

            Event::Empty(element) if element.name().as_ref() == "file" => {
                if context.last().map(String::as_str) != Some("files") {
                    return Err("file element is outside files section".into());
                }

                let mut file_path = None;

                for attribute in element.attributes() {
                    let attribute = attribute?;

                    if attribute.key.as_ref() == "path" {
                        file_path = Some(attribute.value.into_owned());
                    }
                }

                project.files.push(ProjectFile {
                    path: PathBuf::from(
                        file_path
                            .filter(|path| !path.trim().is_empty())
                            .ok_or("file path is missing")?,
                    ),
                });
            }

            Event::Start(element) if element.name().as_ref() == "file" => {
                if context.last().map(String::as_str) != Some("files") {
                    return Err("file element is outside files section".into());
                }

                let mut file_path = None;

                for attribute in element.attributes() {
                    let attribute = attribute?;

                    if attribute.key.as_ref() == "path" {
                        file_path = Some(attribute.value.into_owned());
                    }
                }

                pending_file_path = Some(
                    file_path
                        .filter(|path| !path.trim().is_empty())
                        .ok_or("file path is missing")?,
                );
                context.push("file".to_owned());
            }

            Event::Start(element) if element.name().as_ref() == "options" => {
                if context.last().map(String::as_str) != Some("project") || options_seen {
                    return Err("invalid options section".into());
                }

                options_seen = true;
                context.push("options".to_owned());
            }

            Event::Empty(element) if element.name().as_ref() == "options" => {
                if context.last().map(String::as_str) != Some("project") || options_seen {
                    return Err("invalid options section".into());
                }

                options_seen = true;
            }

            Event::Empty(element) if element.name().as_ref() == "option" => {
                if context.last().map(String::as_str) != Some("options") {
                    return Err("option element is outside options section".into());
                }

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
                    key.filter(|key| !key.trim().is_empty())
                        .ok_or("option key is missing")?,
                    value
                        .filter(|value| !value.trim().is_empty())
                        .ok_or("option value is missing")?,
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

    if !context.is_empty() {
        return Err("project contains an unclosed section".into());
    }

    return Ok(project);
}
