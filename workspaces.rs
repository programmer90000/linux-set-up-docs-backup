use super::{menu_button, tag, Ctx};
use gtk4 as gtk;
use gtk::{glib, prelude::*};
use std::time::Duration;
use swayipc::{Connection, EventType};

#[derive(Clone, Debug)]
struct WorkspaceItem {
    name: String,
    focused: bool,
}

fn fetch_workspaces() -> Option<Vec<WorkspaceItem>> {
    let mut conn = Connection::new().ok()?;
    let workspaces = conn.get_workspaces().ok()?;
    Some(
        workspaces
            .into_iter()
            .map(|w| WorkspaceItem {
                name: w.name,
                focused: w.focused,
            })
            .collect(),
    )
}

fn switch_workspace(name: &str) {
    let escaped = name.replace('\\', "\\\\").replace('"', "\\\"");
    if let Ok(mut conn) = Connection::new() {
        let _ = conn.run_command(&format!("workspace \"{}\"", escaped));
    }
}

fn rebuild_list(list: &gtk::Box, pop: &gtk::Popover, items: &[WorkspaceItem]) {
    eprintln!("workspaces: {items:?}");

    while let Some(child) = list.first_child() {
        list.remove(&child);
    }

    for ws in items {
        let btn = gtk::Button::with_label(&ws.name);
        btn.add_css_class("flat");
        if ws.focused {
            btn.add_css_class("focused");
        }

        let pop = pop.clone();
        let target = ws.name.clone();
        btn.connect_clicked(move |_| {
            pop.popdown();
            switch_workspace(&target);
        });

        list.append(&btn);
    }
}

fn install_css() {
    let provider = gtk::CssProvider::new();
    provider.load_from_data(
        "
        popover box button.focused,
        popover box button.focused:hover,
        popover box button.focused:active {
            background-color: #ff0000;
            background-image: none;
            color: #ffffff;
        }
        popover box button.focused > label {
            color: #ffffff;
        }
        ",
    );
    if let Some(display) = gtk::gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_USER,
        );
    }
}

pub fn build(ctx: &Ctx) -> gtk::Widget {
    install_css();

    let list = gtk::Box::new(gtk::Orientation::Vertical, 2);
    let (mb, pop) = menu_button(ctx, &list);
    mb.set_label(ctx.cfg.icon.as_deref().unwrap_or("▦"));
    tag(&mb, "workspaces-menu");

    let (tx, rx) = async_channel::unbounded::<Vec<WorkspaceItem>>();

    std::thread::spawn(move || {
        if let Some(items) = fetch_workspaces() {
            let _ = tx.send_blocking(items);
        }

        if let Ok(conn) = Connection::new() {
            if let Ok(events) = conn.subscribe([EventType::Workspace]) {
                for ev in events {
                    if ev.is_ok() {
                        if let Some(items) = fetch_workspaces() {
                            if tx.send_blocking(items).is_err() {
                                return;
                            }
                        }
                    }
                }
            }
        }

        loop {
            std::thread::sleep(Duration::from_secs(2));
            if let Some(items) = fetch_workspaces() {
                if tx.send_blocking(items).is_err() {
                    return;
                }
            }
        }
    });

    let list_ui = list.clone();
    let pop_ui = pop.clone();
    glib::spawn_future_local(async move {
        while let Ok(items) = rx.recv().await {
            rebuild_list(&list_ui, &pop_ui, &items);
        }
    });

    mb.upcast()
}
