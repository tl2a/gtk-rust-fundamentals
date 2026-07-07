#![allow(deprecated)]

use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

use super::imp::Window;

pub fn select_file(window_imp: &Window) {
    let app_window: gtk::ApplicationWindow = window_imp.obj().clone().upcast();

    let entry_clone = window_imp.file_path_entry.clone();
    let status_clone = window_imp.send_status_label.clone();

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
                status_clone.set_label("File selected. Click a device to send.");
            }
        }
        dialog.destroy();
    });

    file_chooser.show();
}

pub fn refresh_devices(window_imp: &Window) {
    window_imp.send_status_label.set_label("Searching for devices...");
    window_imp.device_spinner.set_spinning(true);
    window_imp.spinner_box.set_visible(true);
    window_imp.device_scroll.set_visible(false);

    let children = window_imp.device_listbox.observe_children();
    let count = children.n_items();
    for i in (0..count).rev() {
        if let Some(row) = children.item(i).and_then(|o| o.downcast::<gtk::ListBoxRow>().ok()) {
            window_imp.device_listbox.remove(&row);
        }
    }

    let file_path = window_imp.file_path_entry.text().to_string();

    let (tx, rx) = glib::MainContext::channel(glib::Priority::DEFAULT);
    let device_listbox = window_imp.device_listbox.clone();
    let status_label = window_imp.send_status_label.clone();
    let spinner_box = window_imp.spinner_box.clone();
    let device_spinner = window_imp.device_spinner.clone();
    let device_scroll = window_imp.device_scroll.clone();

    rx.attach(None, move |msg: String| {
        if msg.starts_with("DEVICE:") {
            let device_info = msg.replace("DEVICE:", "");
            let (device_name, ip_address) = parse_device_info(&device_info);

            if !device_name.is_empty() {
                let row = gtk::ListBoxRow::new();
                row.set_hexpand(true);

                let hbox = gtk::Box::new(gtk::Orientation::Horizontal, 8);
                hbox.set_margin_start(8);
                hbox.set_margin_end(8);
                hbox.set_margin_top(6);
                hbox.set_margin_bottom(6);
                hbox.set_hexpand(true);

                let icon = gtk::Image::from_icon_name("smartphone-symbolic");
                icon.set_icon_size(gtk::IconSize::Normal);

                let name_label = gtk::Label::new(Some(&device_name));
                name_label.set_halign(gtk::Align::Start);
                name_label.set_hexpand(true);

                let ip_label = gtk::Label::new(Some(&ip_address));
                ip_label.set_halign(gtk::Align::End);
                ip_label.add_css_class("dim-label");

                hbox.append(&icon);
                hbox.append(&name_label);
                hbox.append(&ip_label);
                row.set_child(Some(&hbox));
                device_listbox.append(&row);
            }
        } else if msg == "SCAN_DONE" {
            device_spinner.set_spinning(false);
            spinner_box.set_visible(false);
            device_scroll.set_visible(true);
            status_label.set_label("Select a device to send the file");
        } else if msg.starts_with("ERROR:") {
            device_spinner.set_spinning(false);
            spinner_box.set_visible(false);
            device_scroll.set_visible(true);
            status_label.set_label(&msg.replace("ERROR: ", ""));
        }
        glib::ControlFlow::Continue
    });

    let file_path_for_callback = file_path.clone();
    let status_label_for_callback = window_imp.send_status_label.clone();

    window_imp.device_listbox.connect_row_selected(move |_listbox, row| {
        if let Some(selected_row) = row {
            if let Some(child) = selected_row.child() {
                if let Some(hbox) = child.downcast_ref::<gtk::Box>() {
                    let children = hbox.observe_children();
                    if children.n_items() >= 3 {
                        if let Some(name_widget) = children.item(1).and_then(|o| o.downcast::<gtk::Label>().ok()) {
                            if let Some(ip_widget) = children.item(2).and_then(|o| o.downcast::<gtk::Label>().ok()) {
                                let device_name = name_widget.text().to_string();
                                let ip_address = ip_widget.text().to_string();

                                if device_name != "Select a device..." && !device_name.is_empty() && !ip_address.is_empty() {
                                    if file_path_for_callback.is_empty() {
                                        status_label_for_callback.set_label("Please select a file first!");
                                        return;
                                    }

                                    let file_path = file_path_for_callback.clone();
                                    let device_name_clone = device_name.clone();
                                    status_label_for_callback.set_label(&format!("Sending to {}...", device_name));

                                    let (tx, rx) = glib::MainContext::channel(glib::Priority::DEFAULT);
                                    let status_label = status_label_for_callback.clone();

                                    rx.attach(None, move |msg: String| {
                                        status_label.set_label(&msg);
                                        glib::ControlFlow::Continue
                                    });

                                    std::thread::spawn(move || {
                                        let result = Command::new("localsend")
                                            .arg("send")
                                            .arg("-f")
                                            .arg(&file_path)
                                            .arg("--ip")
                                            .arg(&ip_address)
                                            .stdout(Stdio::piped())
                                            .stderr(Stdio::piped())
                                            .spawn();

                                        match result {
                                            Ok(mut child) => {
                                                let _stdout = child.stdout.take();
                                                let _stderr = child.stderr.take();
                                                let _ = child.wait();
                                                let _ = tx.send(format!("{} - File sent!", device_name_clone));
                                            }
                                            Err(e) => {
                                                let _ = tx.send(format!("Error: {}", e));
                                            }
                                        }
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
    });

    std::thread::spawn(move || {
        let result = Command::new("localsend")
            .arg("scan")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn();

        match result {
            Ok(mut child) => {
                let mut output = String::new();

                let stdout = child.stdout.take();
                if let Some(stdout) = stdout {
                    let reader = BufReader::new(stdout);
                    for line in reader.lines() {
                        if let Ok(line) = line {
                            output.push_str(&line);
                            output.push('\n');
                        }
                    }
                }
                let _ = child.wait();

                for line in output.lines() {
                    if line.contains("Name:") && line.contains("Address:") {
                        let _ = tx.send(format!("DEVICE:{}", line));
                    }
                }

                let _ = tx.send("SCAN_DONE".to_string());
            }
            Err(e) => {
                let _ = tx.send(format!("ERROR: Failed to run localsend scan: {}", e));
                let _ = tx.send("SCAN_DONE".to_string());
            }
        }
    });
}

fn parse_device_info(line: &str) -> (String, String) {
    let mut name = String::new();
    let mut ip = String::new();

    if let Some(name_start) = line.find("Name: ") {
        let name_end = line[name_start..].find(", ").unwrap_or(line.len() - name_start);
        name = line[name_start + 7..name_start + name_end].trim().to_string();
    }

    if let Some(addr_start) = line.find("Address: ") {
        let addr_part = &line[addr_start + 10..];
        if let Some(colon_pos) = addr_part.find(':') {
            ip = addr_part[..colon_pos].trim().to_string();
        } else {
            ip = addr_part.trim().to_string();
        }
    }

    (name, ip)
}