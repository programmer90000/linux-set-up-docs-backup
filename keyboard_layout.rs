use super::{command::{build as cmd, Defaults}, Ctx};
use gtk4 as gtk;

const LAYOUT_STREAM_CMD: &str = r##"swaymsg -t get_inputs -r | jq --unbuffered -r '[.[] | select(.type=="keyboard" and .xkb_active_layout_name != null)][0].xkb_active_layout_name // empty'; swaymsg -m -r -t subscribe '["input"]' | jq --unbuffered -r 'select((.change == "xkb_keymap" or .change == "xkb_layout") and .input.type == "keyboard") | .input.xkb_active_layout_name // empty'"##;

pub fn build(ctx: &Ctx) -> gtk::Widget {
    cmd(ctx, Defaults {
        kind: "keyboard_layout",
        icon: "⌨",
        format: "{icon} {text}",
        command: Some(LAYOUT_STREAM_CMD),
        ..Default::default()
    })
}
