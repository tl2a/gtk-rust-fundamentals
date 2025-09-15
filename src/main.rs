mod window;

use gtk::gio;
use gtk::glib;
use gtk::prelude::*;
use window::build_ui;

fn main() -> glib::ExitCode {
    // Load our compiled resources
    gio::resources_register_include!("compiled.gresource").expect("Failed to register resources.");

    // Initialize libadwaita
    libadwaita::init().expect("Failed to initialize libadwaita");

    let application = libadwaita::Application::builder()
        .application_id("com.example.gtk-rust-libadwaita")
        .build();

    application.connect_activate(build_ui);
    application.run()
}
