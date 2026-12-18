use std::fs;
use std::path::PathBuf;
use locale_editor::csv_loader::load_csv_file;

fn temporary_csv_path() -> PathBuf {
    std::env::temp_dir().join(format!(
        "locale-editor-test-{}.csv",
        std::process::id()
    ))
}

#[test]
fn loads_csv_rows() {
    let path = temporary_csv_path();

    fs::write(&path, "key,en_GB,dk_DK\nhello,Hello,Hej\nbye,Goodbye,Hej hej\n")
        .expect("failed to write test CSV");

    let rows = load_csv_file(&path).expect("failed to load test CSV");

    assert_eq!(
        rows,
        vec![
            vec!["key", "en_GB", "dk_DK"],
            vec!["hello", "Hello", "Hej"],
            vec!["bye", "Goodbye", "Hej hej"],
        ]
    );

    fs::remove_file(path).expect("failed to remove test CSV");
}

#[test]
fn returns_error_for_missing_file() {
    let path = std::env::temp_dir().join(format!(
        "locale-editor-missing-{}.csv",
        std::process::id()
    ));

    let result = load_csv_file(&path);

    assert!(result.is_err());
}
