use std::cell::RefCell;
use std::rc::Rc;

use rfd::{FileDialog, MessageButtons, MessageDialog, MessageDialogResult, MessageLevel};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::localization::LocalizationDocument;
use crate::search::{filter_rows, LocalizationFilter};

slint::include_modules!();

fn confirm_discard_changes() -> bool {
    return MessageDialog::new()
        .set_level(MessageLevel::Warning)
        .set_title("Unsaved changes")
        .set_description("Discard unsaved changes and open another CSV file?")
        .set_buttons(MessageButtons::YesNo)
        .show()
    == MessageDialogResult::Yes;
}

pub fn run() -> Result<(), slint::PlatformError> {
    let window = MainWindow::new()?;
    let document = Rc::new(RefCell::new(LocalizationDocument::new()));

    let refresh_table = {
        let window_weak = window.as_weak();
        let document = Rc::clone(&document);

        Rc::new(move |query: String, missing_only: bool| {
            let rows = {
                let document = document.borrow();
                let Some(data) = document.data() else {
                    let window = window_weak
                        .upgrade()
                        .expect("main window was closed before clearing the result count");

                    window.set_result_count(SharedString::from(""));
                    window.set_has_results(true);
                    window.set_filter_status(SharedString::from(""));
                    return;
                };

                let filter = if missing_only {
                    LocalizationFilter::Missing
                } else {
                    LocalizationFilter::All
                };

                filter_rows(data, &query, filter)
                    .into_iter()
                    .map(|row| {
                        let row_index = data
                            .rows
                            .iter()
                            .position(|candidate| std::ptr::eq(candidate, row))
                            .expect("filtered row should belong to the document");

                        let values = VecModel::from(
                            row.values
                                .iter()
                                .map(SharedString::from)
                                .collect::<Vec<_>>(),
                        );

                        TranslationRow {
                            row_index: row_index as i32,
                            key: SharedString::from(&row.key),
                            values: ModelRc::new(values),
                        }
                    })
                    .collect::<Vec<_>>()
            };

            let result_count = match rows.len() {
                1 => "1 translation entry".to_owned(),
                count => format!("{} translation entries", count),
            };

            let has_results = !rows.is_empty();

            let mut filter_status: Vec<String> = Vec::new();

            if !query.trim().is_empty() {
                filter_status.push(format!("Search: \"{}\"", query.trim()))
            }

            if missing_only {
                filter_status.push("Missing translations only".to_owned());
            }

            let filter_status: String = filter_status.join(" | ");

            let window = window_weak
                .upgrade()
                .expect("main window was closed before refreshing the table");

            window.set_translation_rows(ModelRc::new(VecModel::from(rows)));
            window.set_result_count(SharedString::from(result_count));
            window.set_has_results(has_results);
            window.set_filter_status(SharedString::from(filter_status));
        })
    };

    {
        let window_weak = window.as_weak();
        let document = Rc::clone(&document);
        let refresh_table = Rc::clone(&refresh_table);

        window.on_open_csv(move || {
            let window = window_weak
                .upgrade()
                .expect("main window was closed before opening a CSV file");

            let has_unsaved_changes = document.borrow().is_dirty();

            if has_unsaved_changes && !confirm_discard_changes() {
                window.set_status_message(SharedString::from(
                    "Open cancelled because unsaved changes were kept"
                ));
                return;
            }

            window.set_loading(true);

            let Some(path) = FileDialog::new()
                .add_filter("CSV files", &["csv"])
                .pick_file()
            else {
                window.set_loading(false);
                return;
            };

            let load_result = {
                let mut document = document.borrow_mut();
                document.load(&path)
            };

            match load_result {
                Ok(()) => {
                    let document = document.borrow();
                    let data = document
                        .data()
                        .expect("loaded document is missing parsed data");

                    let locale_headers = VecModel::from(
                        data.locale_headers
                            .iter()
                            .map(SharedString::from)
                            .collect::<Vec<_>>(),
                    );

                    window.set_locale_headers(ModelRc::new(locale_headers));
                    window.set_has_document(true);
                    window.set_is_document_dirty(false);
                    window.set_status_message(SharedString::from(format!(
                        "Loaded {}",
                        path.display()
                    )));

                    drop(document);
                    refresh_table(
                        window.get_search_query().to_string(),
                        window.get_show_missing_only(),
                    );
                }
                Err(error) => {
                    window.set_status_message(SharedString::from(format!(
                        "Could not load CSV: {error}"
                    )));
                }
            }

            window.set_loading(false);
        });
    }

    {
        let window_weak = window.as_weak();
        let document = Rc::clone(&document);

        window.on_save_csv(move || {
            let window = window_weak
                .upgrade()
                .expect("main window was closed before saving a CSV file");

            let save_result = {
                let mut document = document.borrow_mut();
                document.save()
            };

            match save_result {
                Ok(()) => {
                    window.set_is_document_dirty(false);
                    window.set_status_message(SharedString::from("Saved changes"));
                }
                Err(error) => {
                    window.set_status_message(SharedString::from(format!(
                        "Could not save CSV: {error}"
                    )));
                }
            }
        });
    }

    {
        let window_weak = window.as_weak();
        let document = Rc::clone(&document);

        window.on_save_csv_as(move || {
            let window = window_weak
                .upgrade()
                .expect("main window was closed before saving a CSV file");

            let Some(path) = FileDialog::new()
                .add_filter("CSV files", &["csv"])
                .set_file_name("translations.csv")
                .save_file()
            else {
                return;
            };

            let save_result = {
                let mut document = document.borrow_mut();
                document.save_as(&path)
            };

            match save_result {
                Ok(()) => {
                    window.set_has_document(true);
                    window.set_is_document_dirty(false);
                    window.set_status_message(SharedString::from(format!(
                        "Saved {}",
                        path.display()
                    )));
                }
                Err(error) => {
                    window.set_status_message(SharedString::from(format!(
                        "Could not save CSV: {error}"
                    )));
                }
            }
        });
    }

    {
        let refresh_table = Rc::clone(&refresh_table);
        let window_weak = window.as_weak();
        window.on_search_changed(move |query| {
            let window = window_weak
                .upgrade()
                .expect("main window was closed before searching");
            refresh_table(query.to_string(), window.get_show_missing_only());
        });
    }

    {
        let refresh_table = Rc::clone(&refresh_table);
        let window_weak = window.as_weak();
        window.on_missing_filter_changed(move |missing_only| {
            let window = window_weak
                .upgrade()
                .expect("main window was closed before changing the filter");
            refresh_table(window.get_search_query().to_string(), missing_only);
        });
    }

    {
        let window_weak = window.as_weak();
        let document = Rc::clone(&document);

        window.on_translation_changed(move |row_index, locale_index, value| {
            let window = window_weak
                .upgrade()
                .expect("main window was closed before editing a translation");

            let update_result = {
                let mut document = document.borrow_mut();
                document.update_value(
                    row_index as usize,
                    locale_index as usize,
                    value.to_string(),
                )
            };

            match update_result {
                Ok(()) => {
                    window.set_is_document_dirty(true);
                }
                Err(error) => {
                    window.set_status_message(SharedString::from(format!(
                        "Could not update translation: {error}"
                    )));
                }
            }
        });
    }

    window.run()
}