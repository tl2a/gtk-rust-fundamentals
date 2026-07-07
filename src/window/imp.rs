use adw::subclass::prelude::*;
use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::CompositeTemplate;
use libadwaita as adw;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use super::receive;
use super::send;

#[derive(Default, CompositeTemplate)]
#[template(resource = "/org/gtk_rust_libadwaita/ui/window.ui")]
pub struct Window {
    #[template_child(id = "split_view")]
    pub split_view: TemplateChild<adw::OverlaySplitView>,

    #[template_child(id = "sidebar_toggle")]
    pub sidebar_toggle: TemplateChild<gtk::ToggleButton>,

    #[template_child(id = "start_stop_button")]
    pub start_stop_button: TemplateChild<gtk::Button>,

    #[template_child(id = "status_label")]
    pub status_label: TemplateChild<gtk::Label>,

    #[template_child(id = "receive_spinner")]
    pub receive_spinner: TemplateChild<gtk::Spinner>,

    #[template_child(id = "received_listbox")]
    pub received_listbox: TemplateChild<gtk::ListBox>,

    #[template_child(id = "received_scroll")]
    pub received_scroll: TemplateChild<gtk::ScrolledWindow>,

    #[template_child(id = "file_path_entry")]
    pub file_path_entry: TemplateChild<gtk::Entry>,

    #[template_child(id = "select_file_button")]
    pub select_file_button: TemplateChild<gtk::Button>,

    #[template_child(id = "device_listbox")]
    pub device_listbox: TemplateChild<gtk::ListBox>,

    #[template_child(id = "refresh_devices_button")]
    pub refresh_devices_button: TemplateChild<gtk::Button>,

    #[template_child(id = "device_scroll")]
    pub device_scroll: TemplateChild<gtk::ScrolledWindow>,

    #[template_child(id = "spinner_box")]
    pub spinner_box: TemplateChild<gtk::Box>,

    #[template_child(id = "device_spinner")]
    pub device_spinner: TemplateChild<gtk::Spinner>,

    #[template_child(id = "view_stack")]
    pub view_stack: TemplateChild<adw::ViewStack>,

    #[template_child(id = "send_status_label")]
    pub send_status_label: TemplateChild<gtk::Label>,

    #[template_child(id = "receive_btn")]
    pub receive_btn: TemplateChild<gtk::Button>,

    #[template_child(id = "send_btn")]
    pub send_btn: TemplateChild<gtk::Button>,

    #[template_child(id = "receive_indicator")]
    pub receive_indicator: TemplateChild<gtk::Image>,

    #[template_child(id = "send_indicator")]
    pub send_indicator: TemplateChild<gtk::Image>,

    pub running: Arc<AtomicBool>,
}

#[glib::object_subclass]
impl ObjectSubclass for Window {
    const NAME: &'static str = "MainWindow";
    type Type = super::Window;
    type ParentType = adw::ApplicationWindow;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
        klass.install_action("window.start-stop", None, |obj, _, _| {
            obj.imp().toggle_receiving();
        });
        klass.install_action("window.select-file", None, |obj, _, _| {
            obj.imp().select_file();
        });
        klass.install_action("window.refresh-devices", None, |obj, _, _| {
            obj.imp().refresh_devices();
        });
        klass.install_action("window.switch-receive", None, |obj, _, _| {
            let imp = obj.imp();
            imp.view_stack.set_visible_child_name("receive_view");
            // Active tab: not flat, show indicator
            imp.receive_btn.remove_css_class("flat");
            imp.receive_indicator.set_visible(true);
            // Inactive tab: flat, hide indicator
            imp.send_btn.add_css_class("flat");
            imp.send_indicator.set_visible(false);
        });
        klass.install_action("window.switch-send", None, |obj, _, _| {
            let imp = obj.imp();
            imp.view_stack.set_visible_child_name("send_view");
            // Active tab: not flat, show indicator
            imp.send_btn.remove_css_class("flat");
            imp.send_indicator.set_visible(true);
            // Inactive tab: flat, hide indicator
            imp.receive_btn.add_css_class("flat");
            imp.receive_indicator.set_visible(false);
        });
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for Window {
    fn constructed(&self) {
        self.parent_constructed();
        // Set initial active state - Receive is active (not flat, show indicator)
        self.receive_indicator.set_visible(true);
        self.send_indicator.set_visible(false);
        // Inactive tab should be flat
        self.send_btn.add_css_class("flat");

        // Add rounded corners to list frames
        self.received_listbox.add_css_class("card");
        self.device_listbox.add_css_class("card");
    }
}

impl Window {
    pub fn toggle_receiving(&self) {
        let running = self.running.load(Ordering::SeqCst);
        if running {
            self.stop_receiving();
        } else {
            self.start_receiving();
        }
    }

    fn start_receiving(&self) {
        receive::start(self);
    }

    fn stop_receiving(&self) {
        receive::stop(self);
    }

    fn select_file(&self) {
        send::select_file(self);
    }

    fn refresh_devices(&self) {
        send::refresh_devices(self);
    }
}

impl WidgetImpl for Window {}
impl WindowImpl for Window {}
impl ApplicationWindowImpl for Window {}
impl AdwApplicationWindowImpl for Window {}