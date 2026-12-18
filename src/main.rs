fn main() {
    if let Err(error) = locale_editor::ui::run() {
        eprintln!("Could not start LocaleEditor: {error}");
    }
}
