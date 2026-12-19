use quick_xml::Reader;
use quick_xml::events::Event;
use std::collections::HashMap;
use std::error::Error;
use std::path::{Path, PathBuf};

pub struct LocaleProject {
    pub version: u32,
    pub files_directory: PathBuf,
    pub files: Vec<ProjectFile>,
    pub options: HashMap<String, String>,
}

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

    loop {
        match reader.read_event()? {
            Event::Start(element) if element.name().as_ref() == "project" => {
                if root_seen {
                    return Err("project contains multiple root elements".into());
                }

                root_seen = true;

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

            Event::Start(element) if element.name().as_ref() == "files" => {
                if !root_seen || files_seen {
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
                let mut file_path = None;

                for attribute in element.attributes() {
                    let attribute = attribute?;

                    if attribute.key.as_ref() == "path" {
                        file_path = Some(attribute.value.into_owned());
                    }
                }

                project.files.push(ProjectFile {
                    path: PathBuf::from(file_path.ok_or("file path is missing")?),
                });
            }

            Event::Start(element) if element.name().as_ref() == "options" => {
                if !root_seen || options_seen {
                    return Err("invalid options section".into());
                }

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
