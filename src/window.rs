use adw::subclass::prelude::*;
use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use libadwaita as adw;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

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

mod imp {
    use super::*;
    use gtk::CompositeTemplate;
    use std::process::{Command, Stdio};
    use std::io::{BufRead, BufReader};

    #[derive(Default, CompositeTemplate)]
    #[template(resource = "/org/gtk_rust_libadwaita/ui/window.ui")]
    pub struct Window {
        #[template_child(id = "split_view")]
        pub split_view: TemplateChild<adw::OverlaySplitView>,

        #[template_child(id = "sidebar_toggle")]
        pub sidebar_toggle: TemplateChild<gtk::ToggleButton>,

        #[template_child(id = "start_stop_button")]
        pub start_stop_button: TemplateChild<gtk::Button>,

        #[template_child(id = "log_listbox")]
        pub log_listbox: TemplateChild<gtk::ListBox>,

        #[template_child(id = "log_scroll")]
        pub log_scroll: TemplateChild<gtk::ScrolledWindow>,

        // Send tab widgets
        #[template_child(id = "file_path_entry")]
        pub file_path_entry: TemplateChild<gtk::Entry>,

        #[template_child(id = "select_file_button")]
        pub select_file_button: TemplateChild<gtk::Button>,

        #[template_child(id = "device_combo")]
        pub device_combo: TemplateChild<gtk::ComboBoxText>,

        #[template_child(id = "refresh_devices_button")]
        pub refresh_devices_button: TemplateChild<gtk::Button>,

        #[template_child(id = "send_file_button")]
        pub send_file_button: TemplateChild<gtk::Button>,

        #[template_child(id = "send_log_listbox")]
        pub send_log_listbox: TemplateChild<gtk::ListBox>,

        #[template_child(id = "send_log_scroll")]
        pub send_log_scroll: TemplateChild<gtk::ScrolledWindow>,

        #[template_child(id = "notebook")]
        pub notebook: TemplateChild<gtk::Notebook>,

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
            klass.install_action("window.send-file", None, |obj, _, _| {
                obj.imp().send_file();
            });
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for Window {
        fn constructed(&self) {
            self.parent_constructed();
            self.device_combo.append(None, "Select a device...");
            self.device_combo.set_active(Some(0));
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

        fn select_file(&self) {
            // Get the application window for the file dialog
            let app_window: gtk::ApplicationWindow = self.obj().clone().upcast();

            // Clone widgets for the closure
            let entry_clone = self.file_path_entry.clone();
            let button_clone = self.send_file_button.clone();

            let file_chooser = gtk::FileChooserDialog::new(
                Some("Select File to Send"),
                Some(&app_window),
                gtk::FileChooserAction::Open,
                &[("Cancel", gtk::ResponseType::Cancel), ("Open", gtk::ResponseType::Accept)],
            );

            file_chooser.connect_response(move |dialog, response| {
                if response == gtk::ResponseType::Accept {
                    if let Some(filename) = dialog.file().and_then(|f| f.path()) {
                        let path = filename.to_string_lossy().to_string();
                        entry_clone.set_text(&path);
                        button_clone.set_sensitive(true);
                    }
                }
                dialog.destroy();
            });

            file_chooser.show();
        }

        fn refresh_devices(&self) {
            Self::add_send_log_entry(&self.send_log_listbox, "Searching for devices...");
            self.device_combo.remove_all();
            self.device_combo.append(None, "Searching...");

            let (tx, rx) = glib::MainContext::channel(glib::Priority::DEFAULT);
            let device_combo = self.device_combo.clone();
            let send_log_listbox = self.send_log_listbox.clone();

            rx.attach(None, move |msg: String| {
                if msg.starts_with("DEVICE:") {
                    let device_name = msg.replace("DEVICE:", "");
                    device_combo.append(None, &device_name);
                } else {
                    Self::add_send_log_entry(&send_log_listbox, &msg);
                }
                glib::ControlFlow::Continue
            });

            std::thread::spawn(move || {
                let result = Command::new("localsend-go")
                    .arg("send")
                    .arg("/tmp")
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .spawn();

                match result {
                    Ok(mut child) => {
                        let stdout = child.stdout.take();
                        if let Some(stdout) = stdout {
                            let reader = BufReader::new(stdout);
                            for line in reader.lines() {
                                if let Ok(line) = line {
                                    if line.contains("device") || line.contains("Device") {
                                        let _ = tx.send(format!("DEVICE:{}", line.trim()));
                                    } else if !line.is_empty() {
                                        let _ = tx.send(line);
                                    }
                                }
                            }
                        }

                        std::thread::sleep(std::time::Duration::from_secs(3));
                        let _ = child.kill();
                    }
                    Err(e) => {
                        let _ = tx.send(format!("Error: {}", e));
                    }
                }

                let _ = tx.send("Done scanning".to_string());
            });
        }

        fn send_file(&self) {
            let file_text = self.file_path_entry.text().to_string();

            if file_text.is_empty() {
                Self::add_send_log_entry(&self.send_log_listbox, "Please select a file first!");
                return;
            }

            Self::add_send_log_entry(&self.send_log_listbox, &format!("Sending: {}", file_text));

            let device_index = self.device_combo.active();
            if device_index.is_none() || device_index == Some(0) {
                Self::add_send_log_entry(&self.send_log_listbox, "Please select a device first!");
                return;
            }

            if let Some(device_name) = self.device_combo.active_id() {
                Self::add_send_log_entry(&self.send_log_listbox, &format!("To device: {}", device_name));

                let (tx, rx) = glib::MainContext::channel(glib::Priority::DEFAULT);
                let send_log_listbox = self.send_log_listbox.clone();
                let path = file_text.clone();

                rx.attach(None, move |msg: String| {
                    Self::add_send_log_entry(&send_log_listbox, &msg);
                    glib::ControlFlow::Continue
                });

                std::thread::spawn(move || {
                    let result = Command::new("localsend-go")
                        .arg("send")
                        .arg(&path)
                        .stdout(Stdio::piped())
                        .stderr(Stdio::piped())
                        .spawn();

                    match result {
                        Ok(mut child) => {
                            let stdout = child.stdout.take();
                            if let Some(stdout) = stdout {
                                let reader = BufReader::new(stdout);
                                for line in reader.lines() {
                                    if let Ok(line) = line {
                                        let _ = tx.send(line);
                                    }
                                }
                            }
                            let _ = child.wait();
                        }
                        Err(e) => {
                            let _ = tx.send(format!("Error: {}", e));
                        }
                    }
                });
            }
        }

        fn start_receiving(&self) {
            self.running.store(true, Ordering::SeqCst);
            self.start_stop_button.set_label("Stop Receiving");

            let (tx, rx) = glib::MainContext::channel(glib::Priority::DEFAULT);
            let running = Arc::clone(&self.running);
            let running2 = Arc::clone(&self.running);
            let log_listbox = self.log_listbox.clone();

            rx.attach(None, move |msg: String| {
                if !running.load(Ordering::SeqCst) && msg == "STOP" {
                    return glib::ControlFlow::Break;
                }
                Self::add_log_entry(&log_listbox, &msg);
                glib::ControlFlow::Continue
            });

            std::thread::spawn(move || {
                let mut child = match Command::new("localsend-go")
                    .arg("receive")
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .spawn()
                {
                    Ok(c) => c,
                    Err(e) => {
                        let _ = tx.send(format!("Error starting CLI: {}", e));
                        return;
                    }
                };

                let stdout = child.stdout.take();
                let stderr = child.stderr.take();

                if let Some(stdout) = stdout {
                    let reader = BufReader::new(stdout);
                    for line in reader.lines() {
                        if !running2.load(Ordering::SeqCst) {
                            break;
                        }
                        if let Ok(line) = line {
                            let formatted = Self::format_log_line(&line);
                            let _ = tx.send(formatted);
                        }
                    }
                }

                if let Some(stderr) = stderr {
                    let reader = BufReader::new(stderr);
                    for line in reader.lines() {
                        if !running2.load(Ordering::SeqCst) {
                            break;
                        }
                        if let Ok(line) = line {
                            let formatted = Self::format_log_line(&line);
                            let _ = tx.send(formatted);
                        }
                    }
                }

                let _ = child.wait();
                let _ = tx.send("Process ended".to_string());
            });
        }

        fn stop_receiving(&self) {
            self.running.store(false, Ordering::SeqCst);
            self.start_stop_button.set_label("Start Receiving");
            Self::add_log_entry(&self.log_listbox, "Stopped receiving");
        }

        fn format_log_line(line: &str) -> String {
            if line.contains("received") || line.contains("file") {
                if line.to_lowercase().contains("received") {
                    return format!("✅ {}", line);
                }
            }
            if line.contains("error") || line.contains("Error") {
                return format!("❌ {}", line);
            }
            if line.contains("warning") || line.contains("Warning") {
                return format!("⚠️ {}", line);
            }
            line.to_string()
        }

        fn add_log_entry(listbox: &gtk::ListBox, text: &str) {
            let row = gtk::ListBoxRow::new();
            let hbox = gtk::Box::new(gtk::Orientation::Horizontal, 10);
            hbox.set_margin_start(10);
            hbox.set_margin_end(10);
            hbox.set_margin_top(5);
            hbox.set_margin_bottom(5);

            let icon = gtk::Image::from_icon_name("document-save-symbolic");

            let label = gtk::Label::new(Some(text));
            label.set_halign(gtk::Align::Start);
            label.set_hexpand(true);

            hbox.append(&icon);
            hbox.append(&label);
            row.set_child(Some(&hbox));
            listbox.append(&row);
        }

        fn add_send_log_entry(listbox: &gtk::ListBox, text: &str) {
            let row = gtk::ListBoxRow::new();
            let hbox = gtk::Box::new(gtk::Orientation::Horizontal, 10);
            hbox.set_margin_start(10);
            hbox.set_margin_end(10);
            hbox.set_margin_top(5);
            hbox.set_margin_bottom(5);

            let icon = gtk::Image::from_icon_name("send-symbolic");

            let label = gtk::Label::new(Some(text));
            label.set_halign(gtk::Align::Start);
            label.set_hexpand(true);

            hbox.append(&icon);
            hbox.append(&label);
            row.set_child(Some(&hbox));
            listbox.append(&row);
        }
    }

    impl WidgetImpl for Window {}
    impl WindowImpl for Window {}
    impl ApplicationWindowImpl for Window {}
    impl AdwApplicationWindowImpl for Window {}
}

pub fn build_ui(app: &adw::Application) {
    Window::new(app).present();
}