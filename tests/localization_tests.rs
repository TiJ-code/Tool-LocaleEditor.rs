use std::fs;
use std::path::PathBuf;
use locale_editor::localization::LocalizationDocument;

fn temporary_csv_path(name: &str) -> PathBuf {
    return std::env::temp_dir().join(format!(
        "locale-editor-{name}-{}.csv",
        std::process::id()
    ));
}

#[test]
fn loads_and_exposes_document_data() {
    let path = temporary_csv_path("load");

    fs::write(
        &path,
        "key,en_GB,dk_DK\nhello,Hello,Hej\n"
    ).expect("failed to write test CSV file");

    let mut document = LocalizationDocument::new();
    document.load(&path).expect("failed to load document");

    assert_eq!(document.path(), Some(path.as_path()));

    let data = document.data().expect("document data is missing");
    assert_eq!(data.key_header, "key");
    assert_eq!(data.locale_headers, vec!["en_GB", "dk_DK"]);
    assert_eq!(data.rows.len(), 1);

    fs::remove_file(path).expect("failed to remove test CSV file");
}

#[test]
fn clear_removes_loaded_document() {
    let path = temporary_csv_path("clear");

    fs::write(
        &path,
        "key,en_GB\nhello,Hello\n"
    ).expect("failed to write test CSV file");

    let mut document = LocalizationDocument::new();
    document.load(&path).expect("failed to load document");

    document.clear();

    assert!(document.path().is_none());
    assert!(document.data().is_none());

    fs::remove_file(path).expect("failed to remove test CSV file");
}
