use std::fs;
use std::path::PathBuf;
use locale_editor::csv_loader::{load_csv_file, LocalizationCsv, load_csv_file_with_delimiter, CsvDelimiter, LocalizationRow};

fn temporary_csv_path(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "locale-editor-{name}-{}.csv",
        std::process::id()
    ))
}

#[test]
fn loads_headers_and_rows() {
    let path = temporary_csv_path("headers");

    fs::write(
        &path,
        "key,en_GB,dk_DK\nhello,Hello,Hej\nbye,Goodbye,Hej hej\n"
    ).expect("failed to write test CSV");

    let result = load_csv_file(&path).expect("failed to load test CSV");

    assert_eq!(
        result,
        LocalizationCsv {
            key_header: "key".to_owned(),
            locale_headers: vec!["en_GB".to_owned(), "dk_DK".to_owned()],
            rows: vec![
                LocalizationRow {
                    key: "hello".to_owned(),
                    values: vec!["Hello".to_owned(), "Hej".to_owned()],
                },
                LocalizationRow {
                    key: "bye".to_owned(),
                    values: vec!["Goodbye".to_owned(), "Hej hej".to_owned()],
                }
            ],
            delimiter: CsvDelimiter::Comma
        }
    );

    fs::remove_file(path).expect("failed to remove test CSV");
}

#[test]
fn loads_semicolon_separated_csv() {
    let path = temporary_csv_path("semicolon");

    fs::write(
        &path,
        "key;en_GB;dk_DK\nhello;Hello;Hej\nbye;Goodbye;Hej hej\n",
    )
        .expect("failed to write test CSV");

    let result = load_csv_file(&path).expect("failed to load test CSV");

    assert_eq!(
        result,
        LocalizationCsv {
            key_header: "key".to_owned(),
            locale_headers: vec!["en_GB".to_owned(), "dk_DK".to_owned()],
            rows: vec![
                LocalizationRow {
                    key: "hello".to_owned(),
                    values: vec!["Hello".to_owned(), "Hej".to_owned()],
                },
                LocalizationRow {
                    key: "bye".to_owned(),
                    values: vec!["Goodbye".to_owned(), "Hej hej".to_owned()],
                }
            ],
            delimiter: CsvDelimiter::Semicolon,
        }
    );

    fs::remove_file(path).expect("failed to remove test CSV");
}

#[test]
fn loads_csv_with_explicit_semicolon_delimiter() {
    let path = temporary_csv_path("explicit-semicolon");

    fs::write(
        &path,
        "key;en_GB;dk_DK\nhello;Hello;Hej\nbye;Goodbye;Hej hej\n",
    ).expect("failed to write test CSV");

    let result = load_csv_file_with_delimiter(&path, Some(CsvDelimiter::Semicolon))
        .expect("failed to load test CSV");

    assert_eq!(
        result,
        LocalizationCsv {
            key_header: "key".to_owned(),
            locale_headers: vec!["en_GB".to_owned(), "dk_DK".to_owned()],
            rows: vec![
                LocalizationRow {
                    key: "hello".to_owned(),
                    values: vec!["Hello".to_owned(), "Hej".to_owned()],
                },
                LocalizationRow {
                    key: "bye".to_owned(),
                    values: vec!["Goodbye".to_owned(), "Hej hej".to_owned()],
                }
            ],
            delimiter: CsvDelimiter::Semicolon
        }
    );

    fs::remove_file(path).expect("failed to remove test CSV");
}

#[test]
fn returns_error_for_empty_file() {
    let path = temporary_csv_path("empty");

    fs::write(&path, "").expect("failed to write test CSV");

    let result = load_csv_file(&path);

    assert!(result.is_err());

    fs::remove_file(path).expect("failed to remove test CSV");
}

#[test]
fn rejects_rows_with_wrong_column_count() {
    let path = temporary_csv_path("invalid-columns");

    fs::write(&path, "key,en_EN,dk_DK\nhello,Hello\n")
        .expect("failed to write test CSV");

    let result = load_csv_file(&path);

    assert!(result.is_err());

    fs::remove_file(path).expect("failed to remove test CSV");
}

#[test]
fn returns_error_for_missing_file() {
    let path = temporary_csv_path("missing");

    let result = load_csv_file(&path);

    assert!(result.is_err());
}
