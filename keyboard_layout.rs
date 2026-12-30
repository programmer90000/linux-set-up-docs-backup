use super::{command::{build as cmd, Defaults}, Ctx};
use gtk4 as gtk;

pub fn build(ctx: &Ctx) -> gtk::Widget {
    let script = r##"
print_layout() {
    swaymsg -t get_inputs 2>/dev/null \
        | jq -r '[.[] | select(.type=="keyboard" and .xkb_active_layout_name!=null)][0].xkb_active_layout_name // ""'
}

print_layout
swaymsg -t subscribe -m '["input"]' 2>/dev/null | while IFS= read -r _; do
    print_layout
done
"##;

    cmd(ctx, Defaults {
        kind: "keyboard_layout",
        format: "{text}",
        command: Some(script),
        ..Default::default()
    })
}
