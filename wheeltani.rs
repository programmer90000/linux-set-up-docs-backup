use super::{tag, Ctx};
use gtk4 as gtk;
use gtk::{glib, prelude::*};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::Command;
use std::sync::mpsc;
use std::time::Duration;

pub fn build(ctx: &Ctx) -> gtk::Widget {
    let icon = ctx.cfg.icon.clone().unwrap_or_else(|| "🖱".into());
    let label = gtk::Label::new(Some(&icon));
    tag(&label, "wheeltani");
    label.set_visible(false);

    let fifo_path = "/tmp/wheeltani_status_fifo";

    // Ensure the FIFO exists
    if !Path::new(fifo_path).exists() {
        let _ = Command::new("mkfifo").arg(fifo_path).status();
    }

    // Create a thread-safe channel for communication
    let (sender, receiver) = mpsc::channel::<bool>();

    // Spawn a background thread to read from the FIFO safely
    std::thread::spawn(move || {
        loop {
            if let Ok(file) = File::open(fifo_path) {
                let reader = BufReader::new(file);
                for line in reader.lines() {
                    if let Ok(status) = line {
                        let active = status.trim() == "active";
                        if sender.send(active).is_err() {
                            break;
                        }
                    }
                }
            } else {
                std::thread::sleep(Duration::from_secs(1));
            }
        }
    });

    let label_clone = label.clone();
    
    // Poll the channel receiver on the main GTK thread non-blockingly
    glib::timeout_add_local(Duration::from_millis(100), move || {
        while let Ok(active) = receiver.try_recv() {
            label_clone.set_visible(active);
        }
        glib::ControlFlow::Continue
    });

    label.upcast()
}