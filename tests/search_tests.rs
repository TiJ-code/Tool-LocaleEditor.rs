use locale_editor::csv_loader::{CsvDelimiter, LocalizationCsv, LocalizationRow};
use locale_editor::search::{filter_rows, LocalizationFilter};

fn test_document() -> LocalizationCsv {
    return LocalizationCsv {
        key_header: "key".to_owned(),
        locale_headers: vec!["en_GB".to_owned(), "dk_DK".to_owned()],
        rows: vec![
            LocalizationRow {
                key: "menu.play".to_owned(),
                values: vec!["Play".to_owned(), "Spil".to_owned()]
            },
            LocalizationRow {
                key: "menu.quit".to_owned(),
                values: vec!["Quit".to_owned(), String::new()]
            },
            LocalizationRow {
                key: "settings.title".to_owned(),
                values: vec!["Settings".to_owned(), "Indstillinger".to_owned()]
            }
        ],
        delimiter: CsvDelimiter::Comma
    }
}

#[test]
fn searches_keys_and_values_case_insensitive() {
    let doc = test_document();

    let rows = filter_rows(&doc, "SETTINGS", LocalizationFilter::All);

    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].key, "settings.title");
}

#[test]
fn combines_search_and_missing_filter() {
    let doc = test_document();

    let rows = filter_rows(&doc, "quit", LocalizationFilter::Missing);

    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].key, "menu.quit");
}
