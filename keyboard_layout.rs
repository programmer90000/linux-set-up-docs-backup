use super::{command::{build as cmd, Defaults}, Ctx};
use gtk4 as gtk;

pub fn build(ctx: &Ctx) -> gtk::Widget {
    cmd(ctx, Defaults {
        kind: "keyboard_layout",
        format: "{text}",
        command: Some(
            r##"swaymsg -t get_inputs 2>/dev/null | jq -r '[.[] | select(.type=="keyboard" and .xkb_active_layout_name!=null)][0].xkb_active_layout_name // ""'"##,
        ),
        ..Default::default()
    })
}
