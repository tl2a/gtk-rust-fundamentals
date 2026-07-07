pub mod imp;
pub mod receive;
pub mod send;

use gtk::glib;
use gtk::prelude::*;
use libadwaita as adw;

glib::wrapper! {
    pub struct Window(ObjectSubclass<imp::Window>)
        @extends adw::ApplicationWindow, gtk::ApplicationWindow, gtk::Window, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Native, gtk::Root, gtk::ShortcutManager;
}

impl Window {
    pub fn new(app: &adw::Application) -> Self {
        let window: Window = glib::Object::builder()
            .property("application", app)
            .build();
        window
    }
}

pub fn build_ui(app: &adw::Application) {
    Window::new(app).present();
}