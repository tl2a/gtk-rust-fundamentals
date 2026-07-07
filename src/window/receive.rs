#![allow(deprecated)]

use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::Ordering;

use gtk::glib;
use gtk::prelude::*;

use super::imp::Window;

pub fn start(window_imp: &Window) {
    window_imp.running.store(true, Ordering::SeqCst);
    window_imp.start_stop_button.set_label("Stop Receiving");

    window_imp.status_label.set_label("Ready to receive files...");
    window_imp.receive_spinner.set_spinning(true);

    let (tx, rx) = glib::MainContext::channel(glib::Priority::DEFAULT);
    let running = Arc::clone(&window_imp.running);
    let received_listbox = window_imp.received_listbox.clone();
    let received_scroll = window_imp.received_scroll.clone();

    rx.attach(None, move |msg: String| {
        if msg.contains("Recv file") {
            let clean_msg = msg.strip_prefix("STDERR: ").unwrap_or(&msg);
            let timestamp = if clean_msg.len() >= 19 { &clean_msg[..19] } else { "" };
            let formatted_time = format_timestamp(timestamp);

            if let Some(start) = clean_msg.find("file=") {
                let after_file = &clean_msg[start + 5..];
                let filename = if after_file.starts_with('"') {
                    if let Some(end) = after_file.find('"') {
                        &after_file[1..end]
                    } else {
                        after_file.trim()
                    }
                } else {
                    after_file.split_whitespace().next().unwrap_or("unknown")
                };

                if !filename.is_empty() && filename != "unknown" {
                    add_received_entry(&received_listbox, &received_scroll, &formatted_time, filename);
                }
            }
        }
        glib::ControlFlow::Continue
    });

    std::thread::spawn(move || {
        let mut child = match Command::new("localsend")
            .arg("recv")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
        {
            Ok(c) => c,
            Err(_) => return,
        };

        let stdout = child.stdout.take();
        let stderr = child.stderr.take();

        if let Some(stderr) = stderr {
            let reader = BufReader::new(stderr);
            for line in reader.lines() {
                if !running.load(Ordering::SeqCst) {
                    break;
                }
                if let Ok(line) = line {
                    let _ = tx.send(format!("STDERR: {}", line));
                }
            }
        }

        if let Some(stdout) = stdout {
            let reader = BufReader::new(stdout);
            for line in reader.lines() {
                if !running.load(Ordering::SeqCst) {
                    break;
                }
                if let Ok(line) = line {
                    let _ = tx.send(line);
                }
            }
        }

        let _ = child.wait();
        let _ = tx.send("DONE".to_string());
    });
}

pub fn stop(window_imp: &Window) {
    window_imp.running.store(false, Ordering::SeqCst);
    window_imp.start_stop_button.set_label("Start Receiving");
    window_imp.status_label.set_label("Click Start Receiving to begin");
    window_imp.receive_spinner.set_spinning(false);

    let _ = Command::new("pkill")
        .arg("-f")
        .arg("localsend recv")
        .spawn();
}

fn format_timestamp(ts: &str) -> String {
    if ts.len() >= 19 {
        let time_part = &ts[11..19];
        let day = &ts[8..10];
        let month_num: u32 = ts[5..7].parse().unwrap_or(1);
        let year = &ts[0..4];

        let month_str = match month_num {
            1 => "Jan", 2 => "Feb", 3 => "Mar", 4 => "Apr",
            5 => "May", 6 => "Jun", 7 => "Jul", 8 => "Aug",
            9 => "Sep", 10 => "Oct", 11 => "Nov", 12 => "Dec",
            _ => "???",
        };

        return format!("{} | {} {}, {}", time_part, day, month_str, year);
    }
    ts.to_string()
}

fn add_received_entry(listbox: &gtk::ListBox, scroll: &gtk::ScrolledWindow, formatted_time: &str, filename: &str) {
    let row = gtk::ListBoxRow::new();
    row.add_css_class("card");
    row.set_margin_top(6);
    row.set_margin_bottom(6);
    row.set_margin_start(8);
    row.set_margin_end(8);

    let hbox = gtk::Box::new(gtk::Orientation::Horizontal, 16);
    hbox.set_margin_start(16);
    hbox.set_margin_end(16);
    hbox.set_margin_top(14);
    hbox.set_margin_bottom(14);

    let icon = gtk::Image::from_icon_name("document-new-symbolic");
    icon.set_icon_size(gtk::IconSize::Large);
    icon.set_hexpand(false);

    let vbox = gtk::Box::new(gtk::Orientation::Vertical, 8);
    vbox.set_hexpand(true);

    let filename_label = gtk::Label::new(Some(filename));
    filename_label.set_halign(gtk::Align::Start);
    filename_label.set_hexpand(true);
    filename_label.set_markup(&format!("<b>{}</b>", filename));

    let frame = gtk::Frame::new(Some(formatted_time));
    frame.set_halign(gtk::Align::Center);
    frame.set_valign(gtk::Align::Center);
    frame.set_margin_top(8);
    frame.add_css_class("frame-highlight");

    if let Some(child) = frame.child() {
        if let Some(label) = child.downcast_ref::<gtk::Label>() {
            label.set_markup(&format!("<span foreground='#1c71d8' font_weight='500' font_size='small'>{}</span>", formatted_time));
        }
    }

    vbox.append(&filename_label);
    vbox.append(&frame);

    hbox.append(&icon);
    hbox.append(&vbox);
    row.set_child(Some(&hbox));
    listbox.append(&row);

    scroll.vadjustment().set_value(scroll.vadjustment().upper());
}