use super::{menu_button, tag, Ctx};
use gtk4 as gtk;
use gtk::{glib, prelude::*};
use swayipc::{Connection, EventType};
use std::time::Duration;

compile_error!("this workspaces.rs is being compiled");

struct Workspace {
    name: String,
    focused: bool,
    urgent: bool,
}

fn query_workspaces() -> Option<Vec<Workspace>> {
    let mut conn = Connection::new().ok()?;
    let workspaces: Vec<Workspace> = conn
        .get_workspaces()
        .ok()?
        .into_iter()
        .map(|w| Workspace { name: w.name, focused: w.focused, urgent: w.urgent })
        .collect();

    if workspaces.is_empty() {
        None
    } else {
        Some(workspaces)
    }
}

fn switch_to(name: String) {
    // Off the UI thread, so a slow IPC reply can't freeze the bar.
    std::thread::spawn(move || {
        let escaped = name.replace('\\', "\\\\").replace('"', "\\\"");
        let cmd = format!("workspace --no-auto-back-and-forth \"{escaped}\"");
        if let Ok(mut conn) = Connection::new() {
            let _ = conn.run_command(cmd);
        }
    });
}

pub fn build(ctx: &Ctx) -> gtk::Widget {
    let icon = ctx.cfg.icon.clone().unwrap_or_else(|| "▦".into());
    let format = ctx.cfg.format.clone().unwrap_or_else(|| "{icon} {current}/{total}".into());

    let list = gtk::Box::new(gtk::Orientation::Vertical, 2);
    let (mb, pop) = menu_button(ctx, &list);
    mb.set_label(&icon);
    tag(&mb, "workspaces");
    eprintln!("workspaces: new popup code running");
mb.connect_active_notify(|b| eprintln!("workspaces: active = {}", b.is_active()));

    let (tx, rx) = async_channel::unbounded::<Vec<Workspace>>();

    std::thread::spawn(move || {
        // Subscribe before the first query, so no change slips in between.
        let events = Connection::new()
            .and_then(|conn| conn.subscribe([EventType::Workspace]));

        if let Some(workspaces) = query_workspaces() {
            let _ = tx.send_blocking(workspaces);
        }

        if let Ok(event_stream) = events {
            for event in event_stream {
                // An error usually means the socket is gone: fall back to polling.
                if event.is_err() {
                    break;
                }
                if let Some(workspaces) = query_workspaces() {
                    if tx.send_blocking(workspaces).is_err() {
                        return;
                    }
                }
            }
        }

        loop {
            std::thread::sleep(Duration::from_secs(2));
            if let Some(workspaces) = query_workspaces() {
                if tx.send_blocking(workspaces).is_err() {
                    return;
                }
            }
        }
    });

    let report = ctx.report.clone();
    let button = mb.clone();
    glib::spawn_future_local(async move {
        while let Ok(workspaces) = rx.recv().await {
            let current = workspaces.iter().position(|w| w.focused).map_or(1, |p| p + 1);
            let text = format
                .replace("{icon}", &icon)
                .replace("{current}", &current.to_string())
                .replace("{total}", &workspaces.len().to_string());
            button.set_label(text.trim());
            report(&text, "");

            // Rebuild the popup so it always matches the open workspaces.
            while let Some(child) = list.first_child() {
                list.remove(&child);
            }
            for ws in workspaces {
                let b = gtk::Button::with_label(&ws.name);
                // The focused workspace is highlighted, the rest are flat.
                b.add_css_class(if ws.focused { "suggested-action" } else { "flat" });
                if ws.urgent {
                    b.add_css_class("urgent");
                }
                let (pop, name) = (pop.clone(), ws.name);
                b.connect_clicked(move |_| {
                    pop.popdown();
                    switch_to(name.clone());
                });
                list.append(&b);
            }
        }
    });

    mb.upcast()
}
