use std::cell::RefCell;
use std::rc::Rc;
use rfd::FileDialog;
use slint::SharedString;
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

            match document.borrow_mut().load(&path) {
                Ok(()) => {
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