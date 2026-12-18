use std::cell::RefCell;
use std::rc::Rc;

use rfd::FileDialog;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::localization::LocalizationDocument;

slint::include_modules!();

pub fn run() -> Result<(), slint::PlatformError> {
    let window: MainWindow = MainWindow::new()?;
    let document: Rc<RefCell<LocalizationDocument>> = Rc::new(std::cell::RefCell::new(LocalizationDocument::new()));

    {
        let window_weak = window.as_weak();
        let document = Rc::clone(&document);

        window.on_open_csv(move || {
            let Some(path) = FileDialog::new()
                .add_filter("CSV files", &["csv"])
                .pick_file()
            else {
                return;
            };

            let window = window_weak
                .upgrade()
                .expect("main window was closed before opening a CSV file");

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

                    let translation_rows = data
                        .rows
                        .iter()
                        .map(|row| {
                            let values = VecModel::from(
                                row.values
                                    .iter()
                                    .map(SharedString::from)
                                    .collect::<Vec<_>>(),
                            );

                            TranslationRow {
                                key: SharedString::from(&row.key),
                                values: ModelRc::new(values),
                            }
                        })
                        .collect::<Vec<_>>();

                    window.set_locale_headers(ModelRc::new(locale_headers));
                    window.set_translation_rows(ModelRc::new(VecModel::from(translation_rows)));
                    window.set_status_message(SharedString::from(format!(
                        "Loaded {}",
                        path.display()
                    )));
                }
                Err(error) => {
                    window.set_status_message(SharedString::from(format!(
                        "Could not load CSV: {error}"
                    )));
                }
            }
        });
    }

    return window.run();
}