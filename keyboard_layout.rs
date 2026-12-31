use super::{command::{build as cmd, Defaults}, Ctx};
use gtk4 as gtk;

pub fn build(ctx: &Ctx) -> gtk::Widget {
    cmd(ctx, Defaults {
        kind: "keyboard_layout",
        icon: "⌨",
        format: "{icon} {text}",
        command: Some(r##"swaymsg -t get_inputs -r 2>/dev/null | jq -r '[.[] | select(.type=="keyboard")][0].xkb_active_layout_name'"##),
        ..Default::default()
    })
}
