slint::include_modules!();

pub fn run() -> Result<(), slint::PlatformError> {
    let window: MainWindow = MainWindow::new()?;
    return window.run();
}