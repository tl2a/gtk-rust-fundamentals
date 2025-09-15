use gtk::prelude::*;
use libadwaita::prelude::*;
use gtk::glib;

fn main() -> glib::ExitCode {
    // Initialize libadwaita
    libadwaita::init().expect("Failed to initialize libadwaita");

    let application = libadwaita::Application::builder()
        .application_id("com.example.gtk-rust-libadwaita")
        .build();

    application.connect_activate(build_ui);
    application.run()
}

fn build_ui(app: &libadwaita::Application) {
    let window = libadwaita::ApplicationWindow::builder()
        .application(app)
        .title("GTK Rust Demo")
        .default_width(800)
        .default_height(600)
        .build();

    // Create header bar with sidebar toggle
    let header = libadwaita::HeaderBar::new();
    let sidebar_toggle = gtk::ToggleButton::builder()
        .icon_name("sidebar-show-symbolic")
        .active(true)
        .build();
    header.pack_start(&sidebar_toggle);

    // Create a split view for sidebar
    let split_view = libadwaita::OverlaySplitView::new();
    split_view.set_show_sidebar(false);
    split_view.set_collapsed(false);

    // Create sidebar content
    let sidebar_box = gtk::Box::new(gtk::Orientation::Vertical, 10);
    sidebar_box.set_margin_top(10);
    sidebar_box.set_margin_bottom(10);
    sidebar_box.set_margin_start(10);
    sidebar_box.set_margin_end(10);
    sidebar_box.set_vexpand(true);
    let sidebar_label = gtk::Label::new(Some("Sidebar Content"));
    sidebar_box.append(&sidebar_label);
    split_view.set_sidebar(Some(&sidebar_box));

    // Create main content area
    let content_box = gtk::Box::new(gtk::Orientation::Vertical, 0);
    let text_box = gtk::Box::new(gtk::Orientation::Vertical, 10);
    text_box.set_vexpand(true);
    text_box.set_margin_top(10);
    text_box.set_margin_bottom(10);
    text_box.set_margin_start(10);
    text_box.set_margin_end(10);
    text_box.set_halign(gtk::Align::Center);
    text_box.set_valign(gtk::Align::Center);
    content_box.append(&header);
    content_box.append(&text_box);

    let about_label = gtk::Label::builder()
        .label("Welcome to GTK Rust Demo\n\nThis is a simple demonstration of GTK4 with libadwaita")
        .use_markup(true)
        .build();
    text_box.append(&about_label);
    split_view.set_content(Some(&content_box));

    // Connect sidebar toggle button
    sidebar_toggle.connect_toggled(glib::clone!(@weak split_view => move |button| {
        split_view.set_show_sidebar(button.is_active());
    }));

    // Create the main box to hold everything
    let main_box = gtk::Box::new(gtk::Orientation::Vertical, 0);
    // main_box.append(&header);
    main_box.append(&split_view);

    window.set_content(Some(&main_box));
    window.present();
}
