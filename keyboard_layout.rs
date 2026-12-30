use super::{
    command::{build as cmd, Defaults},
    Ctx,
};
use gtk4 as gtk;

pub fn build(ctx: &Ctx) -> gtk::Widget {
    cmd(
        ctx,
        Defaults {
            kind: "keyboard_layout",
            format: "{text}",
            command: Some(
                r##"
                layout=$(swaymsg -t get_inputs 2>/dev/null | jq -r '.[] | select(.type=="keyboard") | .xkb_active_layout_name' | head -n 1)
                if [ -n "$layout" ] && [ "$layout" != "null" ] && [ "$layout" != "English (UK)" ]; then
                    printf '%s\n' "$layout"
                fi
                "##,
            ),
            ..Default::default()
        },
    )
}
