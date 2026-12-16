mod config;

use iced::widget::{button, pick_list, scrollable, text, text_input, Column, Row};
use iced::{Color, Element, Length, Task, Theme};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, LazyLock, Mutex};

use config::Config;

use wayland_client::backend::{ObjectData, ObjectId};
use wayland_client::protocol::{wl_registry, wl_seat};
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle};
use wayland_protocols_wlr::foreign_toplevel::v1::client::{
    zwlr_foreign_toplevel_handle_v1::{self, ZwlrForeignToplevelHandleV1},
    zwlr_foreign_toplevel_manager_v1::{self, ZwlrForeignToplevelManagerV1},
};

type TitleMap = HashMap<String, String>;
type AssignmentMap = HashMap<String, String>;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct GroupStoreData {
    custom_groups: Vec<String>,
    assignments: AssignmentMap,
}

fn get_titles_cache_path() -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push("window-switcher-renames.json");
    path
}

fn get_groups_cache_path() -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push("window-switcher-groups.json");
    path
}

fn load_disk_titles() -> TitleMap {
    let path = get_titles_cache_path();
    if path.exists() {
        if let Ok(content) = fs::read_to_string(path) {
            if let Ok(map) = serde_json::from_str(&content) {
                return map;
            }
        }
    }
    HashMap::new()
}

fn save_disk_titles(map: &TitleMap) {
    let path = get_titles_cache_path();
    if let Ok(content) = serde_json::to_string(map) {
        let _ = fs::write(path, content);
    }
}

fn load_disk_groups() -> GroupStoreData {
    let path = get_groups_cache_path();
    if path.exists() {
        if let Ok(content) = fs::read_to_string(path) {
            if let Ok(data) = serde_json::from_str::<GroupStoreData>(&content) {
                return data;
            }
        }
    }
    GroupStoreData::default()
}

fn save_disk_groups(data: &GroupStoreData) {
    let path = get_groups_cache_path();
    if let Ok(content) = serde_json::to_string_pretty(data) {
        let _ = fs::write(path, content);
    }
}

static CUSTOM_TITLES: LazyLock<Mutex<TitleMap>> = LazyLock::new(|| Mutex::new(load_disk_titles()));

static GROUP_STORE: LazyLock<Mutex<GroupStoreData>> =
    LazyLock::new(|| Mutex::new(load_disk_groups()));

#[derive(Clone, Debug)]
pub struct RawWindowInfo {
    pub app_id: String,
    pub title: String,
    pub handle: ZwlrForeignToplevelHandleV1,
}

#[derive(Default)]
pub struct WaylandState {
    pub seat: Option<wl_seat::WlSeat>,
    pub manager: Option<ZwlrForeignToplevelManagerV1>,
    pub windows: Vec<RawWindowInfo>,
}

#[derive(Default, Debug, Clone)]
pub struct PendingWindow {
    pub app_id: String,
    pub title: String,
}

impl Dispatch<wl_registry::WlRegistry, ()> for WaylandState {
    fn event(
        state: &mut Self,
        registry: &wl_registry::WlRegistry,
        event: wl_registry::Event,
        _: &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        if let wl_registry::Event::Global {
            name,
            interface,
            version,
        } = event
        {
            if interface == "wl_seat" {
                state.seat =
                    Some(registry.bind::<wl_seat::WlSeat, _, _>(name, version.min(1), qh, ()));
            } else if interface == "zwlr_foreign_toplevel_manager_v1" {
                state.manager = Some(registry.bind::<ZwlrForeignToplevelManagerV1, _, _>(
                    name,
                    version.min(1),
                    qh,
                    (),
                ));
            }
        }
    }
}

impl Dispatch<wl_seat::WlSeat, ()> for WaylandState {
    fn event(
        _: &mut Self,
        _: &wl_seat::WlSeat,
        _: wl_seat::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ZwlrForeignToplevelManagerV1, ()> for WaylandState {
    fn event(
        _: &mut Self,
        _: &ZwlrForeignToplevelManagerV1,
        _: zwlr_foreign_toplevel_manager_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }

    fn event_created_child(_opcode: u16, qh: &QueueHandle<Self>) -> Arc<dyn ObjectData> {
        qh.make_data::<ZwlrForeignToplevelHandleV1, Arc<Mutex<PendingWindow>>>(
            Arc::new(Mutex::new(PendingWindow::default())),
        )
    }
}

impl Dispatch<ZwlrForeignToplevelHandleV1, Arc<Mutex<PendingWindow>>> for WaylandState {
    fn event(
        state: &mut Self,
        handle: &ZwlrForeignToplevelHandleV1,
        event: zwlr_foreign_toplevel_handle_v1::Event,
        data: &Arc<Mutex<PendingWindow>>,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            zwlr_foreign_toplevel_handle_v1::Event::AppId { app_id } => {
                if let Ok(mut pending) = data.lock() {
                    pending.app_id = app_id;
                }
            }
            zwlr_foreign_toplevel_handle_v1::Event::Title { title } => {
                if let Ok(mut pending) = data.lock() {
                    pending.title = title;
                }
            }
            zwlr_foreign_toplevel_handle_v1::Event::Closed => {
                let handle_id = format!("{:?}", handle.id());
                state
                    .windows
                    .retain(|w| format!("{:?}", w.handle.id()) != handle_id);
                if let Ok(mut titles) = CUSTOM_TITLES.lock() {
                    titles.remove(&handle_id);
                    save_disk_titles(&titles);
                }

                if let Ok(mut store) = GROUP_STORE.lock() {
                    store.assignments.remove(&handle_id);
                    save_disk_groups(&store);
                }
            }
            zwlr_foreign_toplevel_handle_v1::Event::Done => {
                if let Ok(pending) = data.lock() {
                    state.windows.push(RawWindowInfo {
                        app_id: pending.app_id.clone(),
                        title: pending.title.clone(),
                        handle: handle.clone(),
                    });
                }
            }
            _ => {}
        }
    }
}

pub fn theme(bg_hex: &str, bg_opacity: f32) -> Theme {
    let mut color = Color::parse(bg_hex).unwrap_or_else(|| Color::from_rgb(1.00, 1.00, 1.00));

    color.a = bg_opacity.clamp(0.0, 1.0);

    let palette = iced::theme::Palette {
        background: color,
        ..Theme::default().palette()
    };

    let theme = iced::theme::Custom::new("theme".to_string(), palette);
    Theme::Custom(Arc::new(theme))
}

pub fn main() -> iced::Result {
    let config = Config::load();
    let width = config.window.width;
    let height = config.window.height;
    let decorations = config.window.decorations;
    let bg_color = config.theme.background_color.clone();
    let bg_opacity = config.theme.background_opacity;
    let text_color = config.text.color.clone();
    let text_size = config.text.size;
    let search_enabled = config.search.enabled;

    let bg_color_for_theme = bg_color.clone();
    let bg_color_for_state = bg_color.clone();
    let text_color_for_state = text_color.clone();

    iced::application("Window Switcher", WindowSwitcher::update, WindowSwitcher::view)
        .subscription(WindowSwitcher::subscription)
        .window(iced::window::Settings {
            size: iced::Size::new(width, height),
            decorations,
            position: iced::window::Position::Centered,
            transparent: true,
            ..Default::default()
        })
        .theme(move |_state| theme(&bg_color_for_theme, bg_opacity))
        .run_with(move || {
            (
                WindowSwitcher::new(
                    bg_color_for_state,
                    bg_opacity,
                    text_color_for_state,
                    text_size,
                    search_enabled,
                ),
                Task::none(),
            )
        })
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum SortOrder {
    Alphabetical,
    NewestFirst,
    OldestFirst,
}

impl Default for SortOrder {
    fn default() -> Self {
        Self::Alphabetical
    }
}

impl std::fmt::Display for SortOrder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SortOrder::Alphabetical => write!(f, "Alphabetical"),
            SortOrder::NewestFirst => write!(f, "Most Recently Opened First"),
            SortOrder::OldestFirst => write!(f, "Oldest Opened First"),
        }
    }
}

#[derive(Debug, Clone)]
struct WindowInfo {
    app_id: String,
    title: String,
    handle: ZwlrForeignToplevelHandleV1,
    index: usize,
}

#[derive(Debug, Clone)]
struct AppGroup {
    group_name: String,
    windows: Vec<WindowInfo>,
}

#[derive(Debug, Clone)]
struct PreviewSnapshot {
    target_con_id: i64,
    original_workspace: String,
    switcher_con_id: Option<i64>,
    was_floating: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Refresh,
    SelectGroup(usize),
    SelectWindow(ZwlrForeignToplevelHandleV1),
    PreviewWindow(ZwlrForeignToplevelHandleV1),
    CancelPreview,
    ShowAllWindows,
    ChangeSortOrder(SortOrder),
    SearchChanged(String),
    StartRename(ObjectId, String),
    EditInputChanged(String),
    SaveRename(ObjectId),
    CancelRename,
    NewGroupInputChanged(String),
    CreateGroup,
    AssignWindowGroup(String, String),
    Event(iced::Event),
    KeyPressed(iced::keyboard::Key, iced::keyboard::Modifiers),
}

struct WindowSwitcher {
    all_windows: Vec<WindowInfo>,
    app_groups: Vec<AppGroup>,
    custom_groups: Vec<String>,
    pending_empty_groups: HashSet<String>,
    window_assignments: AssignmentMap,
    new_group_name: String,
    sort_order: SortOrder,
    error_message: Option<String>,
    loading: bool,
    selected_group_idx: Option<usize>,
    background_color: String,
    background_opacity: f32,
    text_color: String,
    text_size: u16,
    seat: Option<wl_seat::WlSeat>,
    connection: Option<Connection>,
    search_enabled: bool,
    search_query: String,
    editing_window_id: Option<ObjectId>,
    edit_input_value: String,
    focused_index: usize,
    active_preview: Option<PreviewSnapshot>,
}

impl WindowSwitcher {
    fn new(
        background_color: String,
        background_opacity: f32,
        text_color: String,
        text_size: u16,
        search_enabled: bool,
    ) -> Self {
        let initial_store = GROUP_STORE.lock().map(|s| s.clone()).unwrap_or_default();

        let mut switcher = Self {
            all_windows: Vec::new(),
            app_groups: Vec::new(),
            custom_groups: initial_store.custom_groups,
            pending_empty_groups: HashSet::new(),
            window_assignments: initial_store.assignments,
            new_group_name: String::new(),
            sort_order: SortOrder::default(),
            error_message: None,
            loading: true,
            selected_group_idx: None,
            background_color,
            background_opacity,
            text_color,
            text_size,
            seat: None,
            connection: None,
            search_enabled,
            search_query: String::new(),
            editing_window_id: None,
            edit_input_value: String::new(),
            focused_index: 0,
            active_preview: None,
        };
        switcher.load_windows();
        switcher
    }

    fn subscription(&self) -> iced::Subscription<Message> {
        iced::Subscription::batch(vec![
            iced::event::listen().map(Message::Event),
            iced::keyboard::on_key_press(|key, modifiers| Some(Message::KeyPressed(key, modifiers))),
        ])
    }

    fn truncate_label(s: &str, max_chars: usize) -> String {
        let count = s.chars().count();
        if count <= max_chars {
            s.to_string()
        } else {
            let truncated: String = s.chars().take(max_chars.saturating_sub(1)).collect();
            format!("{}…", truncated)
        }
    }

    fn escape_sway_arg(s: &str) -> String {
        s.replace('\\', "\\\\").replace('"', "\\\"")
    }

    fn run_swaymsg(args: &[&str]) -> Result<String, String> {
        let output = std::process::Command::new("swaymsg")
            .args(args)
            .output()
            .map_err(|e| format!("Failed to run swaymsg: {}", e))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            return Err(if stderr.is_empty() {
                format!("swaymsg exited with status {}", output.status)
            } else {
                stderr
            });
        }

        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }

    fn find_sway_window_and_switcher(
        node: &serde_json::Value,
        current_ws: Option<&str>,
        target_app_id: &str,
        target_title: &str,
        found_target: &mut Option<(i64, String, bool)>,
        found_switcher: &mut Option<i64>,
    ) {
        let node_type = node.get("type").and_then(|v| v.as_str()).unwrap_or("");
        let next_ws = if node_type == "workspace" {
            node.get("name").and_then(|v| v.as_str())
        } else {
            current_ws
        };

        let con_id = node.get("id").and_then(|v| v.as_i64());
        let app_id = node.get("app_id").and_then(|v| v.as_str()).unwrap_or("");
        let name = node.get("name").and_then(|v| v.as_str()).unwrap_or("");
        let focused = node
            .get("focused")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);

        if focused && found_switcher.is_none() {
            *found_switcher = con_id;
        }

        if found_target.is_none()
            && matches!(node_type, "con" | "floating_con")
            && app_id == target_app_id
            && name == target_title
        {
            if let (Some(id), Some(ws)) = (con_id, next_ws) {
                let is_floating = node_type == "floating_con";
                *found_target = Some((id, ws.to_string(), is_floating));
            }
        }

        for key in ["nodes", "floating_nodes"] {
            if let Some(children) = node.get(key).and_then(|v| v.as_array()) {
                for child in children {
                    Self::find_sway_window_and_switcher(
                        child,
                        next_ws,
                        target_app_id,
                        target_title,
                        found_target,
                        found_switcher,
                    );
                }
            }
        }
    }

    fn restore_snapshot(preview: &PreviewSnapshot) -> Result<(), String> {
        let escaped_ws = Self::escape_sway_arg(&preview.original_workspace);
        let floating_cmd = if preview.was_floating {
            "floating enable"
        } else {
            "floating disable"
        };
        let restore_cmd = format!(
            "[con_id={}] move container to workspace \"{}\", {}",
            preview.target_con_id, escaped_ws, floating_cmd
        );
        Self::run_swaymsg(&[&restore_cmd]).map(|_| ())
    }

    fn start_preview(&mut self, handle: &ZwlrForeignToplevelHandleV1) {
        let Some(win) = self
            .all_windows
            .iter()
            .find(|w| w.handle.id() == handle.id())
        else {
            return;
        };

        let tree_json = match Self::run_swaymsg(&["-t", "get_tree"]) {
            Ok(raw) => raw,
            Err(err) => {
                self.error_message = Some(err);
                return;
            }
        };

        let root: serde_json::Value = match serde_json::from_str(&tree_json) {
            Ok(val) => val,
            Err(err) => {
                self.error_message = Some(format!("Failed to parse Sway tree: {}", err));
                return;
            }
        };

        let mut found_target = None;
        let mut found_switcher = None;
        Self::find_sway_window_and_switcher(
            &root,
            None,
            &win.app_id,
            &win.title,
            &mut found_target,
            &mut found_switcher,
        );

        let Some((target_con_id, original_workspace, was_floating)) = found_target else {
            self.error_message = Some(format!("Could not locate '{}' in Sway tree", win.title));
            return;
        };

        if let Some(prev) = self.active_preview.take() {
            if prev.target_con_id != target_con_id {
                let _ = Self::restore_snapshot(&prev);
            }
        }

        let move_cmd = format!(
            "[con_id={}] move container to workspace current, floating enable",
            target_con_id
        );
        if let Err(err) = Self::run_swaymsg(&[&move_cmd]) {
            self.error_message = Some(err);
            return;
        }

        if let Some(sw_id) = found_switcher {
            let _ = Self::run_swaymsg(&[&format!("[con_id={}] focus", sw_id)]);
        }

        self.error_message = None;
        self.active_preview = Some(PreviewSnapshot {
            target_con_id,
            original_workspace,
            switcher_con_id: found_switcher,
            was_floating,
        });
    }

    fn cancel_preview(&mut self) {
        let Some(preview) = self.active_preview.take() else {
            return;
        };

        if let Err(err) = Self::restore_snapshot(&preview) {
            self.error_message = Some(err);
        } else {
            self.error_message = None;
        }

        if let Some(sw_id) = preview.switcher_con_id {
            let _ = Self::run_swaymsg(&[&format!("[con_id={}] focus", sw_id)]);
        }
    }

    fn persist_group_store(&self) {
        if let Ok(mut store) = GROUP_STORE.lock() {
            store.custom_groups = self.custom_groups.clone();
            store.assignments = self.window_assignments.clone();
            save_disk_groups(&store);
        }
    }

    fn group_for_window(&self, window: &WindowInfo) -> String {
        let key = format!("{:?}", window.handle.id());
        self.window_assignments
            .get(&key)
            .filter(|g| self.custom_groups.contains(g))
            .cloned()
            .unwrap_or_else(|| window.app_id.clone())
    }

    fn group_options_for_window(&self, window: &WindowInfo) -> Vec<String> {
        let default_label = format!("Default ({})", Self::truncate_label(&window.app_id, 20));
        let mut options = vec![default_label];
        for g in &self.custom_groups {
            if !options.contains(g) {
                options.push(g.clone());
            }
        }
        options
    }

    fn current_group_option_for_window(&self, window: &WindowInfo) -> String {
        let key = format!("{:?}", window.handle.id());
        if let Some(assigned) = self.window_assignments.get(&key) {
            if self.custom_groups.contains(assigned) {
                return assigned.clone();
            }
        }
        format!("Default ({})", Self::truncate_label(&window.app_id, 20))
    }

    fn load_windows(&mut self) {
        self.loading = true;
        self.error_message = None;
        self.selected_group_idx = None;
        self.search_query.clear();
        self.editing_window_id = None;
        self.edit_input_value.clear();
        self.focused_index = 0;

        let connection = match Connection::connect_to_env() {
            Ok(conn) => conn,
            Err(e) => {
                self.error_message = Some(format!("Failed to connect to Wayland: {}", e));
                self.loading = false;
                return;
            }
        };

        let mut event_queue = connection.new_event_queue();
        let qh = event_queue.handle();
        let display = connection.display();

        let mut state = WaylandState::default();

        display.get_registry(&qh, ());

        if let Err(e) = event_queue.roundtrip(&mut state) {
            self.error_message = Some(format!("Wayland roundtrip failed: {}", e));
            self.loading = false;
            return;
        }

        if let Err(e) = event_queue.roundtrip(&mut state) {
            self.error_message = Some(format!("Wayland window list roundtrip failed: {}", e));
            self.loading = false;
            return;
        }

        self.seat = state.seat;
        self.all_windows = state
            .windows
            .into_iter()
            .enumerate()
            .map(|(idx, w)| WindowInfo {
                app_id: w.app_id,
                title: w.title,
                handle: w.handle,
                index: idx,
            })
            .collect();

        let active_keys: HashSet<String> = self
            .all_windows
            .iter()
            .map(|w| format!("{:?}", w.handle.id()))
            .collect();
        self.window_assignments.retain(|k, _| active_keys.contains(k));
        self.persist_group_store();

        self.rebuild_groups();
        self.connection = Some(connection);
        self.loading = false;
    }

    fn rebuild_groups(&mut self) {
        let mut grouped: HashMap<String, Vec<WindowInfo>> = HashMap::new();

        for custom_group in &self.custom_groups {
            grouped.entry(custom_group.clone()).or_default();
        }
        for pending in &self.pending_empty_groups {
            grouped.entry(pending.clone()).or_default();
        }

        for window in &self.all_windows {
            let target_group = self.group_for_window(window);
            grouped
                .entry(target_group)
                .or_default()
                .push(window.clone());
        }

        for (group_name, wins) in &grouped {
            if !wins.is_empty() {
                self.pending_empty_groups.remove(group_name);
            }
        }

        let keep_empty = |name: &String| self.pending_empty_groups.contains(name);

        let before_len = self.custom_groups.len();
        self.custom_groups.retain(|group_name| {
            let count = grouped.get(group_name).map(|w| w.len()).unwrap_or(0);
            count > 0 || keep_empty(group_name)
        });
        if self.custom_groups.len() != before_len {
            self.persist_group_store();
        }

        self.app_groups = grouped
            .into_iter()
            .filter(|(group_name, windows)| !windows.is_empty() || keep_empty(group_name))
            .map(|(group_name, windows)| AppGroup {
                group_name,
                windows,
            })
            .collect();

        self.sort_app_groups();

        if let Some(selected_idx) = self.selected_group_idx {
            if selected_idx >= self.app_groups.len() {
                self.selected_group_idx = None;
            }
        }
    }

    fn sort_app_groups(&mut self) {
        let custom_titles = CUSTOM_TITLES.lock().ok();

        match self.sort_order {
            SortOrder::Alphabetical => {
                self.app_groups
                    .sort_by(|a, b| a.group_name.cmp(&b.group_name));
                for group in &mut self.app_groups {
                    group.windows.sort_by(|a, b| {
                        let title_a = custom_titles
                            .as_ref()
                            .and_then(|m| m.get(&format!("{:?}", a.handle.id())).cloned())
                            .unwrap_or_else(|| a.title.clone());
                        let title_b = custom_titles
                            .as_ref()
                            .and_then(|m| m.get(&format!("{:?}", b.handle.id())).cloned())
                            .unwrap_or_else(|| b.title.clone());
                        title_a.cmp(&title_b)
                    });
                }
            }
            SortOrder::NewestFirst => {
                self.app_groups.sort_by(|a, b| {
                    let max_a = a.windows.iter().map(|w| w.index).max().unwrap_or(0);
                    let max_b = b.windows.iter().map(|w| w.index).max().unwrap_or(0);
                    max_b
                        .cmp(&max_a)
                        .then_with(|| a.group_name.cmp(&b.group_name))
                });
                for group in &mut self.app_groups {
                    group.windows.sort_by(|a, b| b.index.cmp(&a.index));
                }
            }
            SortOrder::OldestFirst => {
                self.app_groups.sort_by(|a, b| {
                    let min_a = a.windows.iter().map(|w| w.index).min().unwrap_or(usize::MAX);
                    let min_b = b.windows.iter().map(|w| w.index).min().unwrap_or(usize::MAX);
                    min_a
                        .cmp(&min_b)
                        .then_with(|| a.group_name.cmp(&b.group_name))
                });
                for group in &mut self.app_groups {
                    group.windows.sort_by(|a, b| a.index.cmp(&b.index));
                }
            }
        }
    }

    fn focus_window(&self, window: &WindowInfo) {
        if let Some(seat) = &self.seat {
            window.handle.unset_minimized();
            window.handle.activate(seat);
            if let Some(conn) = &self.connection {
                let _ = conn.flush();
            }
        } else {
            eprintln!("Cannot focus window: Wayland seat unavailable.");
        }
    }

    fn close_window_task() -> Task<Message> {
        iced::window::get_latest().and_then(|id| iced::window::close(id))
    }

    fn visible_windows(&self, custom_titles: &TitleMap) -> Vec<WindowInfo> {
        let query = self.search_query.to_lowercase();

        let source_windows: Vec<WindowInfo> = match self.selected_group_idx {
            Some(idx) => self
                .app_groups
                .get(idx)
                .map(|g| g.windows.clone())
                .unwrap_or_default(),
            None => self.app_groups.iter().flat_map(|g| g.windows.clone()).collect(),
        };

        source_windows
            .into_iter()
            .filter(|w| {
                if query.is_empty() {
                    return true;
                }
                let key = format!("{:?}", w.handle.id());
                let title = custom_titles
                    .get(&key)
                    .cloned()
                    .unwrap_or_else(|| w.title.clone());
                let group_name = self.group_for_window(w);
                title.to_lowercase().contains(&query)
                    || w.app_id.to_lowercase().contains(&query)
                    || group_name.to_lowercase().contains(&query)
            })
            .collect()
    }

    fn handle_enter_press(&mut self) -> Task<Message> {
        let handle = {
            let custom_titles = CUSTOM_TITLES.lock().unwrap();
            let windows = self.visible_windows(&custom_titles);
            windows.get(self.focused_index).map(|w| w.handle.clone())
        };
        if let Some(h) = handle {
            return self.update(Message::SelectWindow(h));
        }
        Task::none()
    }

    fn handle_tab_press(&mut self) -> Task<Message> {
        let rename_target = {
            let custom_titles = CUSTOM_TITLES.lock().unwrap();
            let windows = self.visible_windows(&custom_titles);
            windows.get(self.focused_index).map(|win| {
                let handle_id = win.handle.id();
                let key = format!("{:?}", handle_id);
                let title = custom_titles
                    .get(&key)
                    .cloned()
                    .unwrap_or_else(|| win.title.clone());
                (handle_id, title)
            })
        };
        if let Some((handle_id, title)) = rename_target {
            return self.update(Message::StartRename(handle_id, title));
        }
        Task::none()
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Event(iced::Event::Window(iced::window::Event::Unfocused)) => {
                if self.active_preview.is_none() {
                    Self::close_window_task()
                } else {
                    Task::none()
                }
            }
            Message::Event(_) => Task::none(),
            Message::KeyPressed(key, _modifiers) => {
                if self.editing_window_id.is_some() {
                    return Task::none();
                }

                use iced::keyboard::key::Key;

                match key {
                    Key::Named(iced::keyboard::key::Named::ArrowDown) => {
                        let max_items = {
                            let custom_titles = CUSTOM_TITLES.lock().unwrap();
                            self.visible_windows(&custom_titles).len()
                        };
                        if max_items > 0 {
                            self.focused_index = (self.focused_index + 1).min(max_items - 1);
                        }
                        Task::none()
                    }
                    Key::Named(iced::keyboard::key::Named::ArrowUp) => {
                        self.focused_index = self.focused_index.saturating_sub(1);
                        Task::none()
                    }
                    Key::Named(iced::keyboard::key::Named::Enter) => self.handle_enter_press(),
                    Key::Named(iced::keyboard::key::Named::Tab) => self.handle_tab_press(),
                    Key::Named(iced::keyboard::key::Named::Escape) => {
                        if self.active_preview.is_some() {
                            self.cancel_preview();
                        }
                        Task::none()
                    }
                    _ => Task::none(),
                }
            }
            Message::Refresh => {
                self.load_windows();
                Task::none()
            }
            Message::SelectGroup(group_idx) => {
                if self.selected_group_idx == Some(group_idx) {
                    self.selected_group_idx = None;
                } else if group_idx < self.app_groups.len() {
                    self.selected_group_idx = Some(group_idx);
                }
                self.focused_index = 0;
                Task::none()
            }
            Message::ShowAllWindows => {
                self.selected_group_idx = None;
                self.focused_index = 0;
                Task::none()
            }
            Message::PreviewWindow(handle) => {
                self.start_preview(&handle);
                Task::none()
            }
            Message::CancelPreview => {
                self.cancel_preview();
                Task::none()
            }
            Message::SelectWindow(handle) => {
                if let Some(window) = self
                    .all_windows
                    .iter()
                    .find(|w| w.handle.id() == handle.id())
                {
                    if let Some(preview) = self.active_preview.take() {
                        if !preview.was_floating {
                            let _ = Self::run_swaymsg(&[&format!(
                                "[con_id={}] floating disable",
                                preview.target_con_id
                            )]);
                        }
                    }
                    self.focus_window(window);
                    return Self::close_window_task();
                }
                Task::none()
            }
            Message::ChangeSortOrder(order) => {
                self.sort_order = order;
                self.sort_app_groups();
                self.focused_index = 0;
                Task::none()
            }
            Message::SearchChanged(query) => {
                self.search_query = query;
                self.focused_index = 0;
                Task::none()
            }
            Message::StartRename(id, current_title) => {
                self.editing_window_id = Some(id);
                self.edit_input_value = current_title;
                Task::none()
            }
            Message::EditInputChanged(val) => {
                self.edit_input_value = val;
                Task::none()
            }
            Message::SaveRename(id) => {
                if !self.edit_input_value.trim().is_empty() {
                    let key = format!("{:?}", id);
                    if let Ok(mut titles) = CUSTOM_TITLES.lock() {
                        titles.insert(key, self.edit_input_value.clone());
                        save_disk_titles(&titles);
                    }
                }
                self.editing_window_id = None;
                self.edit_input_value.clear();
                if self.sort_order == SortOrder::Alphabetical {
                    self.sort_app_groups();
                }
                Task::none()
            }
            Message::CancelRename => {
                self.editing_window_id = None;
                self.edit_input_value.clear();
                Task::none()
            }
            Message::NewGroupInputChanged(name) => {
                self.new_group_name = name;
                Task::none()
            }
            Message::CreateGroup => {
                let name = self.new_group_name.trim().to_string();
                if !name.is_empty() && !self.custom_groups.contains(&name) {
                    self.custom_groups.push(name.clone());
                    self.pending_empty_groups.insert(name);
                    self.persist_group_store();
                    self.rebuild_groups();
                    self.selected_group_idx = None;
                    self.focused_index = 0;
                }
                self.new_group_name.clear();
                Task::none()
            }
            Message::AssignWindowGroup(window_key, selected_option) => {
                if selected_option.starts_with("Default (") {
                    self.window_assignments.remove(&window_key);
                } else {
                    if !self.custom_groups.contains(&selected_option) {
                        self.custom_groups.push(selected_option.clone());
                    }
                    self.pending_empty_groups.remove(&selected_option);
                    self.window_assignments.insert(window_key, selected_option);
                }
                self.persist_group_store();
                self.rebuild_groups();
                self.selected_group_idx = None;
                self.focused_index = 0;
                Task::none()
            }
        }
    }

    fn render_group_picker<'a>(&self, window: &WindowInfo) -> Element<'a, Message> {
        let handle_key = format!("{:?}", window.handle.id());
        let options = self.group_options_for_window(window);
        let current = self.current_group_option_for_window(window);

        pick_list(options, Some(current), move |selected| {
            Message::AssignWindowGroup(handle_key.clone(), selected)
        })
        .text_size(self.text_size)
        .padding(6)
        .into()
    }

    fn view(&self) -> Element<Message> {
        let mut content = Column::new().spacing(10).padding(16).width(Length::Fill);
        let text_color = Color::parse(&self.text_color).unwrap_or(Color::from_rgb(0.0, 0.0, 0.0));

        let custom_titles = CUSTOM_TITLES.lock().unwrap();

        if self.search_enabled {
            let search_input = text_input("Type to search windows or groups...", &self.search_query)
                .on_input(Message::SearchChanged)
                .padding(8)
                .size(self.text_size)
                .width(Length::Fill);

            let sort_dropdown = pick_list(
                &[
                    SortOrder::NewestFirst,
                    SortOrder::OldestFirst,
                    SortOrder::Alphabetical,
                ][..],
                Some(self.sort_order.clone()),
                Message::ChangeSortOrder,
            )
            .text_size(self.text_size)
            .padding(8);

            let search_and_sort_row = Row::new()
                .spacing(10)
                .align_y(iced::Alignment::Center)
                .width(Length::Fill)
                .push(search_input)
                .push(sort_dropdown);

            content = content.push(search_and_sort_row);
        }

        let new_group_input = text_input("New custom group name...", &self.new_group_name)
            .on_input(Message::NewGroupInputChanged)
            .on_submit(Message::CreateGroup)
            .padding(8)
            .size(self.text_size)
            .width(Length::Fill);

        let add_group_btn = button(text("Add Group").color(text_color).size(self.text_size))
            .on_press(Message::CreateGroup)
            .width(Length::Shrink);

        let create_group_row = Row::new()
            .spacing(10)
            .align_y(iced::Alignment::Center)
            .width(Length::Fill)
            .push(new_group_input)
            .push(add_group_btn);

        content = content.push(create_group_row);

        let mut action_row = Row::new().spacing(10).align_y(iced::Alignment::Center);
        if self.selected_group_idx.is_some() {
            action_row = action_row.push(
                button(text("All Windows").color(text_color).size(self.text_size))
                    .on_press(Message::ShowAllWindows)
                    .width(Length::Shrink),
            );
        }
        action_row = action_row.push(
            button(text("Refresh").color(text_color).size(self.text_size))
                .on_press(Message::Refresh)
                .width(Length::Shrink),
        );
        if self.active_preview.is_some() {
            action_row = action_row.push(
                button(
                    text("Cancel Preview")
                        .color(text_color)
                        .size(self.text_size),
                )
                .on_press(Message::CancelPreview)
                .width(Length::Shrink),
            );
        }

        content = content.push(action_row);

        let sort_text = match self.sort_order {
            SortOrder::Alphabetical => "Alphabetical",
            SortOrder::NewestFirst => "Most Recently Opened First",
            SortOrder::OldestFirst => "Oldest Opened First",
        };
        content = content.push(
            text(format!(
                "Sort: {} | Groups: {} | Windows: {} | Opacity: {:.1}",
                sort_text,
                self.app_groups.len(),
                self.all_windows.len(),
                self.background_opacity
            ))
            .color(text_color)
            .size(self.text_size),
        );

        if let Some(error) = &self.error_message {
            content = content.push(
                text(format!("Error: {}", error))
                    .color(text_color)
                    .size(self.text_size),
            );
        }

        if self.loading {
            content = content.push(
                text("Loading windows...")
                    .color(text_color)
                    .size(self.text_size),
            );
            return content.into();
        }

        let mut groups_col = Column::new().spacing(6).width(Length::Fill);
        for (idx, group) in self.app_groups.iter().enumerate() {
            let is_selected = self.selected_group_idx == Some(idx);
            let marker = if is_selected { "● " } else { "  " };
            let label = Self::truncate_label(
                &format!("{}{} ({})", marker, group.group_name, group.windows.len()),
                42,
            );
            let group_btn = button(text(label).color(text_color).size(self.text_size))
                .on_press(Message::SelectGroup(idx))
                .width(Length::Shrink);
            groups_col = groups_col.push(group_btn);
        }

        let groups_pane = Column::new()
            .spacing(6)
            .width(Length::Fill)
            .push(text("Groups").color(text_color).size(self.text_size))
            .push(
                scrollable(groups_col)
                    .direction(scrollable::Direction::Vertical(
                        scrollable::Scrollbar::default(),
                    ))
                    .width(Length::Fill)
                    .height(Length::Fixed(130.0)),
            );

        let visible_wins = self.visible_windows(&custom_titles);
        let mut windows_col = Column::new().spacing(8).width(Length::Fill);

        if visible_wins.is_empty() {
            windows_col = windows_col.push(
                text("No matching windows")
                    .color(text_color)
                    .size(self.text_size),
            );
        } else {
            for (item_idx, win) in visible_wins.iter().enumerate() {
                let handle_id = win.handle.id();
                let handle_key = format!("{:?}", handle_id);
                let current_title = custom_titles
                    .get(&handle_key)
                    .cloned()
                    .unwrap_or_else(|| win.title.clone());
                let is_focused = item_idx == self.focused_index;

                if self.editing_window_id == Some(handle_id.clone()) {
                    let input = text_input("New name...", &self.edit_input_value)
                        .on_input(Message::EditInputChanged)
                        .size(self.text_size)
                        .width(Length::Fill);
                    let save_btn = button(text("Save").size(self.text_size))
                        .on_press(Message::SaveRename(handle_id));
                    let cancel_btn = button(text("Cancel").size(self.text_size))
                        .on_press(Message::CancelRename);
                    let edit_row = Row::new()
                        .spacing(5)
                        .width(Length::Fill)
                        .push(input)
                        .push(save_btn)
                        .push(cancel_btn);
                    windows_col = windows_col.push(edit_row);
                } else {
                    let prefix = if is_focused { "▶ " } else { "  " };
                    let group_name = self.group_for_window(win);
                    let display_label = Self::truncate_label(
                        &format!("{}{}: {}", prefix, group_name, current_title),
                        34,
                    );

                    let window_btn = button(
                        text(display_label)
                            .color(text_color)
                            .size(self.text_size),
                    )
                    .width(Length::Fill)
                    .on_press(Message::SelectWindow(win.handle.clone()));

                    let preview_btn = button(
                        text("Preview")
                            .color(text_color)
                            .size(self.text_size),
                    )
                    .on_press(Message::PreviewWindow(win.handle.clone()))
                    .width(Length::Shrink);

                    let rename_btn = button(text("✏️").size(self.text_size))
                        .on_press(Message::StartRename(handle_id, current_title))
                        .width(Length::Shrink);

                    let group_picker = self.render_group_picker(win);

                    let item_row = Row::new()
                        .spacing(8)
                        .align_y(iced::Alignment::Center)
                        .width(Length::Fill)
                        .push(window_btn)
                        .push(preview_btn)
                        .push(rename_btn)
                        .push(group_picker);

                    windows_col = windows_col.push(item_row);
                }
            }
        }

        let windows_heading = match self.selected_group_idx {
            Some(idx) => self
                .app_groups
                .get(idx)
                .map(|g| format!("Windows — {}", Self::truncate_label(&g.group_name, 36)))
                .unwrap_or_else(|| "Windows".to_string()),
            None => "Windows (All)".to_string(),
        };

        let windows_pane = Column::new()
            .spacing(6)
            .width(Length::Fill)
            .push(text(windows_heading).color(text_color).size(self.text_size))
            .push(
                scrollable(windows_col)
                    .direction(scrollable::Direction::Vertical(
                        scrollable::Scrollbar::default(),
                    ))
                    .width(Length::Fill)
                    .height(Length::Fixed(220.0)),
            );

        content = content.push(groups_pane).push(windows_pane);

        content.into()
    }
}
