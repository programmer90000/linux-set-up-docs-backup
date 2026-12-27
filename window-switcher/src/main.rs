use eframe::egui;
use serde_json::Value;
use std::collections::BTreeMap;
use std::process::{Command, Stdio};

#[derive(Clone)]
struct WindowEntry {
    id: String,
    app: String,
    title: String,
}

#[derive(Default)]
struct WorkspaceTree {
    current: Option<String>,
    by_workspace: BTreeMap<String, Vec<WindowEntry>>,
}

fn str_field<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key).and_then(|x| x.as_str())
}

fn non_null<'a>(v: Option<&'a Value>) -> Option<&'a Value> {
    v.filter(|x| !x.is_null() && **x != Value::Bool(false))
}

fn collect_windows(v: &Value, ws: &str, out: &mut Vec<WindowEntry>) {
    match v {
        Value::Object(map) => {
            let ty = str_field(v, "type");
            let has_pid = map.get("pid").map_or(false, |p| !p.is_null());
            if matches!(ty, Some("con") | Some("floating_con")) && has_pid {
                let id = map.get("id").map(|i| i.to_string()).unwrap_or_default();
                let app = non_null(map.get("app_id"))
                    .and_then(|x| x.as_str())
                    .or_else(|| {
                        non_null(map.get("window_properties").and_then(|w| w.get("class")))
                            .and_then(|x| x.as_str())
                    })
                    .unwrap_or("unknown")
                    .to_string();
                let title = str_field(v, "name").unwrap_or("").to_string();
                out.push(WindowEntry { id, app, title });
            }
            for child in map.values() {
                collect_windows(child, ws, out);
            }
        }
        Value::Array(arr) => {
            for child in arr {
                collect_windows(child, ws, out);
            }
        }
        _ => {}
    }
}

fn find_workspaces(v: &Value, data: &mut WorkspaceTree) {
    match v {
        Value::Object(map) => {
            if str_field(v, "type") == Some("workspace") {
                let ws = str_field(v, "name").unwrap_or("").to_string();
                if v.get("focused").and_then(|x| x.as_bool()) == Some(true) {
                    data.current = Some(ws.clone());
                }
                let mut windows = Vec::new();
                collect_windows(v, &ws, &mut windows);
                // Ensure empty workspaces still appear as buttons if focused
                data.by_workspace.entry(ws).or_default().extend(windows);
            } else {
                for child in map.values() {
                    find_workspaces(child, data);
                }
            }
        }
        Value::Array(arr) => {
            for child in arr {
                find_workspaces(child, data);
            }
        }
        _ => {}
    }
}

fn load_sway_tree() -> WorkspaceTree {
    let mut data = WorkspaceTree::default();
    let Ok(output) = Command::new("swaymsg").args(["-t", "get_tree"]).output() else {
        return data;
    };
    if let Ok(tree) = serde_json::from_slice::<Value>(&output.stdout) {
        find_workspaces(&tree, &mut data);
    }
    data
}

fn focus_window(con_id: &str) {
    let _ = Command::new("swaymsg")
        .arg(format!("[con_id={con_id}] focus"))
        .stdout(Stdio::null())
        .status();
}

struct SwitcherApp {
    tree: WorkspaceTree,
    selected_ws: String,
    search: String,
}

impl SwitcherApp {
    fn new() -> Self {
        let tree = load_sway_tree();
        let selected_ws = tree
            .current
            .clone()
            .or_else(|| tree.by_workspace.keys().next().cloned())
            .unwrap_or_default();

        Self {
            tree,
            selected_ws,
            search: String::new(),
        }
    }
}

impl eframe::App for SwitcherApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Allow closing quickly with Escape
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            // Top bar: clickable workspace buttons
            ui.horizontal_wrapped(|ui| {
                for ws in self.tree.by_workspace.keys() {
                    let is_selected = *ws == self.selected_ws;
                    let is_current = self.tree.current.as_deref() == Some(ws.as_str());
                    let label = if is_current {
                        format!("{ws} *")
                    } else {
                        ws.clone()
                    };

                    if ui.selectable_label(is_selected, label).clicked() {
                        self.selected_ws = ws.clone();
                    }
                }
            });

            ui.separator();

            // Optional search box
            ui.horizontal(|ui| {
                ui.label("Filter:");
                ui.text_edit_singleline(&mut self.search);
            });

            ui.separator();

            // Scrollable window list for the selected workspace
            let query = self.search.to_lowercase();
            let mut to_focus = None;

            egui::ScrollArea::vertical().show(ui, |ui| {
                if let Some(windows) = self.tree.by_workspace.get(&self.selected_ws) {
                    let mut shown = 0;
                    for win in windows {
                        let text = format!("{} — {}", win.app, win.title);
                        if !query.is_empty() && !text.to_lowercase().contains(&query) {
                            continue;
                        }
                        shown += 1;

                        let btn = egui::Button::new(text).frame(true);
                        if ui
                            .add_sized([ui.available_width(), 28.0], btn)
                            .clicked()
                        {
                            to_focus = Some(win.id.clone());
                        }
                    }

                    if shown == 0 {
                        ui.weak("No matching windows in this workspace.");
                    }
                } else {
                    ui.weak("No workspaces found.");
                }
            });

            if let Some(con_id) = to_focus {
                focus_window(&con_id);
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([600.0, 380.0])
            .with_title("Window Switcher")
            .with_always_on_top(),
        ..Default::default()
    };

    eframe::run_native(
        "window-switcher",
        options,
        Box::new(|_cc| Ok(Box::new(SwitcherApp::new()))),
    )
}
