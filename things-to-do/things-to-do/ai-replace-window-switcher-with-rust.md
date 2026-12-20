PROMPT:

```sh
#!/bin/bash

windows=$(swaymsg -t get_tree | jq -r '
    .. |
    objects |
    select(.type? == "workspace") |
    .name as $ws |
    .. |
    objects |
    select(.type? == "con" or .type? == "floating_con") |
    select(.pid? != null) |
    "\(.id)\t[\($ws)] \(.app_id // .window_properties.class // "unknown") — \(.name // "")"
')

selected=$(echo "$windows" | rofi -dmenu -i -p "Window" -with-nth 2 -delimiter $'\t')

if [ -n "$selected" ]; then
    con_id=$(echo "$selected" | cut -f1)
    swaymsg "[con_id=$con_id] focus" > /dev/null
fi
```

Can I replace this Bash script with Rust? I don't want to change anything

ANSWER:
Yes, a straight port is easy. The only dependency is `serde_json`, which replaces `jq`. You still call `swaymsg` and `rofi` as subprocesses, so the behavior is identical.

**Cargo.toml**

```toml
[package]
name = "sway-window-picker"
version = "0.1.0"
edition = "2021"

[dependencies]
serde_json = { version = "1", features = ["preserve_order"] }
```

`preserve_order` keeps the window list in the same order `jq` produced. Without it, keys get sorted and `floating_nodes` would come before `nodes`.

**src/main.rs**

```rust
use serde_json::Value;
use std::io::Write;
use std::process::{Command, Stdio};

fn str_field<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key).and_then(|x| x.as_str())
}

// Same as jq's `a // b`: skip null (and false)
fn non_null<'a>(v: Option<&'a Value>) -> Option<&'a Value> {
    v.filter(|x| !x.is_null() && **x != Value::Bool(false))
}

fn collect_windows(v: &Value, ws: &str, out: &mut Vec<String>) {
    match v {
        Value::Object(map) => {
            let ty = str_field(v, "type");
            let has_pid = map.get("pid").map_or(false, |p| !p.is_null());
            if matches!(ty, Some("con") | Some("floating_con")) && has_pid {
                let id = map.get("id").map(|i| i.to_string()).unwrap_or_default();
                let app = non_null(map.get("app_id"))
                    .and_then(|x| x.as_str())
                    .or_else(|| {
                        non_null(map.get("window_properties").and_then(|w| w.get("class")))
                            .and_then(|x| x.as_str())
                    })
                    .unwrap_or("unknown");
                let name = str_field(v, "name").unwrap_or("");
                out.push(format!("{id}\t[{ws}] {app} — {name}"));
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

fn find_workspaces(v: &Value, out: &mut Vec<String>) {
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

fn main() {
    let tree = Command::new("swaymsg")
        .args(["-t", "get_tree"])
        .output()
        .expect("failed to run swaymsg");
    let tree: Value = serde_json::from_slice(&tree.stdout).expect("invalid JSON from swaymsg");

    let mut windows = Vec::new();
    find_workspaces(&tree, &mut windows);
    let input = windows.join("\n") + "\n";

    let mut rofi = Command::new("rofi")
        .args(["-dmenu", "-i", "-p", "Window", "-with-nth", "2", "-delimiter", "\t"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("failed to run rofi");

    rofi.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    let out = rofi.wait_with_output().unwrap();
    let selected = String::from_utf8_lossy(&out.stdout);
    let selected = selected.trim_end_matches('\n');

    if !selected.is_empty() {
        let con_id = selected.split('\t').next().unwrap();
        let _ = Command::new("swaymsg")
            .arg(format!("[con_id={con_id}] focus"))
            .stdout(Stdio::null())
            .status();
    }
}
```

Build with `cargo build --release` and point your Sway keybinding at `target/release/sway-window-picker`.

I haven't compiled this, so tell me if anything errors. Honestly, the Bash version is already tiny and works, so the port only pays off if you want a single binary or stricter error handling.
