#!/usr/bin/env bash
set -euo pipefail

SRC_CONFIG_DIR="$HOME/linux-set-up-docs/apps/config/thunderbird"
TB_CONFIG_DIR="$HOME/.config/thunderbird"
PROFILE_DIR="$TB_CONFIG_DIR/custom-profile"
ORIG_DIR="$HOME/thunderbird-original-files"

FILES=(
  "addons.json"
  "installs.ini"
  "profiles.ini"
  "virtualFolders.dat"
  "extensions.json"
  "mailViews.dat"
  "prefs.js"
  "user.js"
  "xulstore.json"
)

# 1. Reset Thunderbird config directory and register custom-profile
rm -rf "$TB_CONFIG_DIR"
mkdir -p "$PROFILE_DIR"
thunderbird -CreateProfile "custom-profile $PROFILE_DIR"

# 2. Copy custom config files BEFORE the first launch
for f in "${FILES[@]}"; do
  if [ -e "$SRC_CONFIG_DIR/$f" ]; then
    if [ "$f" = "installs.ini" ] || [ "$f" = "profiles.ini" ]; then
      cp -a "$SRC_CONFIG_DIR/$f" "$TB_CONFIG_DIR/"
    else
      cp -a "$SRC_CONFIG_DIR/$f" "$PROFILE_DIR/"
    fi
  fi
done

# Initialize Thunderbird with the custom files already in place
thunderbird -P custom-profile &
sleep 3
pkill thunderbird 2>/dev/null || true
wait 2>/dev/null || true

# 3. Reset ~/thunderbird-original-files/ and snapshot ~/.config/thunderbird
rm -rf "$ORIG_DIR"
mkdir -p "$ORIG_DIR"
cp -a "$TB_CONFIG_DIR/." "$ORIG_DIR/"

# 4. Kill any lingering process, launch Thunderbird for your manual change, and wait until you close it
pkill thunderbird 2>/dev/null || true
wait 2>/dev/null || true

thunderbird -P custom-profile &
TB_PID=$!

echo "Thunderbird launched (PID $TB_PID). Make your change and close Thunderbird manually..."
wait "$TB_PID" 2>/dev/null || true

while pgrep -x thunderbird >/dev/null 2>&1; do
  sleep 1
done

# 5. Diff original snapshot vs updated config and copy to copyq
ORIG_PROFILE="$ORIG_DIR/custom-profile"
if [ ! -d "$ORIG_PROFILE" ]; then
  ORIG_PROFILE="$ORIG_DIR"
fi

python3 - "$ORIG_DIR" "$TB_CONFIG_DIR" "$ORIG_PROFILE" "$PROFILE_DIR" "${FILES[@]}" <<'PY' | copyq copy -
import configparser
import difflib
import json
import os
import re
import sys

root_a = sys.argv[1]
root_b = sys.argv[2]
profile_a = sys.argv[3]
profile_b = sys.argv[4]
files = sys.argv[5:]

ROOT_FILES = {"installs.ini", "profiles.ini"}

# Substrings/prefixes of noisy Thunderbird prefs to ignore in prefs.js
NOISE_PATTERNS = re.compile(
    r"("
    r"lastUpdateTime|"
    r"last_check|"
    r"last_update_seconds|"
    r"last_success|"
    r"clock_skew_seconds|"
    r"cachedClientID|"
    r"cachedProfileGroupID|"
    r"cachedUsageProfile|"
    r"dataSubmissionPolicyNotifiedTime|"
    r"cache\.lastUpdate|"
    r"browser\.region\.update\.updated|"
    r"nimbus\.profileId|"
    r"toolkit\.telemetry\.previousBuildID|"
    r"toolkit\.telemetry\.reportingpolicy\.firstRun|"
    r"telemetry\.fog\.init_on_shutdown|"
    r"datareporting\."
    r")"
)

PAIRS = []
for name in files:
    if name in ROOT_FILES:
        PAIRS.append((name, os.path.join(root_a, name), os.path.join(root_b, name)))
    else:
        PAIRS.append((name, os.path.join(profile_a, name), os.path.join(profile_b, name)))

def fmt_val(v):
    return json.dumps(v)

def fmt(v, indent=0):
    pad = "  " * indent
    if isinstance(v, dict):
        if not v:
            return f"{pad}{{}}"
        lines = []
        for k, val in v.items():
            if isinstance(val, dict):
                lines.append(f"{pad}[{k}]")
                lines.append(fmt(val, indent + 1))
            elif isinstance(val, list):
                lines.append(f"{pad}{k} (list):")
                lines.append(fmt(val, indent + 1))
            else:
                lines.append(f"{pad}{json.dumps(k)}: {fmt_val(val)}")
        return "\n".join(lines)
    if isinstance(v, list):
        if not v:
            return f"{pad}[]"
        lines = []
        for i, item in enumerate(v):
            if isinstance(item, dict):
                lines.append(f"{pad}[{i}]")
                lines.append(fmt(item, indent + 1))
            elif isinstance(item, list):
                lines.append(f"{pad}[{i}] (list):")
                lines.append(fmt(item, indent + 1))
            else:
                lines.append(f"{pad}- {fmt_val(item)}")
        return "\n".join(lines)
    return f"{pad}{fmt_val(v)}"

def hdr_lines(headers, indent=0):
    return ["  " * (indent + idx) + f"[{h}]" for idx, h in enumerate(headers)]

def walk(d1, d2, out, headers=None):
    if headers is None:
        headers = []
    for k in sorted(set(d1) | set(d2)):
        kv_indent = "  " * (len(headers) + 1)
        hdr = "\n".join(hdr_lines(headers))
        prefix = f"{hdr}\n" if hdr else ""

        if k not in d1:
            val = d2[k]
            if isinstance(val, dict):
                sub_hdr = "\n".join(hdr_lines(headers + [k]))
                out.append(f"ADDED:\n{sub_hdr}\n--- b ---\n{fmt(val, len(headers) + 1)}\n")
            else:
                out.append(f"ADDED:\n{prefix}--- b ---\n{kv_indent}{json.dumps(k)}: {fmt_val(val)}\n")

        elif k not in d2:
            val = d1[k]
            if isinstance(val, dict):
                sub_hdr = "\n".join(hdr_lines(headers + [k]))
                out.append(f"REMOVED:\n{sub_hdr}\n--- a ---\n{fmt(val, len(headers) + 1)}\n")
            else:
                out.append(f"REMOVED:\n{prefix}--- a ---\n{kv_indent}{json.dumps(k)}: {fmt_val(val)}\n")

        elif isinstance(d1[k], dict) and isinstance(d2[k], dict):
            walk(d1[k], d2[k], out, headers + [k])

        elif d1[k] != d2[k]:
            v1, v2 = d1[k], d2[k]
            if isinstance(v1, list) or isinstance(v2, list):
                out.append(f"CHANGED:\n{prefix}--- a ---\n{kv_indent}{json.dumps(k)}:\n{fmt(v1, len(headers) + 1)}\n--- b ---\n{kv_indent}{json.dumps(k)}:\n{fmt(v2, len(headers) + 1)}\n")
            else:
                out.append(f"CHANGED:\n{prefix}--- a ---\n{kv_indent}{json.dumps(k)}: {fmt_val(v1)}\n--- b ---\n{kv_indent}{json.dumps(k)}: {fmt_val(v2)}\n")

def load_ini_dict(path):
    cp = configparser.ConfigParser(interpolation=None)
    cp.optionxform = str
    with open(path, encoding="utf-8", errors="replace") as f:
        cp.read_file(f)
    data = {}
    for section in cp.sections():
        data[section] = dict(cp.items(section))
    return data

PREF_RE = re.compile(r"^\s*user_pref\(\s*\"((?:\\.|[^\"\\])*)\"\s*,\s*(.+?)\s*\)\s*;?\s*$")

def load_user_js(path, filter_noise=False):
    prefs = {}
    extra_lines = []
    with open(path, encoding="utf-8", errors="replace") as f:
        for idx, line in enumerate(f, 1):
            stripped = line.strip()
            if not stripped or stripped.startswith("//") or stripped.startswith("/*"):
                continue
            m = PREF_RE.match(line)
            if m:
                key = json.loads(f"\"{m.group(1)}\"")
                if filter_noise and NOISE_PATTERNS.search(key):
                    continue
                raw_val = m.group(2)
                try:
                    val = json.loads(raw_val)
                except json.JSONDecodeError:
                    val = raw_val
                prefs[key] = val
            else:
                extra_lines.append(f"line {idx}: {line.rstrip()}")
    return prefs, extra_lines

def diff_text_lines(path_a, path_b):
    with open(path_a, encoding="utf-8", errors="replace") as fa:
        lines_a = fa.read().splitlines()
    with open(path_b, encoding="utf-8", errors="replace") as fb:
        lines_b = fb.read().splitlines()
    return list(difflib.unified_diff(lines_a, lines_b, fromfile="a", tofile="b", lineterm=""))

def compare_pair(name, path_a, path_b):
    out = []
    ext = os.path.splitext(name)[1].lower()

    if ext == ".json":
        with open(path_a, encoding="utf-8", errors="replace") as fa:
            a = json.load(fa)
        with open(path_b, encoding="utf-8", errors="replace") as fb:
            b = json.load(fb)
        walk(a, b, out)

    elif ext == ".ini":
        a = load_ini_dict(path_a)
        b = load_ini_dict(path_b)
        walk(a, b, out)

    elif name in ("user.js", "prefs.js") or ext == ".js":
        is_prefs = (name == "prefs.js")
        prefs_a, extra_a = load_user_js(path_a, filter_noise=is_prefs)
        prefs_b, extra_b = load_user_js(path_b, filter_noise=is_prefs)
        walk(prefs_a, prefs_b, out)
        if extra_a != extra_b:
            udiff = list(difflib.unified_diff(extra_a, extra_b, fromfile="a (non-pref lines)", tofile="b (non-pref lines)", lineterm=""))
            if udiff:
                out.append("NON-PREF LINES:\n" + "\n".join(udiff) + "\n")

    else:
        udiff = diff_text_lines(path_a, path_b)
        if udiff:
            out.append("\n".join(udiff) + "\n")

    return "\n".join(out) if out else "(No differences)\n"

sections = []
for label, path_a, path_b in PAIRS:
    banner = "=" * 60
    if not os.path.exists(path_a) or not os.path.exists(path_b):
        missing = []
        if not os.path.exists(path_a):
            missing.append(f"missing a: {path_a}")
        if not os.path.exists(path_b):
            missing.append(f"missing b: {path_b}")
        body = "SKIPPED (" + ", ".join(missing) + ")\n"
    else:
        try:
            body = compare_pair(label, path_a, path_b)
        except Exception as e:
            body = f"ERROR ({type(e).__name__}: {e})\n"
    sections.append(f"{banner}\nFILE: {label}\n  a: {path_a}\n  b: {path_b}\n{banner}\n\n{body}")

print("\n".join(sections))
PY

echo "Diff copied to copyq."
