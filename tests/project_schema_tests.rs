use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use locale_editor::project::{load_project, PROJECT_V1_XSD};

fn temporary_path(name: &str) -> PathBuf {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock should be valid")
        .as_nanos();

    return std::env::temp_dir().join(format!("locale-editor-schema-{name}-{timestamp}.lep"));
}

fn write_project(path: &PathBuf, contents: &str) {
    fs::write(path, contents).expect("project file should be written");
}

#[test]
fn embeds_a_non_empty_project_schema() {
    assert!(!PROJECT_V1_XSD.trim().is_empty());
}

#[test]
fn embeds_an_xml_schema_document() {
    assert!(PROJECT_V1_XSD.contains("<xs:schema"));
    assert!(PROJECT_V1_XSD.contains("</xs:schema>"));
}

#[test]
fn schema_declares_the_project_root() {
    assert!(PROJECT_V1_XSD.contains(r#"<xs:element name="project">"#));
}

#[test]
fn schema_requires_a_project_version() {
    assert!(PROJECT_V1_XSD.contains(
        r#"<xs:attribute name="version" type="xs:positiveInteger" use="required"/>"#
    ));
}

#[test]
fn schema_requires_the_files_directory() {
    assert!(PROJECT_V1_XSD.contains(
        r#"<xs:attribute name="directory" type="xs:string" use="required"/>"#
    ));
}

#[test]
fn schema_requires_file_paths() {
    assert!(PROJECT_V1_XSD.contains(
        r#"<xs:attribute name="path" type="xs:string" use="required"/>"#
    ));
}

#[test]
fn schema_requires_option_keys_and_values() {
    assert!(PROJECT_V1_XSD.contains(
        r#"<xs:attribute name="key" type="xs:token" use="required"/>"#
    ));
    assert!(PROJECT_V1_XSD.contains(
        r#"<xs:attribute name="value" type="xs:token" use="required"/>"#
    ));
}

#[test]
fn valid_project_is_accepted_with_embedded_schema_available() {
    let path = temporary_path("valid");

    write_project(
        &path,
        r#"<?xml version="1.0" encoding="utf-8"?>
<project version="1">
    <files directory="translations">
        <file path="display.csv"/>
    </files>
    <options>
        <option key="project.name" value="project"/>
    </options>
</project>"#
    );

    let result = load_project(&path);

    assert!(result.is_ok());

    fs::remove_file(path).expect("project file should be removed");
}

#[test]
fn invalid_project_is_rejected() {
    let path = temporary_path("invalid");

    write_project(
        &path,
        r#"<?xml version="1.0" encoding="utf-8"?>
<project version="1">
    <files>
        <file/>
    </files>
    <options/>
</project>"#,
    );

    let result = load_project(&path);

    assert!(result.is_err());

    fs::remove_file(path).expect("project file should be removed");
}
