use locale_editor::project::{load_project, LoadedProjectFile, LocaleProject, ProjectFile, save_project};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use locale_editor::csv_loader::{CsvDelimiter, LocalizationCsv, LocalizationRow};

fn temporary_path(name: &str) -> PathBuf {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock should be valid")
        .as_nanos();

    return std::env::temp_dir().join(format!("locale-editor-project-{name}-{timestamp}.lep"));
}

fn write_project(path: &PathBuf, contents: &str) {
    fs::write(path, contents).expect("project file should be written");
}

fn valid_project() -> &'static str {
    return r#"<?xml version="1.0" encoding="UTF-8"?>
<project version="1">
    <files directory="translations">
        <file path="display.csv"/>
        <file path="menu.csv"/>
    </files>
    <options>
        <option key="project.name" value="project"/>
        <option key="file.format" value="csv"/>
    </options>
</project>"#;
}

#[test]
fn loads_a_valid_project() {
    let path = temporary_path("valid");
    write_project(&path, valid_project());

    let project = load_project(&path).expect("project should load");

    assert_eq!(
        project,
        LocaleProject {
            version: 1,
            files_directory: PathBuf::from("translations"),
            files: vec![
                ProjectFile {
                    path: PathBuf::from("display.csv")
                },
                ProjectFile {
                    path: PathBuf::from("menu.csv")
                }
            ],
            options: [
                ( "project.name".to_owned(), "project".to_owned() ),
                ( "file.format".to_owned(), "csv".to_owned() )
            ].into_iter().collect()
        }
    );

    fs::remove_file(&path).expect("project file should be removed");
}

#[test]
fn resolves_tracked_files_relative_to_the_project_file() {
    let path = PathBuf::from("/tmp/example/project.lep");

    let project = LocaleProject {
        version: 1,
        files_directory: PathBuf::from("translations"),
        files: vec![
            ProjectFile {
                path: PathBuf::from("display.csv")
            }
        ],
        options: Default::default()
    };

    assert_eq!(
        project.resolve_file_path(&path, &project.files[0]),
        PathBuf::from("/tmp/example/translations/display.csv")
    );
}

#[test]
fn rejects_missing_project_version() {
    let path = temporary_path("missing-version");

    write_project(
        &path,
        r#"<project>
            <files directory="translations"/>
            <options/>
        </project>"#
    );

    let error = load_project(&path).expect_err("project should be rejected");

    assert!(error.to_string().contains("project version is missing"));

    fs::remove_file(&path).expect("project file should be removed");
}

#[test]
fn rejects_unsupported_project_version() {
    let path = temporary_path("unsupported-version");
    write_project(
        &path,
        r#"<project version="2">
            <files directory="translations"/>
            <options/>
        </project>"#,
    );

    let error = load_project(&path).expect_err("project should be rejected");

    assert!(error.to_string().contains("unsupported project version: 2"));

    fs::remove_file(path).expect("project file should be removed");
}

#[test]
fn rejects_missing_files_section() {
    let path = temporary_path("missing-files");
    write_project(&path, r#"<project version="1"><options/></project>"#);

    let error = load_project(&path).expect_err("project should be rejected");

    assert!(error.to_string().contains("files section is missing"));

    fs::remove_file(path).expect("project file should be removed");
}

#[test]
fn rejects_missing_files_directory() {
    let path = temporary_path("missing-directory");
    write_project(
        &path,
        r#"<project version="1">
            <files/>
            <options/>
        </project>"#,
    );

    let error = load_project(&path).expect_err("project should be rejected");

    assert!(error.to_string().contains("files directory is missing"));

    fs::remove_file(path).expect("project file should be removed");
}

#[test]
fn rejects_missing_file_path() {
    let path = temporary_path("missing-file-path");
    write_project(
        &path,
        r#"<project version="1">
            <files directory="translations">
                <file/>
            </files>
            <options/>
        </project>"#,
    );

    let error = load_project(&path).expect_err("project should be rejected");

    assert!(error.to_string().contains("file path is missing"));

    fs::remove_file(path).expect("project file should be removed");
}

#[test]
fn rejects_missing_options_section() {
    let path = temporary_path("missing-options");
    write_project(
        &path,
        r#"<project version="1">
            <files directory="translations"/>
        </project>"#,
    );

    let error = load_project(&path).expect_err("project should be rejected");

    assert!(error.to_string().contains("options section is missing"));

    fs::remove_file(path).expect("project file should be removed");
}

#[test]
fn rejects_missing_option_key() {
    let path = temporary_path("missing-option-key");
    write_project(
        &path,
        r#"<project version="1">
            <files directory="translations"/>
            <options>
                <option value="csv"/>
            </options>
        </project>"#,
    );

    let error = load_project(&path).expect_err("project should be rejected");

    assert!(error.to_string().contains("option key is missing"));

    fs::remove_file(path).expect("project file should be removed");
}

#[test]
fn rejects_missing_option_value() {
    let path = temporary_path("missing-option-value");
    write_project(
        &path,
        r#"<project version="1">
            <files directory="translations"/>
            <options>
                <option key="file.format"/>
            </options>
        </project>"#,
    );

    let error = load_project(&path).expect_err("project should be rejected");

    assert!(error.to_string().contains("option value is missing"));

    fs::remove_file(path).expect("project file should be removed");
}

#[test]
fn rejects_malformed_xml() {
    let path = temporary_path("malformed");
    write_project(&path, r#"<project version="1"><files>"#);

    assert!(load_project(&path).is_err());

    fs::remove_file(path).expect("project file should be removed");
}

#[test]
fn rejects_an_invalid_root_element() {
    let path = temporary_path("invalid-root");
    write_project(
        &path,
        r#"<workspace version="1">
            <files directory="translations"/>
            <options/>
        </workspace>"#,
    );

    let error = load_project(&path).expect_err("project should be rejected");

    assert!(error.to_string().contains("project root element is missing"));

    fs::remove_file(path).expect("project file should be removed");
}

#[test]
fn rejects_file_outside_files_section() {
    let path = temporary_path("file-outside-section");
    write_project(
        &path,
        r#"<project version="1">
            <file path="display.csv"/>
            <files directory="translations"/>
            <options/>
        </project>"#,
    );

    assert!(load_project(&path).is_err());

    fs::remove_file(path).expect("project file should be removed");
}

#[test]
fn rejects_option_outside_options_section() {
    let path = temporary_path("option-outside-section");
    write_project(
        &path,
        r#"<project version="1">
            <option key="file.format" value="csv"/>
            <files directory="translations"/>
            <options/>
        </project>"#,
    );

    assert!(load_project(&path).is_err());

    fs::remove_file(path).expect("project file should be removed");
}

#[test]
fn discovers_matching_files_in_the_project_directory() {
    let root = temporary_path("discovery");
    let translations = root.join("translations");

    fs::create_dir_all(&translations).expect("translation directory should be created");
    fs::write(translations.join("menu.csv"), "key,en\nmenu.file,File\n")
        .expect("CSV file should be written");
    fs::write(translations.join("display.csv"), "key,en\nwindow.title,Title\n")
        .expect("CSV file should be written");
    fs::write(translations.join("notes.txt"), "not a locale file")
        .expect("text file should be written");

    let project_path = root.join("project.lep");
    let project = LocaleProject {
        version: 1,
        files_directory: PathBuf::from("translations"),
        files: Vec::new(),
        options: [(
            "file.format".to_owned(),
            "csv".to_owned()
            )].into_iter().collect()
    };

    let files = project
        .discover_files(&project_path)
        .expect("matching files should be discovered");

    assert_eq!(
        files,
        vec![
            ProjectFile {
                path: PathBuf::from("display.csv"),
            },
            ProjectFile {
                path: PathBuf::from("menu.csv"),
            }
        ]
    );

    fs::remove_dir_all(root).expect("temporary directory should be removed");
}

#[test]
fn discovery_returns_an_error_when_the_project_directory_is_missing() {
    let root = temporary_path("discovery-missing");

    let project_path = root.join("project.lep");
    let project = LocaleProject {
        version: 1,
        files_directory: PathBuf::from("translations"),
        files: Vec::new(),
        options: Default::default()
    };

    assert!(project.discover_files(&project_path).is_err());
}

#[test]
fn discovery_ignores_directories_and_other_extensions() {
    let root = temporary_path("discovery-filter");
    let translations = root.join("translations");

    fs::create_dir_all(&translations).expect("translation directory should be created");
    fs::write(translations.join("valid.csv"), "key,en\nkey,value\n")
        .expect("CSV file should be written");
    fs::write(translations.join("ignored.CSV"), "key,en\nkey,value\n")
        .expect("uppercase extension file should be written");

    let project_path = root.join("project.lep");
    let project = LocaleProject {
        version: 1,
        files_directory: PathBuf::from("translations"),
        files: Vec::new(),
        options: [(
            "file.format".to_owned(),
            "csv".to_owned()
        )].into_iter().collect()
    };

    let files = project
        .discover_files(&project_path)
        .expect("directory scan should succeed");

    assert_eq!(
        files,
        vec![
            ProjectFile {
                path: PathBuf::from("ignored.CSV"),
            },
            ProjectFile {
                path: PathBuf::from("valid.csv"),
            }
        ]
    );

    fs::remove_dir_all(root).expect("temporary directory should be removed");
}

#[test]
fn discovery_preserves_missing_tracked_files_and_deduplicates_existing_files() {
    let root = temporary_path("discovery-tracked");
    let translations = root.join("translations");

    fs::create_dir_all(&translations).expect("translation directory should be created");
    fs::write(translations.join("present.csv"), "key,en\nkey,value\n")
        .expect("CSV file should be written");

    let project_path = root.join("project.lep");
    let project = LocaleProject {
        version: 1,
        files_directory: PathBuf::from("translations"),
        files: vec![
            ProjectFile {
                path: PathBuf::from("missing.csv"),
            },
            ProjectFile {
                path: PathBuf::from("present.csv"),
            },
        ],
        options: [(
            "file.format".to_owned(),
            "csv".to_owned()
        )].into_iter().collect()
    };

    let files = project
        .discover_files(&project_path)
        .expect("directory scan should succeed");

    assert_eq!(
        files,
        vec![
            ProjectFile {
                path: PathBuf::from("missing.csv"),
            },
            ProjectFile {
                path: PathBuf::from("present.csv"),
            },
        ]
    );

    fs::remove_dir_all(root).expect("temporary directory should be removed");
}

#[test]
fn reads_the_configured_file_extension() {
    let project = LocaleProject {
        options: [(
            "file.format".to_owned(),
            "csv".to_owned()
        )].into_iter().collect(),
        ..LocaleProject::new()
    };

    assert_eq!(project.file_format().expect("extension should load"), "csv");
}

#[test]
fn rejects_a_missing_file_extension_option() {
    let project = LocaleProject::new();

    let error = project
        .file_format()
        .expect_err("missing extension should fail");

    assert!(error.to_string().contains("project option 'file.format' is missing"));
}

#[test]
fn rejects_an_empty_file_extension_option() {
    let project = LocaleProject {
        options: [(
            "file.format".to_owned(),
            " ".to_owned()
            )].into_iter().collect(),
        ..LocaleProject::new()
    };

    let error = project
        .file_format()
        .expect_err("empty extension should be rejected");

    assert!(error.to_string().contains("project option 'file.format' is empty"));
}

#[test]
fn loads_existing_project_files() {
    let root = temporary_path("load-files");
    let translations = root.join("translations");

    fs::create_dir_all(&translations).expect("translation directory should be created");
    fs::write(
        translations.join("menu.csv"),
        "key,en\nmenu.file,File\n"
    ).expect("CSV file should be written");

    let project_path = root.join("project.lep");
    let project = LocaleProject {
        version: 1,
        files_directory: PathBuf::from("translations"),
        files: vec![
            ProjectFile {
                path: PathBuf::from("menu.csv")
            },
            ProjectFile {
                path: PathBuf::from("missing.csv")
            }
        ],
        options: [
            ("file.format".to_owned(), "csv".to_owned()),
            ("file.csv.delimiter".to_owned(), "comma".to_owned())
        ].into_iter().collect()
    };

    let files = project
        .load_files(&project_path)
        .expect("existing project files should load");

    assert_eq!(
        files,
        vec![
            LoadedProjectFile {
                file: ProjectFile {
                    path: PathBuf::from("menu.csv")
                },
                data: LocalizationCsv {
                    key_header: "key".to_owned(),
                    locale_headers: vec!["en".to_owned()],
                    rows: vec![LocalizationRow {
                        key: "menu.file".to_owned(),
                        values: vec!["File".to_owned()]
                    }],
                    delimiter: CsvDelimiter::Comma
                }
            }
        ]
    );

    fs::remove_dir_all(root).expect("temporary directory should be removed");
}

#[test]
fn rejects_invalid_existing_project_files() {
    let root = temporary_path("load-invalid");
    let translations = root.join("translations");

    fs::create_dir_all(&translations).expect("translation directory should be created");
    fs::write(translations.join("broken.csv"), "key,en\ninvalid")
        .expect("invalid CSV file should be written");

    let project_path = root.join("project.lep");
    let project = LocaleProject {
        version: 1,
        files_directory: PathBuf::from("translations"),
        files: vec![ProjectFile {
            path: PathBuf::from("broken.csv"),
        }],
        options: [
            ("file.format".to_owned(), "csv".to_owned()),
            ("file.csv.delimiter".to_owned(), "comma".to_owned()),
        ].into_iter().collect(),
    };

    let error = project
        .load_files(&project_path)
        .expect_err("invalid CSV should be rejected");

    assert!(error.to_string().contains("could not load"));
    assert!(error.to_string().contains("broken.csv"));

    fs::remove_dir_all(root).expect("temporary directory should be removed");
}

#[test]
fn saves_and_reloads_a_project() {
    let path = temporary_path("save-round-trip");

    let project = LocaleProject {
        version: 1,
        files_directory: PathBuf::from("translations"),
        files: vec![
            ProjectFile {
                path: PathBuf::from("menu.csv")
            },
            ProjectFile {
                path: PathBuf::from("display.csv")
            }
        ],
        options: [
            ("file.csv.delimiter".to_owned(), "semicolon".to_owned()),
            ("file.format".to_owned(), "csv".to_owned())
        ].into_iter().collect()
    };

    save_project(&path, &project).expect("project should save");

    let loaded: LocaleProject = load_project(&path).expect("saved project should reload");

    assert_eq!(loaded, project);

    fs::remove_file(path).expect("temporary project file should be removed");
}

#[test]
fn accepts_csv_files_with_the_configured_key_header() {
    let root = temporary_path("key-header-valid");
    let translations = root.join("translations");

    fs::create_dir_all(&translations).expect("translation directory should be created");

    fs::write(translations.join("menu.csv"), "translation_key,en\nmenu.file,File\n")
        .expect("CSV file should be written");

    let project_path = root.join("project.lep");
    let project = LocaleProject {
        version: 1,
        files_directory: PathBuf::from("translations"),
        files: vec![ProjectFile {
            path: PathBuf::from("menu.csv")
        }],
        options: [
            ("file.format".to_owned(), "csv".to_owned()),
            (
                "file.csv.key-header".to_owned(),
                "translation_key".to_owned()
            )
        ].into_iter().collect()
    };

    let files = project
        .load_files(&project_path)
        .expect("matching key header should be accepted");

    assert_eq!(files.len(), 1);
    assert_eq!(files[0].data.key_header, "translation_key");

    fs::remove_dir_all(root).expect("temporary directory should be removed");
}

#[test]
fn rejects_csv_files_with_an_unexpected_key_header() {
    let root = temporary_path("key-header-invalid");
    let translations = root.join("translations");

    fs::create_dir_all(&translations).expect("translation directory should be created");

    fs::write(translations.join("menu.csv"), "key,en\nmenu.file,File\n")
        .expect("CSV file should be written");

    let project_path = root.join("project.lep");
    let project = LocaleProject {
        version: 1,
        files_directory: PathBuf::from("translations"),
        files: vec![ProjectFile {
            path: PathBuf::from("menu.csv")
        }],
        options: [
            ("file.format".to_owned(), "csv".to_owned()),
            (
                "file.csv.key-header".to_owned(),
                "translation_key".to_owned()
            )
        ].into_iter().collect()
    };

    let error = project
        .load_files(&project_path)
        .expect_err("unexpected key header should be rejected");

    let message = error.to_string();

    assert!(message.contains("menu.csv"));
    assert!(message.contains("key"));
    assert!(message.contains("translation_key"));

    fs::remove_dir_all(root).expect("temporary directory should be removed");
}

#[test]
fn accepts_any_csv_key_header_when_the_option_is_absent() {
    let root = temporary_path("key-header-default");
    let translations = root.join("translations");

    fs::create_dir_all(&translations).expect("translation directory should be created");

    fs::write(translations.join("menu.csv"), "tkey,en\nmenu.file,File\n")
        .expect("CSV file should be written");

    let project_path = root.join("project.lep");
    let project = LocaleProject {
        version: 1,
        files_directory: PathBuf::from("translations"),
        files: vec![ProjectFile {
            path: PathBuf::from("menu.csv")
        }],
        options: [(
            "file.format".to_owned(),
            "csv".to_owned()
        )].into_iter().collect()
    };

    let files = project
        .load_files(&project_path)
        .expect("custom key header should be accepted by default");

    assert_eq!(files[0].data.key_header, "tkey");

    fs::remove_dir_all(root).expect("temporary directory should be removed");
}

#[test]
fn rejects_an_empty_configured_csv_key_header() {
    let root = temporary_path("key-header-empty");
    let translations = root.join("translations");

    fs::create_dir_all(&translations).expect("translation directory should be created");

    fs::write(translations.join("menu.csv"), "key,en\nmenu.file,File\n")
        .expect("CSV file should be written");

    let project_path = root.join("project.lep");
    let project = LocaleProject {
        version: 1,
        files_directory: PathBuf::from("translations"),
        files: vec![ProjectFile {
            path: PathBuf::from("menu.csv")
        }],
        options: [
            ("file.format".to_owned(), "csv".to_owned()),
            ("file.csv.key-header".to_owned(), " ".to_owned())
        ].into_iter().collect()
    };

    let error = project
        .load_files(&project_path)
        .expect_err("empty key header should be rejected");

    assert!(error.to_string().contains("project CSV key header is empty"));

    fs::remove_dir_all(root).expect("temporary directory should be removed");
}
