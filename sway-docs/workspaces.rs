use super::{menu_button, tag, Ctx};
use gtk4 as gtk;
use gtk::{glib, prelude::*};
use std::time::Duration;
use swayipc::{Connection, EventType};

fn fetch_workspace_names() -> Option<Vec<String>> {
    let mut conn = Connection::new().ok()?;
    let workspaces = conn.get_workspaces().ok()?;
    Some(workspaces.into_iter().map(|w| w.name).collect())
}

fn switch_workspace(name: &str) {
    let escaped = name.replace('\\', "\\\\").replace('"', "\\\"");
    if let Ok(mut conn) = Connection::new() {
        let _ = conn.run_command(&format!("workspace \"{}\"", escaped));
    }
}

fn rebuild_list(list: &gtk::Box, pop: &gtk::Popover, names: &[String]) {
    while let Some(child) = list.first_child() {
        list.remove(&child);
    }

    for ws_name in names {
        let btn = gtk::Button::with_label(ws_name);
        btn.add_css_class("flat");

        let pop = pop.clone();
        let target = ws_name.clone();
        btn.connect_clicked(move |_| {
            pop.popdown();
            switch_workspace(&target);
        });

        list.append(&btn);
    }
}

pub fn build(ctx: &Ctx) -> gtk::Widget {
    let list = gtk::Box::new(gtk::Orientation::Vertical, 2);
    let (mb, pop) = menu_button(ctx, &list);
    mb.set_label(ctx.cfg.icon.as_deref().unwrap_or("▦"));
    tag(&mb, "workspaces-menu");

    let (tx, rx) = async_channel::unbounded::<Vec<String>>();

    std::thread::spawn(move || {
        if let Some(names) = fetch_workspace_names() {
            let _ = tx.send_blocking(names);
        }

        if let Ok(conn) = Connection::new() {
            if let Ok(events) = conn.subscribe([EventType::Workspace]) {
                for ev in events {
                    if ev.is_ok() {
                        if let Some(names) = fetch_workspace_names() {
                            if tx.send_blocking(names).is_err() {
                                return;
                            }
                        }
                    }
                }
            }
        }

        loop {
            std::thread::sleep(Duration::from_secs(2));
            if let Some(names) = fetch_workspace_names() {
                if tx.send_blocking(names).is_err() {
                    return;
                }
            }
        }
    });

    let list_ui = list.clone();
    let pop_ui = pop.clone();
    glib::spawn_future_local(async move {
        while let Ok(names) = rx.recv().await {
            rebuild_list(&list_ui, &pop_ui, &names);
        }
    });

    mb.upcast()
}
