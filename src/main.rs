use gtk::prelude::*;
use gtk::glib;
use gtk_rust_libadwaita::window::build_ui;

fn main() -> glib::ExitCode {
    // Initialize libadwaita
    libadwaita::init().expect("Failed to initialize libadwaita");

    let application = libadwaita::Application::builder()
        .application_id("com.example.gtk-rust-libadwaita")
        .build();

    application.connect_activate(build_ui);
    application.run()
}
