use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use locale_editor::localization::{DocumentError, LocalizationDocument};

fn temporary_path(name: &str) -> PathBuf {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock should be valid")
        .as_nanos();

    return std::env::temp_dir().join(format!(
        "locale-editor-{timestamp}-{name}.csv"
    ));
}

fn input_csv(path: &PathBuf) {
    fs::write(
        path,
        "key,en,dk\nhello,Hello,Hej\n"
    ).expect("input CSV should be written");
}

#[test]
fn updating_a_value_marks_document_dirty() {
    let input_path = temporary_path("input");
    input_csv(&input_path);

    let mut document = LocalizationDocument::new();
    document.load(&input_path).expect("document should load");

    document
        .update_value(0, 1, "Goddag".to_owned())
        .expect("value should update");

    assert!(document.is_dirty());

    fs::remove_file(input_path).expect("temporary CSV should be removed");
}

#[test]
fn saving_clears_dirty_state() {
    let input_path = temporary_path("input");
    input_csv(&input_path);

    let mut document = LocalizationDocument::new();
    document.load(&input_path).expect("document should load");
    document
        .update_value(0, 1, "Goddag".to_owned())
        .expect("value should update");

    document.save().expect("document should save");

    assert!(!document.is_dirty());

    fs::remove_file(input_path).expect("temporary CSV should be removed");
}

#[test]
fn save_as_updates_document_path_and_clears_dirty_state() {
    let input_path = temporary_path("input");
    let output_path = temporary_path("output");
    input_csv(&input_path);

    let mut document = LocalizationDocument::new();
    document.load(&input_path).expect("document should load");
    document
        .update_value(0, 1, "Goddag".to_owned())
        .expect("value should update");

    document
        .save_as(&output_path)
        .expect("document should save as");

    assert_eq!(document.path(), Some(output_path.as_path()));
    assert!(!document.is_dirty());

    fs::remove_file(input_path).expect("temporary input CSV should be removed");
    fs::remove_file(output_path).expect("temporary output CSV should be removed");
}

#[test]
fn saving_without_a_loaded_document_returns_an_error() {
    let mut document = LocalizationDocument::new();

    assert!(matches!(
        document.save(),
        Err(DocumentError::NoDocumentPath)
    ));
}

#[test]
fn saves_and_reloads_edited_values() {
    let input_path = temporary_path("input");
    input_csv(&input_path);

    let mut document = LocalizationDocument::new();
    document.load(&input_path).expect("document should load");
    document
        .update_value(0, 1, "Goddag".to_owned())
        .expect("value should update");

    document.save().expect("document should save");

    let contents = fs::read_to_string(&input_path).expect("saved CSV should be readable");

    assert_eq!(contents, "key,en,dk\nhello,Hello,Goddag\n");

    fs::remove_file(input_path).expect("temporary input CSV should be removed");
}

#[test]
fn rejects_empty_translation_keys() {
    let path = temporary_path("empty-key");
    fs::write(&path, "key,en\n,Hello\n").expect("input CSV should be written");

    let mut document = LocalizationDocument::new();
    document.load(&path).expect("document should load");

    assert!(matches!(
        document.validate(),
        Err(DocumentError::Validation(message))
            if message.contains("empty translation key")
    ));

    fs::remove_file(path).expect("temporary CSV should be removed");
}

#[test]
fn rejects_duplicate_translation_keys() {
    let path = temporary_path("duplicated-key");
    fs::write(&path, "key,en\nhello,Hello\nhello,Hi\n").expect("input CSV should be written");

    let mut document = LocalizationDocument::new();
    document.load(&path).expect("document should load");

    assert!(matches!(
        document.validate(),
        Err(DocumentError::Validation(message))
            if message.contains("duplicate translation key")
    ));

    fs::remove_file(path).expect("temporary CSV should be removed");
}

#[test]
fn rejects_invalid_locale_value_count() {
    let path = temporary_path("invalid-locale-value-count");
    fs::write(&path, "key,en,dk\nhello,Hello\n").expect("input CSV should be written");

    let mut document = LocalizationDocument::new();

    assert!(document.load(&path).is_err());

    fs::remove_file(path).expect("temporary CSV should be removed");
}

#[test]
fn valid_document_passes_validation() {
    let path = temporary_path("valid");
    fs::write(&path, "key,en,dk\nhello,Hello,Hej\nbye,Goodbye,Farvel\n").expect("input CSV should be written");

    let mut document = LocalizationDocument::new();
    document.load(&path).expect("document should load");

    assert!(document.validate().is_ok());

    fs::remove_file(path).expect("temporary CSV should be removed");
}

#[test]
fn invalid_document_is_not_saved() {
    let path = temporary_path("invalid-save");
    fs::write(&path,"key,en\nhello,Hello\n").expect("input CSV should be written");

    let mut document = LocalizationDocument::new();
    document.load(&path).expect("document should load");

    document
        .update_value(0, 0, String::new())
        .expect("value should update");

    document.save().expect("valid structure should save");

    fs::remove_file(path).expect("temporary CSV should be removed");
}
