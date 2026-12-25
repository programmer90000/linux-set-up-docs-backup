use super::{menu_button, tag, Ctx};
use gtk4 as gtk;
use gtk::{glib, prelude::*};
use std::time::Duration;
use swayipc::{Connection, EventType};

#[derive(Clone)]
struct WsEntry {
    name: String,
    focused: bool,
}

#[derive(Clone)]
struct WorkspaceState {
    current: u64,
    total: u64,
    workspaces: Vec<WsEntry>,
}

fn escape_sway_str(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn switch_workspace(name: &str) {
    let target = name.to_string();
    std::thread::spawn(move || {
        if let Ok(mut conn) = Connection::new() {
            let cmd = format!("workspace \"{}\"", escape_sway_str(&target));
            let _ = conn.run_command(&cmd);
        }
    });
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

    let entries = workspaces
        .into_iter()
        .map(|w| WsEntry {
            name: w.name,
            focused: w.focused,
        })
        .collect();

    Some(WorkspaceState {
        current,
        total,
        workspaces: entries,
    })
}

pub fn build(ctx: &Ctx) -> gtk::Widget {
    let icon = ctx.cfg.icon.clone().unwrap_or_else(|| "▦".into());
    let format = ctx
        .cfg
        .format
        .clone()
        .unwrap_or_else(|| "{icon} {current}/{total}".into());

    let list = gtk::Box::new(gtk::Orientation::Vertical, 2);
    let placeholder = gtk::Label::new(Some("No workspaces"));
    list.append(&placeholder);

    let (mb, pop) = menu_button(ctx, &list);
    mb.set_label(&icon);
    tag(&mb, "workspaces");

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
    let mb_ui = mb.clone();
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
            mb_ui.set_label(&trimmed);
            report(&text, "");

            while let Some(child) = list.first_child() {
                list.remove(&child);
            }

            for ws in state.workspaces {
                let label = if ws.focused {
                    format!("• {}", ws.name)
                } else {
                    ws.name.clone()
                };
                let btn = gtk::Button::with_label(&label);
                btn.add_css_class("flat");
                if ws.focused {
                    btn.add_css_class("focused");
                }

                let pop_click = pop.clone();
                let ws_name = ws.name;
                btn.connect_clicked(move |_| {
                    pop_click.popdown();
                    switch_workspace(&ws_name);
                });

                list.append(&btn);
            }
        }
    });

    mb.upcast()
}
