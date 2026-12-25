use super::{menu_button, tag, Ctx};
use gtk4 as gtk;
use gtk::{glib, prelude::*};
use std::time::Duration;
use swayipc::{Connection, EventType};

#[derive(Clone, Debug, PartialEq, Eq)]
struct WorkspaceInfo {
    name: String,
    focused: bool,
    urgent: bool,
    output: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct WorkspaceState {
    current: u64,
    total: u64,
    items: Vec<WorkspaceInfo>,
}

fn query_workspaces() -> Option<WorkspaceState> {
    let mut conn = Connection::new().ok()?;
    let workspaces = conn.get_workspaces().ok()?;

    let total = workspaces.len() as u64;
    if total == 0 {
        return None;
    }

    let current = workspaces
        .iter()
        .position(|w| w.focused)
        .map(|p| (p + 1) as u64)
        .unwrap_or(1);

    let items = workspaces
        .into_iter()
        .map(|w| WorkspaceInfo {
            name: w.name,
            focused: w.focused,
            urgent: w.urgent,
            output: w.output,
        })
        .collect();

    Some(WorkspaceState {
        current,
        total,
        items,
    })
}

fn rebuild_list(list_box: &gtk::ListBox, items: &[WorkspaceInfo]) {
    while let Some(child) = list_box.first_child() {
        list_box.remove(&child);
    }

    if items.is_empty() {
        let empty = gtk::Label::new(Some("No open workspaces"));
        empty.set_xalign(0.0);
        empty.add_css_class("muted");
        list_box.append(&empty);
        return;
    }

    for ws in items {
        let row_box = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        row_box.set_margin_start(6);
        row_box.set_margin_end(6);
        row_box.set_margin_top(4);
        row_box.set_margin_bottom(4);

        let name_label = gtk::Label::new(Some(&ws.name));
        name_label.set_xalign(0.0);
        name_label.set_hexpand(true);
        if ws.focused {
            name_label.add_css_class("focused");
        }
        if ws.urgent {
            name_label.add_css_class("urgent");
        }

        let out_label = gtk::Label::new(Some(&ws.output));
        out_label.add_css_class("muted");

        row_box.append(&name_label);
        row_box.append(&out_label);

        list_box.append(&row_box);
    }
}

pub fn build(ctx: &Ctx) -> gtk::Widget {
    let icon = ctx.cfg.icon.clone().unwrap_or_else(|| "▦".into());
    let format = ctx
        .cfg
        .format
        .clone()
        .unwrap_or_else(|| "{icon} {current}/{total}".into());

    let label = gtk::Label::new(Some(&icon));
    tag(&label, "workspaces");

    let content = gtk::Box::new(gtk::Orientation::Vertical, 8);
    content.set_margin_start(12);
    content.set_margin_end(12);
    content.set_margin_top(12);
    content.set_margin_bottom(12);

    let title = gtk::Label::new(Some("Workspaces"));
    title.set_xalign(0.0);
    title.add_css_class("section-title");
    content.append(&title);

    let list_box = gtk::ListBox::new();
    list_box.set_selection_mode(gtk::SelectionMode::None);
    content.append(&list_box);

    rebuild_list(&list_box, &[]);

    let (mb, pop) = menu_button(ctx, &content);
    mb.set_child(Some(&label));
    mb.add_css_class("flat");
    tag(&mb, "workspaces");

    mb.connect_active_notify(|mb| {
        eprintln!("workspaces MenuButton active={}", mb.is_active());
    });
    pop.connect_show(|_| {
        eprintln!("workspaces popover shown");
    });
    pop.connect_closed(|_| {
        eprintln!("workspaces popover closed");
    });

    let (tx, rx) = async_channel::unbounded::<WorkspaceState>();

    std::thread::spawn(move || {
        if let Some(state) = query_workspaces() {
            let _ = tx.send_blocking(state);
        }

        if let Ok(conn) = Connection::new() {
            if let Ok(event_stream) = conn.subscribe([EventType::Workspace]) {
                for event in event_stream {
                    if event.is_ok() {
                        if let Some(state) = query_workspaces() {
                            if tx.send_blocking(state).is_err() {
                                return;
                            }
                        }
                    }
                }
            }
        }

        loop {
            std::thread::sleep(Duration::from_secs(2));
            if let Some(state) = query_workspaces() {
                if tx.send_blocking(state).is_err() {
                    return;
                }
            }
        }
    });

    let report = ctx.report.clone();
    let l = label.clone();
    let lb = list_box.clone();
    glib::spawn_future_local(async move {
        while let Ok(state) = rx.recv().await {
            let text = if state.total == 0 {
                "n/a".to_string()
            } else {
                format
                    .replace("{icon}", &icon)
                    .replace("{current}", &state.current.to_string())
                    .replace("{total}", &state.total.to_string())
            };
            let trimmed = text.trim().to_string();
            l.set_text(&trimmed);
            rebuild_list(&lb, &state.items);
            report(&trimmed, "");
        }
    });

    mb.upcast()
}
