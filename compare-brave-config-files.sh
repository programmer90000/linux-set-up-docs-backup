python3 -c '
import hashlib, json
from pathlib import Path

DIR_A = Path("/home/abdul/brave-original-files/BraveSoftware")
DIR_B = Path("/home/abdul/.config/BraveSoftware")

def sha256(p):
    h = hashlib.sha256()
    with p.open("rb") as f:
        for chunk in iter(lambda: f.read(65536), b""):
            h.update(chunk)
    return h.hexdigest()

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

files_a = {p.relative_to(DIR_A): p for p in DIR_A.rglob("*") if p.is_file()}
files_b = {p.relative_to(DIR_B): p for p in DIR_B.rglob("*") if p.is_file()}

sections = []
for rel in sorted(set(files_a) | set(files_b)):
    pa, pb = files_a.get(rel), files_b.get(rel)
    if pa is None:
        sections.append(f"ONLY IN b: {rel}")
    elif pb is None:
        sections.append(f"ONLY IN a: {rel}")
    elif rel.suffix == ".json":
        try:
            a = json.loads(pa.read_text(encoding="utf-8"))
            b = json.loads(pb.read_text(encoding="utf-8"))
            out = []
            walk(a, b, out)
            if out:
                banner = "=" * 60
                sections.append(f"{banner}\nJSON DIFF: {rel}\n  a: {pa}\n  b: {pb}\n{banner}\n\n" + "\n".join(out))
        except Exception as e:
            sections.append(f"JSON PARSE ERROR ({rel}): {e}")
    else:
        if sha256(pa) != sha256(pb):
            sections.append(f"CHANGED (non-JSON): {rel}")

print("\n".join(sections) if sections else "(No differences)")
' | copyq copy -
