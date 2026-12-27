use eframe::egui::{self, Color32, CornerRadius, Frame, Key, Margin, ScrollArea, Stroke};
use serde_json::Value;
use std::process::{Command, Stdio};

#[derive(Clone)]
struct WindowEntry {
    con_id: String,
    workspace: String,
    app: String,
    title: String,
    search_text: String,
}

#[derive(Clone)]
struct WorkspaceInfo {
    name: String,
    focused: bool,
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
                let con_id = map
                    .get("id")
                    .and_then(|i| {
                        i.as_u64()
                            .map(|n| n.to_string())
                            .or_else(|| Some(i.to_string()))
                    })
                    .unwrap_or_default();
                let app = non_null(map.get("app_id"))
                    .and_then(|x| x.as_str())
                    .or_else(|| {
                        non_null(map.get("window_properties").and_then(|w| w.get("class")))
                            .and_then(|x| x.as_str())
                    })
                    .unwrap_or("unknown")
                    .to_string();
                let title = str_field(v, "name").unwrap_or("").to_string();
                let search_text = format!("[{ws}] {app} — {title}").to_lowercase();

                out.push(WindowEntry {
                    con_id,
                    workspace: ws.to_string(),
                    app,
                    title,
                    search_text,
                });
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

fn find_workspaces(v: &Value, out: &mut Vec<WindowEntry>) {
    match v {
        Value::Object(map) => {
            if str_field(v, "type") == Some("workspace") {
                let ws = str_field(v, "name").unwrap_or("");
                collect_windows(v, ws, out);
            } else {
                for child in map.values() {
                    find_workspaces(child, out);
                }
            }
        }
        Value::Array(arr) => {
            for child in arr {
                find_workspaces(child, out);
            }
        }
        _ => {}
    }
}

fn fetch_workspaces() -> Vec<WorkspaceInfo> {
    let output = Command::new("swaymsg")
        .args(["-t", "get_workspaces"])
        .output()
        .expect("failed to run swaymsg -t get_workspaces");
    let list: Value =
        serde_json::from_slice(&output.stdout).expect("invalid JSON from swaymsg get_workspaces");

    let mut workspaces = Vec::new();
    if let Some(arr) = list.as_array() {
        for item in arr {
            if let Some(name) = str_field(item, "name") {
                let focused = item.get("focused").and_then(|b| b.as_bool()).unwrap_or(false);
                workspaces.push(WorkspaceInfo {
                    name: name.to_string(),
                    focused,
                });
            }
        }
    }
    workspaces
}

fn fetch_windows() -> Vec<WindowEntry> {
    let output = Command::new("swaymsg")
        .args(["-t", "get_tree"])
        .output()
        .expect("failed to run swaymsg -t get_tree");
    let tree: Value =
        serde_json::from_slice(&output.stdout).expect("invalid JSON from swaymsg get_tree");

    let mut windows = Vec::new();
    find_workspaces(&tree, &mut windows);
    windows
}

fn focus_window(con_id: &str) {
    if con_id.is_empty() {
        return;
    }
    let _ = Command::new("swaymsg")
        .arg(format!("[con_id={con_id}] focus"))
        .stdout(Stdio::null())
        .status();
}

struct SwitcherApp {
    workspaces: Vec<WorkspaceInfo>,
    windows: Vec<WindowEntry>,
    active_workspace: Option<String>,
    query: String,
    selected: usize,
    focus_search: bool,
}

impl SwitcherApp {
    fn new(
        cc: &eframe::CreationContext<'_>,
        workspaces: Vec<WorkspaceInfo>,
        windows: Vec<WindowEntry>,
    ) -> Self {
        apply_custom_theme(&cc.egui_ctx);

        let initial_ws = workspaces
            .iter()
            .find(|w| w.focused)
            .map(|w| w.name.clone())
            .or_else(|| windows.first().map(|w| w.workspace.clone()));

        Self {
            workspaces,
            windows,
            active_workspace: initial_ws,
            query: String::new(),
            selected: 0,
            focus_search: true,
        }
    }

    fn workspace_names(&self) -> Vec<String> {
        if !self.workspaces.is_empty() {
            return self.workspaces.iter().map(|w| w.name.clone()).collect();
        }
        let mut names = Vec::new();
        for w in &self.windows {
            if !names.contains(&w.workspace) {
                names.push(w.workspace.clone());
            }
        }
        names
    }

    fn count_in_workspace(&self, ws_name: &str) -> usize {
        self.windows.iter().filter(|w| w.workspace == ws_name).count()
    }

    fn filtered(&self) -> Vec<&WindowEntry> {
        let needle = self.query.trim().to_lowercase();
        self.windows
            .iter()
            .filter(|w| {
                let ws_ok = match &self.active_workspace {
                    Some(active) => &w.workspace == active,
                    None => true,
                };
                let text_ok = needle.is_empty() || w.search_text.contains(&needle);
                ws_ok && text_ok
            })
            .collect()
    }

    fn activate(&self, ctx: &egui::Context, entry: &WindowEntry) {
        focus_window(&entry.con_id);
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
}

fn apply_custom_theme(ctx: &egui::Context) {
    ctx.global_style_mut(|style| {
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        style.spacing.button_padding = egui::vec2(10.0, 8.0);

        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = Color32::from_rgb(24, 26, 31);
        visuals.window_fill = Color32::from_rgb(24, 26, 31);
        visuals.widgets.inactive.bg_fill = Color32::from_rgb(33, 36, 43);
        visuals.widgets.inactive.corner_radius = CornerRadius::same(6);
        visuals.widgets.hovered.bg_fill = Color32::from_rgb(45, 50, 60);
        visuals.widgets.hovered.corner_radius = CornerRadius::same(6);
        visuals.widgets.active.bg_fill = Color32::from_rgb(66, 118, 214);
        visuals.widgets.active.corner_radius = CornerRadius::same(6);
        visuals.selection.bg_fill = Color32::from_rgb(52, 92, 168);

        style.visuals = visuals;
    });
}

impl eframe::App for SwitcherApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }

        let matches: Vec<WindowEntry> = self.filtered().into_iter().cloned().collect();
        if matches.is_empty() {
            self.selected = 0;
        } else if self.selected >= matches.len() {
            self.selected = matches.len() - 1;
        }

        if ctx.input(|i| i.key_pressed(Key::ArrowDown)) && !matches.is_empty() {
            self.selected = (self.selected + 1) % matches.len();
        }
        if ctx.input(|i| i.key_pressed(Key::ArrowUp)) && !matches.is_empty() {
            self.selected = if self.selected == 0 {
                matches.len() - 1
            } else {
                self.selected - 1
            };
        }
        if ctx.input(|i| i.key_pressed(Key::Enter)) {
            if let Some(chosen) = matches.get(self.selected).cloned() {
                self.activate(&ctx, &chosen);
                return;
            }
        }

        let panel_fill = ctx.global_style().visuals.panel_fill;
        let panel_frame = Frame::new()
            .fill(panel_fill)
            .inner_margin(Margin::same(12));

        egui::CentralPanel::default()
            .frame(panel_frame)
            .show(ui, |ui| {
                let search_id = ui.make_persistent_id("window_search");
                let response = ui.add(
                    egui::TextEdit::singleline(&mut self.query)
                        .id(search_id)
                        .hint_text("Type to filter windows...")
                        .desired_width(f32::INFINITY),
                );
                if self.focus_search {
                    response.request_focus();
                    self.focus_search = false;
                }

                ui.add_space(4.0);

                // Workspace bar: shows all workspaces; clicking toggles filtering to that workspace.
                let ws_names = self.workspace_names();
                ScrollArea::horizontal()
                    .id_salt("workspace_bar")
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let all_selected = self.active_workspace.is_none();
                            let all_label = format!("All ({})", self.windows.len());
                            let all_btn = egui::Button::new(all_label).fill(if all_selected {
                                Color32::from_rgb(52, 92, 168)
                            } else {
                                Color32::from_rgb(33, 36, 43)
                            });
                            if ui.add(all_btn).clicked() {
                                self.active_workspace = None;
                                self.selected = 0;
                            }

                            for ws in &ws_names {
                                let is_active = self.active_workspace.as_deref() == Some(ws.as_str());
                                let count = self.count_in_workspace(ws);
                                let label = format!("{ws} ({count})");
                                let btn = egui::Button::new(label).fill(if is_active {
                                    Color32::from_rgb(52, 92, 168)
                                } else {
                                    Color32::from_rgb(33, 36, 43)
                                });
                                if ui.add(btn).clicked() {
                                    if is_active {
                                        self.active_workspace = None;
                                    } else {
                                        self.active_workspace = Some(ws.clone());
                                    }
                                    self.selected = 0;
                                }
                            }
                        });
                    });

                ui.add_space(6.0);

                ScrollArea::vertical()
                    .id_salt("window_list")
                    .show(ui, |ui| {
                        for (idx, win) in matches.iter().enumerate() {
                            let is_selected = idx == self.selected;
                            let row_bg = if is_selected {
                                ui.visuals().selection.bg_fill
                            } else {
                                ui.visuals().widgets.inactive.bg_fill
                            };
                            let stroke = if is_selected {
                                Stroke::new(1.0, Color32::from_rgb(120, 165, 250))
                            } else {
                                Stroke::NONE
                            };

                            let row_frame = Frame::new()
                                .fill(row_bg)
                                .stroke(stroke)
                                .corner_radius(CornerRadius::same(6))
                                .inner_margin(Margin::symmetric(10, 7));

                            let row_resp = row_frame.show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.colored_label(
                                        Color32::from_rgb(130, 195, 165),
                                        format!("[{}]", win.workspace),
                                    );
                                    ui.strong(&win.app);
                                    ui.colored_label(Color32::GRAY, "—");
                                    ui.label(&win.title);
                                });
                            });

                            let interact = ui.interact(
                                row_resp.response.rect,
                                ui.make_persistent_id(("row", &win.con_id)),
                                egui::Sense::click(),
                            );
                            if interact.hovered() {
                                self.selected = idx;
                            }
                            if interact.clicked() {
                                self.activate(&ctx, win);
                            }
                        }
                    });
            });
    }
}

fn main() -> eframe::Result<()> {
    let workspaces = fetch_workspaces();
    let windows = fetch_windows();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Window Switcher")
            .with_inner_size([640.0, 400.0])
            .with_decorations(false),
        ..Default::default()
    };

    eframe::run_native(
        "window-switcher",
        options,
        Box::new(|cc| Ok(Box::new(SwitcherApp::new(cc, workspaces, windows)))),
    )
}
