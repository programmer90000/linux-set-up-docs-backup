use super::{command::{build as cmd, Defaults}, Ctx};
use gtk4 as gtk;

pub fn build(ctx: &Ctx) -> gtk::Widget {
    cmd(ctx, Defaults {
        kind: "keyboard_layout",
        icon: "⌨",
        format: "{icon} {text}",
        command: Some(
            r##"swaymsg -m -r -t subscribe '["input"]' | jq --unbuffered -r 'select((.change == "xkb_keymap" or .change == "xkb_layout") and .input.type == "keyboard") | .input.xkb_active_layout_name // empty'"##,
        ),
        ..Default::default()
    })
}
