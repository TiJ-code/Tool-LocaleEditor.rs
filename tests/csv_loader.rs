use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use locale_editor::csv_loader::{save_csv_file, CsvDelimiter, LocalizationCsv, LocalizationRow, load_csv_file};

fn temporary_path(name: &str) -> PathBuf {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock should be valid")
        .as_nanos();

    return std::env::temp_dir().join(format!("locale-editor-{timestamp}-{name}.csv"));
}

fn sample_csv(delimiter: CsvDelimiter) -> LocalizationCsv {
    return LocalizationCsv {
        key_header: "key".to_owned(),
        locale_headers: vec!["en".to_owned(), "dk".to_owned()],
        rows: vec![
            LocalizationRow {
                key: "hello".to_owned(),
                values: vec!["Hello".to_owned(), "Hej".to_owned()]
            },
            LocalizationRow {
                key: "description".to_owned(),
                values: vec![
                    "A value, with punctuation".to_owned(),
                    "En beskrivelse".to_owned()
                ]
            }
        ],
        delimiter
    };
}

#[test]
fn saves_comma_delimited_csv() {
    let path = temporary_path("comma");
    let data = sample_csv(CsvDelimiter::Comma);

    save_csv_file(&path, &data).expect("CSV should save");

    let contents = fs::read_to_string(&path).expect("saved CSV should be readable");

    assert_eq!(
        contents,
        "key,en,dk\nhello,Hello,Hej\ndescription,\"A value, with punctuation\",En beskrivelse\n"
    );

    fs::remove_file(path).expect("temporary CSV should be removed");
}

#[test]
fn saves_semicolon_separated_csv() {
    let path = temporary_path("semicolon");
    let data = sample_csv(CsvDelimiter::Semicolon);

    save_csv_file(&path, &data).expect("CSV should save");

    let contents = fs::read_to_string(&path).expect("saved CSV should be readable");

    assert_eq!(
        contents,
        "key;en;dk\nhello;Hello;Hej\ndescription;A value, with punctuation;En beskrivelse\n"
    );

    fs::remove_file(path).expect("temporary CSV should be removed");
}

#[test]
fn preserves_headers_and_row_order_when_saving() {
    let path = temporary_path("order");
    let data = LocalizationCsv {
        key_header: "translation_key".to_owned(),
        locale_headers: vec!["de".to_owned(), "en".to_owned()],
        rows: vec![
            LocalizationRow {
                key: "num_2".to_owned(),
                values: vec!["Zwei".to_owned(), "Two".to_owned()]
            },
            LocalizationRow {
                key: "num_1".to_owned(),
                values: vec!["Eins".to_owned(), "One".to_owned()]
            }
        ],
        delimiter: CsvDelimiter::Comma
    };

    save_csv_file(&path, &data).expect("CSV should save");

    let loaded = load_csv_file(&path).expect("saved CSV should reload");

    assert_eq!(loaded.key_header, "translation_key");
    assert_eq!(loaded.locale_headers, vec!["de", "en"]);
    assert_eq!(loaded.rows, data.rows);

    fs::remove_file(path).expect("temporary CSV should be removed");
}

#[test]
fn escapes_newlines_and_quotes() {
    let path = temporary_path("escaping");
    let data = LocalizationCsv {
        key_header: "key".to_owned(),
        locale_headers: vec!["en".to_owned()],
        rows: vec![LocalizationRow {
            key: "multiline".to_owned(),
            values: vec!["Line one\nLine two \"quoted\"".to_owned()]
        }],
        delimiter: CsvDelimiter::Comma
    };

    save_csv_file(&path, &data).expect("CSV should save");

    let loaded = load_csv_file(&path).expect("saved CSV should reload");

    assert_eq!(
        loaded.rows[0].values[0],
        "Line one\nLine two \"quoted\""
    );

    fs::remove_file(path).expect("temporary CSV should be removed");
}