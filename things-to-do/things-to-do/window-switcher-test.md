Here are the complete updated files with:
* Multiple grouping strategies (GroupBy): Group by App ID, Title Prefix, or Custom Tag ([tag]), plus configurable default_group_by in config.toml.
* All groups displayed simultaneously: Every matching group and its windows are rendered together in the scrollable view, with keyboard navigation (ArrowUp/ArrowDown), Enter to switch, Tab to rename, and Escape to exit preview or clear search.
* Window preview shortcut (Alt+P or F2): Unminimizes and raises/activates the focused window while keeping window-switcher pinned (Level::AlwaysOnTop) and preventing Window::Unfocused from auto-closing the switcher during preview.

desktop/window-switcher/Cargo.toml:
```
[package]
name = "window-switcher"
version = "0.1.0"
edition = "2024"

[dependencies]
iced = "0.13.1"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
toml = "0.8"
dirs = "5.0"
wayland-client = "0.31"
wayland-protocols = { version = "0.32", features = ["client"] }
wayland-protocols-wlr = { version = "0.3", features = ["client"] }
```

desktop/window-switcher/config.toml:
```
[window]
width = 600.0
height = 500.0
resizable = true
decorations = true

[theme]
background_color = "#FFFFFF"
background_opacity = 0.8

[text]
color = "#000000"
size = 14

[search]
enabled = true

[grouping]
default_mode = "app_id"
```

desktop/window-switcher/src/config.rs:
```
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Deserialize, Serialize)]
pub struct Config {
    pub window: WindowConfig,
    pub theme: ThemeConfig,
    pub text: TextConfig,
    pub search: SearchConfig,
    #[serde(default)]
    pub grouping: GroupingConfig,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct WindowConfig {
    pub width: f32,
    pub height: f32,
    pub resizable: bool,
    pub decorations: bool,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ThemeConfig {
    pub background_color: String,
    pub background_opacity: f32,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TextConfig {
    pub color: String,
    pub size: u16,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct SearchConfig {
    pub enabled: bool,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct GroupingConfig {
    #[serde(default = "default_group_mode")]
    pub default_mode: String,
}

fn default_group_mode() -> String {
    "app_id".to_string()
}

impl Default for GroupingConfig {
    fn default() -> Self {
        Self {
            default_mode: default_group_mode(),
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            window: WindowConfig {
                width: 600.0,
                height: 500.0,
                resizable: true,
                decorations: true,
            },
            theme: ThemeConfig {
                background_color: "#FFFFFF".to_string(),
                background_opacity: 1.0,
            },
            text: TextConfig {
                color: "#000000".to_string(),
                size: 14,
            },
            search: SearchConfig {
                enabled: true,
            },
            grouping: GroupingConfig::default(),
        }
    }
}

impl Config {
    pub fn load() -> Self {
        let config_paths = Self::get_config_paths();

        for path in config_paths {
            if path.exists() {
                println!("Loading config from: {:?}", path);
                match fs::read_to_string(&path) {
                    Ok(content) => match toml::from_str::<Config>(&content) {
                        Ok(config) => {
                            println!("Config loaded successfully");
                            println!(
                                "Window size: {}x{}",
                                config.window.width, config.window.height
                            );
                            println!("Resizable: {}", config.window.resizable);
                            println!("Decorations: {}", config.window.decorations);
                            println!("Background color: {}", config.theme.background_color);
                            println!("Background opacity: {}", config.theme.background_opacity);
                            println!("Text color: {}", config.text.color);
                            println!("Text size: {}", config.text.size);
                            println!("Grouping mode: {}", config.grouping.default_mode);
                            return config;
                        }
                        Err(e) => {
                            eprintln!("Error parsing config at {:?}: {}", path, e);
                            eprintln!("Using default config instead");
                        }
                    },
                    Err(e) => {
                        eprintln!("Error reading config at {:?}: {}", path, e);
                    }
                }
            }
        }

        println!("No valid config found, using defaults");
        Config::default()
    }

    fn get_config_paths() -> Vec<PathBuf> {
        let mut paths = Vec::new();

        // 1. User config directory (Linux: ~/.config/window-switcher/config.toml)
        if let Some(config_dir) = dirs::config_dir() {
            paths.push(config_dir.join("window-switcher").join("config.toml"));
        }

        // 2. Current directory
        paths.push(PathBuf::from("config.toml"));

        // 3. Home directory fallback
        if let Some(home) = dirs::home_dir() {
            let fallback = home.join(".config").join("window-switcher").join("config.toml");
            if !paths.contains(&fallback) {
                paths.push(fallback);
            }
        }

        paths
    }
}
```

desktop/window-switcher/src/main.rs:
```
mod config;

use iced::widget::{button, container, pick_list, scrollable, text, text_input, Column, Row};
use iced::{Color, Element, Length, Task, Theme};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, LazyLock, Mutex};

use config::Config;

use wayland_client::protocol::{wl_registry, wl_seat};
use wayland_client::{
    backend::{ObjectData, ObjectId},
    Connection, Dispatch, Proxy, QueueHandle,
};
use wayland_protocols_wlr::foreign_toplevel::v1::client::{
    zwlr_foreign_toplevel_handle_v1::{self, ZwlrForeignToplevelHandleV1},
    zwlr_foreign_toplevel_manager_v1::{self, ZwlrForeignToplevelManagerV1},
};

fn get_cache_path() -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push("window-switcher-renames.json");
    path
}

type TitleMap = HashMap<String, String>;

fn load_disk_titles() -> TitleMap {
    let path = get_cache_path();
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
    let path = get_cache_path();
    if let Ok(content) = serde_json::to_string(map) {
        let _ = fs::write(path, content);
    }
}

static CUSTOM_TITLES: LazyLock<Mutex<TitleMap>> = LazyLock::new(|| Mutex::new(load_disk_titles()));

fn get_effective_title(handle: &ZwlrForeignToplevelHandleV1, raw_title: &str) -> String {
    let key = format!("{:?}", handle.id());
    if let Ok(titles) = CUSTOM_TITLES.lock() {
        if let Some(custom) = titles.get(&key) {
            return custom.clone();
        }
    }
    raw_title.to_string()
}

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
        qh.make_data::<ZwlrForeignToplevelHandleV1, Arc<Mutex<PendingWindow>>>(Arc::new(
            Mutex::new(PendingWindow::default()),
        ))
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
    let mut color =
        Color::parse(bg_hex).unwrap_or_else(|| Color::from_rgb(1.00, 1.00, 1.00));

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
    let resizable = config.window.resizable;
    let decorations = config.window.decorations;
    let bg_color = config.theme.background_color.clone();
    let bg_opacity = config.theme.background_opacity;
    let text_color = config.text.color.clone();
    let text_size = config.text.size;
    let search_enabled = config.search.enabled;
    let initial_group_by = GroupBy::from_config(&config.grouping.default_mode);

    let bg_color_for_theme = bg_color.clone();
    let bg_color_for_state = bg_color.clone();
    let text_color_for_state = text_color.clone();

    iced::application(
        "Window Switcher",
        WindowSwitcher::update,
        WindowSwitcher::view,
    )
    .subscription(WindowSwitcher::subscription)
    .window(iced::window::Settings {
        size: iced::Size::new(width, height),
        resizable,
        decorations,
        position: iced::window::Position::Centered,
        transparent: true,
        level: iced::window::Level::AlwaysOnTop,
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
                initial_group_by,
            ),
            Task::none(),
        )
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum SortOrder {
    #[default]
    Alphabetical,
    NewestFirst,
    OldestFirst,
}

impl std::fmt::Display for SortOrder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SortOrder::Alphabetical => write!(f, "Sort: Alphabetical"),
            SortOrder::NewestFirst => write!(f, "Sort: Newest First"),
            SortOrder::OldestFirst => write!(f, "Sort: Oldest First"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum GroupBy {
    #[default]
    AppId,
    TitlePrefix,
    CustomTag,
    AllSingleGroup,
}

impl GroupBy {
    fn from_config(s: &str) -> Self {
        match s.trim().to_lowercase().as_str() {
            "title_prefix" | "prefix" => Self::TitlePrefix,
            "custom_tag" | "tag" => Self::CustomTag,
            "all" | "single" | "none" => Self::AllSingleGroup,
            _ => Self::AppId,
        }
    }
}

impl std::fmt::Display for GroupBy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GroupBy::AppId => write!(f, "Group: App ID"),
            GroupBy::TitlePrefix => write!(f, "Group: Title Prefix"),
            GroupBy::CustomTag => write!(f, "Group: [Tag]"),
            GroupBy::AllSingleGroup => write!(f, "Group: All Windows"),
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
struct WindowGroup {
    name: String,
    windows: Vec<WindowInfo>,
}

#[derive(Debug, Clone)]
enum Message {
    Refresh,
    SelectWindowInGroup(usize, usize),
    PreviewWindowInGroup(usize, usize),
    StopPreview,
    ChangeSortOrder(SortOrder),
    ChangeGroupBy(GroupBy),
    SearchChanged(String),
    StartRename(ObjectId, String),
    EditInputChanged(String),
    SaveRename(ObjectId),
    CancelRename,
    Event(iced::Event),
    KeyPressed(iced::keyboard::Key, iced::keyboard::Modifiers),
}

struct WindowSwitcher {
    all_windows: Vec<WindowInfo>,
    groups: Vec<WindowGroup>,
    group_by: GroupBy,
    sort_order: SortOrder,
    error_message: Option<String>,
    loading: bool,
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
    preview_window: Option<WindowInfo>,
    ignore_next_unfocus: bool,
}

impl WindowSwitcher {
    fn new(
        background_color: String,
        background_opacity: f32,
        text_color: String,
        text_size: u16,
        search_enabled: bool,
        group_by: GroupBy,
    ) -> Self {
        let mut switcher = Self {
            all_windows: Vec::new(),
            groups: Vec::new(),
            group_by,
            sort_order: SortOrder::default(),
            error_message: None,
            loading: true,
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
            preview_window: None,
            ignore_next_unfocus: false,
        };
        switcher.load_windows();
        switcher
    }

    fn subscription(&self) -> iced::Subscription<Message> {
        iced::Subscription::batch(vec![
            iced::event::listen().map(Message::Event),
            iced::keyboard::on_key_press(|key, modifiers| {
                Some(Message::KeyPressed(key, modifiers))
            }),
        ])
    }

    fn load_windows(&mut self) {
        self.loading = true;
        self.error_message = None;
        self.search_query.clear();
        self.editing_window_id = None;
        self.edit_input_value.clear();
        self.focused_index = 0;
        self.preview_window = None;
        self.ignore_next_unfocus = false;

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

        self.regroup_and_sort();
        self.connection = Some(connection);
        self.loading = false;
    }

    fn group_key_for_window(&self, window: &WindowInfo) -> String {
        let effective_title = get_effective_title(&window.handle, &window.title);
        let fallback_app = if window.app_id.trim().is_empty() {
            "Unclassified".to_string()
        } else {
            window.app_id.clone()
        };

        match self.group_by {
            GroupBy::AppId => fallback_app,
            GroupBy::TitlePrefix => {
                if let Some((prefix, _)) = effective_title
                    .split_once(" - ")
                    .or_else(|| effective_title.split_once(':'))
                {
                    let trimmed = prefix.trim();
                    if !trimmed.is_empty() {
                        return trimmed.to_string();
                    }
                }
                fallback_app
            }
            GroupBy::CustomTag => {
                if let Some(rest) = effective_title.trim_start().strip_prefix('[') {
                    if let Some((tag, _)) = rest.split_once(']') {
                        let trimmed = tag.trim();
                        if !trimmed.is_empty() {
                            return format!("[{}]", trimmed);
                        }
                    }
                }
                "Untagged".to_string()
            }
            GroupBy::AllSingleGroup => "All Open Windows".to_string(),
        }
    }

    fn regroup_and_sort(&mut self) {
        let mut map: HashMap<String, Vec<WindowInfo>> = HashMap::new();

        for window in &self.all_windows {
            let key = self.group_key_for_window(window);
            map.entry(key).or_default().push(window.clone());
        }

        self.groups = map
            .into_iter()
            .map(|(name, windows)| WindowGroup { name, windows })
            .collect();

        self.sort_groups();
    }

    fn sort_groups(&mut self) {
        match self.sort_order {
            SortOrder::Alphabetical => {
                self.groups
                    .sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
                for group in &mut self.groups {
                    group.windows.sort_by(|a, b| {
                        let ta = get_effective_title(&a.handle, &a.title).to_lowercase();
                        let tb = get_effective_title(&b.handle, &b.title).to_lowercase();
                        ta.cmp(&tb)
                    });
                }
            }
            SortOrder::NewestFirst => {
                self.groups.sort_by(|a, b| {
                    let max_a = a.windows.iter().map(|w| w.index).max().unwrap_or(0);
                    let max_b = b.windows.iter().map(|w| w.index).max().unwrap_or(0);
                    max_b.cmp(&max_a)
                });
                for group in &mut self.groups {
                    group.windows.sort_by(|a, b| b.index.cmp(&a.index));
                }
            }
            SortOrder::OldestFirst => {
                self.groups.sort_by(|a, b| {
                    let min_a = a.windows.iter().map(|w| w.index).min().unwrap_or(0);
                    let min_b = b.windows.iter().map(|w| w.index).min().unwrap_or(0);
                    min_a.cmp(&min_b)
                });
                for group in &mut self.groups {
                    group.windows.sort_by(|a, b| a.index.cmp(&b.index));
                }
            }
        }
    }

    fn activate_wayland_window(&self, window: &WindowInfo) {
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
        iced::window::get_latest().and_then(iced::window::close)
    }

    fn keep_switcher_on_top_task() -> Task<Message> {
        iced::window::get_latest()
            .and_then(|id| iced::window::set_level(id, iced::window::Level::AlwaysOnTop))
    }

    fn window_matches_query(&self, group_name: &str, window: &WindowInfo) -> bool {
        let query = self.search_query.trim().to_lowercase();
        if query.is_empty() {
            return true;
        }
        let title = get_effective_title(&window.handle, &window.title).to_lowercase();
        group_name.to_lowercase().contains(&query)
            || window.app_id.to_lowercase().contains(&query)
            || title.contains(&query)
    }

    /// Returns all visible `(group_idx, win_idx)` pairs in the exact order they are rendered.
    fn visible_window_coords(&self) -> Vec<(usize, usize)> {
        let mut coords = Vec::new();
        for (group_idx, group) in self.groups.iter().enumerate() {
            for (win_idx, window) in group.windows.iter().enumerate() {
                if self.window_matches_query(&group.name, window) {
                    coords.push((group_idx, win_idx));
                }
            }
        }
        coords
    }

    fn preview_focused_window(&mut self) -> Task<Message> {
        let coords = self.visible_window_coords();
        if let Some(&(group_idx, win_idx)) = coords.get(self.focused_index) {
            return self.update(Message::PreviewWindowInGroup(group_idx, win_idx));
        }
        Task::none()
    }

    fn activate_focused_window(&mut self) -> Task<Message> {
        let coords = self.visible_window_coords();
        if let Some(&(group_idx, win_idx)) = coords.get(self.focused_index) {
            return self.update(Message::SelectWindowInGroup(group_idx, win_idx));
        }
        Task::none()
    }

    fn rename_focused_window(&mut self) -> Task<Message> {
        let coords = self.visible_window_coords();
        if let Some(&(group_idx, win_idx)) = coords.get(self.focused_index) {
            if let Some(window) = self
                .groups
                .get(group_idx)
                .and_then(|g| g.windows.get(win_idx))
            {
                let handle_id = window.handle.id();
                let current_title = get_effective_title(&window.handle, &window.title);
                return self.update(Message::StartRename(handle_id, current_title));
            }
        }
        Task::none()
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Event(iced::Event::Window(iced::window::Event::Unfocused)) => {
                // Do not close the switcher while previewing a target window on top
                if self.preview_window.is_some() || self.ignore_next_unfocus {
                    self.ignore_next_unfocus = false;
                    return Self::keep_switcher_on_top_task();
                }
                Self::close_window_task()
            }
            Message::Event(_) => Task::none(),
            Message::KeyPressed(key, modifiers) => {
                use iced::keyboard::key::{Key, Named};

                if self.editing_window_id.is_some() {
                    if matches!(key, Key::Named(Named::Escape)) {
                        return self.update(Message::CancelRename);
                    }
                    return Task::none();
                }

                // Keyboard shortcut for live window preview: Alt+P or F2
                let is_preview_shortcut = matches!(key, Key::Named(Named::F2))
                    || (modifiers.alt()
                        && matches!(&key, Key::Character(c) if c.eq_ignore_ascii_case("p")));

                if is_preview_shortcut {
                    return self.preview_focused_window();
                }

                match key {
                    Key::Named(Named::ArrowDown) => {
                        let max_items = self.visible_window_coords().len();
                        if max_items > 0 {
                            self.focused_index = (self.focused_index + 1).min(max_items - 1);
                            // If already in preview mode, live-preview the newly highlighted window
                            if self.preview_window.is_some() {
                                return self.preview_focused_window();
                            }
                        }
                        Task::none()
                    }
                    Key::Named(Named::ArrowUp) => {
                        self.focused_index = self.focused_index.saturating_sub(1);
                        if self.preview_window.is_some() {
                            return self.preview_focused_window();
                        }
                        Task::none()
                    }
                    Key::Named(Named::Enter) => self.activate_focused_window(),
                    Key::Named(Named::Tab) => self.rename_focused_window(),
                    Key::Named(Named::Escape) => {
                        if self.preview_window.is_some() {
                            self.update(Message::StopPreview)
                        } else if !self.search_query.is_empty() {
                            self.search_query.clear();
                            self.focused_index = 0;
                            Task::none()
                        } else {
                            Self::close_window_task()
                        }
                    }
                    _ => Task::none(),
                }
            }
            Message::Refresh => {
                self.load_windows();
                Task::none()
            }
            Message::SelectWindowInGroup(group_idx, window_idx) => {
                if let Some(window) = self
                    .groups
                    .get(group_idx)
                    .and_then(|g| g.windows.get(window_idx))
                    .cloned()
                {
                    self.preview_window = None;
                    self.ignore_next_unfocus = false;
                    self.activate_wayland_window(&window);
                    return Self::close_window_task();
                }
                Task::none()
            }
            Message::PreviewWindowInGroup(group_idx, window_idx) => {
                if let Some(window) = self
                    .groups
                    .get(group_idx)
                    .and_then(|g| g.windows.get(window_idx))
                    .cloned()
                {
                    // Toggle off if pressing preview on the same window again
                    if let Some(current_preview) = &self.preview_window {
                        if current_preview.handle.id() == window.handle.id() {
                            return self.update(Message::StopPreview);
                        }
                    }

                    self.ignore_next_unfocus = true;
                    self.preview_window = Some(window.clone());
                    self.activate_wayland_window(&window);
                    return Self::keep_switcher_on_top_task();
                }
                Task::none()
            }
            Message::StopPreview => {
                self.preview_window = None;
                self.ignore_next_unfocus = false;
                Task::batch(vec![
                    Self::keep_switcher_on_top_task(),
                    iced::window::get_latest().and_then(iced::window::gain_focus),
                ])
            }
            Message::ChangeSortOrder(order) => {
                self.sort_order = order;
                self.sort_groups();
                self.focused_index = 0;
                Task::none()
            }
            Message::ChangeGroupBy(group_by) => {
                self.group_by = group_by;
                self.regroup_and_sort();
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
                    // Re-group in case grouping depends on title prefix or [tag]
                    self.regroup_and_sort();
                }
                self.editing_window_id = None;
                self.edit_input_value.clear();
                Task::none()
            }
            Message::CancelRename => {
                self.editing_window_id = None;
                self.edit_input_value.clear();
                Task::none()
            }
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let mut content = Column::new().spacing(10).padding(20).width(Length::Fill);
        let text_color = Color::parse(&self.text_color).unwrap_or(Color::from_rgb(0.0, 0.0, 0.0));

        // Top controls: Search, GroupBy selector, SortOrder selector
        let mut controls_row = Row::new().spacing(10).align_y(iced::Alignment::Center);

        if self.search_enabled {
            let search_input = text_input("Type to search windows...", &self.search_query)
                .on_input(Message::SearchChanged)
                .padding(10)
                .size(self.text_size)
                .width(Length::Fill);
            controls_row = controls_row.push(search_input);
        }

        let group_dropdown = pick_list(
            &[
                GroupBy::AppId,
                GroupBy::TitlePrefix,
                GroupBy::CustomTag,
                GroupBy::AllSingleGroup,
            ][..],
            Some(self.group_by),
            Message::ChangeGroupBy,
        )
        .text_size(self.text_size)
        .padding(10);

        let sort_dropdown = pick_list(
            &[
                SortOrder::Alphabetical,
                SortOrder::NewestFirst,
                SortOrder::OldestFirst,
            ][..],
            Some(self.sort_order),
            Message::ChangeSortOrder,
        )
        .text_size(self.text_size)
        .padding(10);

        controls_row = controls_row.push(group_dropdown).push(sort_dropdown);
        content = content.push(controls_row);

        // Action row & status bar
        let action_row = Row::new()
            .spacing(10)
            .align_y(iced::Alignment::Center)
            .push(button(text("Refresh").color(text_color)).on_press(Message::Refresh))
            .push(
                text(format!(
                    "Groups: {} | Windows: {} | Shortcuts: Enter=Switch, Alt+P/F2=Preview, Tab=Rename",
                    self.groups.len(),
                    self.all_windows.len(),
                ))
                .color(text_color)
                .size(self.text_size.saturating_sub(2).max(10)),
            );

        content = content.push(action_row);

        // Active preview banner
        if let Some(preview) = &self.preview_window {
            let preview_title = get_effective_title(&preview.handle, &preview.title);
            let banner = container(
                Row::new()
                    .spacing(10)
                    .align_y(iced::Alignment::Center)
                    .push(
                        text(format!(
                            "Previewing (Always On Top): [{}] {}",
                            preview.app_id, preview_title
                        ))
                        .color(text_color)
                        .size(self.text_size)
                        .width(Length::Fill),
                    )
                    .push(
                        button(text("End Preview (Esc)").size(self.text_size))
                            .on_press(Message::StopPreview),
                    ),
            )
            .padding(8);

            content = content.push(banner);
        }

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
        } else if self.groups.is_empty() {
            content = content.push(
                text("No windows found")
                    .color(text_color)
                    .size(self.text_size),
            );
        } else {
            let mut all_groups_column = Column::new().spacing(16).width(Length::Fill);
            let mut flat_item_idx = 0;

            for (group_idx, group) in self.groups.iter().enumerate() {
                let matching_windows: Vec<(usize, &WindowInfo)> = group
                    .windows
                    .iter()
                    .enumerate()
                    .filter(|(_, w)| self.window_matches_query(&group.name, w))
                    .collect();

                if matching_windows.is_empty() {
                    continue;
                }

                let mut group_section = Column::new().spacing(6).width(Length::Fill);

                // Group Header
                group_section = group_section.push(
                    text(format!("{} ({})", group.name, matching_windows.len()))
                        .color(text_color)
                        .size(self.text_size + 2),
                );

                // Every window inside this group
                for (win_idx, window) in matching_windows {
                    let handle_id = window.handle.id();
                    let current_title = get_effective_title(&window.handle, &window.title);
                    let is_focused = flat_item_idx == self.focused_index;
                    let is_previewed = self
                        .preview_window
                        .as_ref()
                        .is_some_and(|p| p.handle.id() == handle_id);

                    if self.editing_window_id == Some(handle_id.clone()) {
                        let input = text_input("New name...", &self.edit_input_value)
                            .on_input(Message::EditInputChanged)
                            .on_submit(Message::SaveRename(handle_id.clone()))
                            .size(self.text_size)
                            .width(Length::Fill);
                        let save_btn = button(text("Save").size(self.text_size))
                            .on_press(Message::SaveRename(handle_id));
                        let cancel_btn = button(text("Cancel").size(self.text_size))
                            .on_press(Message::CancelRename);
                        let edit_row = Row::new()
                            .spacing(6)
                            .align_y(iced::Alignment::Center)
                            .push(input)
                            .push(save_btn)
                            .push(cancel_btn);
                        group_section = group_section.push(edit_row);
                    } else {
                        let prefix = match (is_focused, is_previewed) {
                            (true, true) => "▶ 👁 ",
                            (true, false) => "▶ ",
                            (false, true) => "  👁 ",
                            (false, false) => "  ",
                        };

                        let label = if self.group_by == GroupBy::AppId {
                            format!("{}{}", prefix, current_title)
                        } else {
                            format!("{}{} ({})", prefix, current_title, window.app_id)
                        };

                        let window_btn = button(
                            text(label)
                                .color(text_color)
                                .size(self.text_size),
                        )
                        .width(Length::Fill)
                        .on_press(Message::SelectWindowInGroup(group_idx, win_idx));

                        let preview_btn = button(text("👁").size(self.text_size))
                            .on_press(Message::PreviewWindowInGroup(group_idx, win_idx));

                        let rename_btn = button(text("✏️").size(self.text_size))
                            .on_press(Message::StartRename(handle_id, current_title));

                        let item_row = Row::new()
                            .spacing(6)
                            .align_y(iced::Alignment::Center)
                            .push(window_btn)
                            .push(preview_btn)
                            .push(rename_btn);

                        group_section = group_section.push(item_row);
                    }

                    flat_item_idx += 1;
                }

                all_groups_column = all_groups_column.push(group_section);
            }

            let scrollable_content = scrollable(all_groups_column)
                .direction(scrollable::Direction::Both {
                    vertical: scrollable::Scrollbar::default(),
                    horizontal: scrollable::Scrollbar::default(),
                })
                .width(Length::Fill)
                .height(Length::Fill);

            content = content.push(scrollable_content);
        }

        content.into()
    }
}
```