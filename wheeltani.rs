use super::{tag, Ctx};
use gtk4 as gtk;
use gtk::{glib, prelude::*};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::Command;
use std::thread;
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

    // Use async-channel to allow awaiting messages natively on the GLib main loop
    let (sender, receiver) = async_channel::unbounded();

    // Spawn a background thread to read from the FIFO safely
    thread::spawn(move || {
        loop {
            if let Ok(file) = File::open(fifo_path) {
                let reader = BufReader::new(file);
                for line in reader.lines() {
                    if let Ok(status) = line {
                        let active = status.trim() == "active";
                        // send_blocking allows pushing data from a standard OS thread into an async channel
                        if sender.send_blocking(active).is_err() {
                            break;
                        }
                    }
                }
            } else {
                thread::sleep(Duration::from_secs(1));
            }
        }
    });

    let label_clone = label.clone();
    
    // Await messages on the GLib event loop asynchronously (event-driven, zero polling)
    glib::spawn_future_local(async move {
        while let Ok(active) = receiver.recv().await {
            label_clone.set_visible(active);
        }
    });

    label.upcast()
}