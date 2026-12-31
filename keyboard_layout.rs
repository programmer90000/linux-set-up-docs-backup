use super::Ctx;
use gtk4::{self as gtk, gio, glib, prelude::*};
use std::ffi::OsStr;

// Print the layout once, then again after every input event.
// An empty line means every keyboard is on English (UK).
const SCRIPT: &str = r##"
show() {
    swaymsg -t get_inputs -r | jq -r '[.[] | select(.type == "keyboard") | .xkb_active_layout_name | select(. != null and . != "English (UK)")][0] // ""'
}
show
swaymsg -t subscribe -m '["input"]' | while read -r _; do show; done
"##;

pub fn build(_ctx: &Ctx) -> gtk::Widget {
    let label = gtk::Label::new(None);
    label.set_visible(false);

    let argv = [OsStr::new("sh"), OsStr::new("-c"), OsStr::new(SCRIPT)];
    match gio::Subprocess::newv(&argv, gio::SubprocessFlags::STDOUT_PIPE) {
        Ok(process) => {
            let stdout = process.stdout_pipe().expect("stdout was piped");
            let lines = gio::DataInputStream::new(&stdout);
            let label = label.clone();

            glib::spawn_future_local(async move {
                // Keep the process handle alive while reading
                let _process = process;

                while let Ok(Some(layout)) =
                    lines.read_line_utf8_future(glib::Priority::DEFAULT).await
                {
                    label.set_text(&format!("⌨ {layout}"));
                    label.set_visible(!layout.is_empty());
                }
            });
        }
        Err(err) => eprintln!("keyboard_layout: {err}"),
    }

    label.upcast()
}
