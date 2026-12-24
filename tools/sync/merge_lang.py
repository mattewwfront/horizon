#!/usr/bin/env python3
"""Merge a conflicted launcher language file during an upstream sync."""
import json
import subprocess
import sys


def main():
    if len(sys.argv) != 2:
        print("usage: merge_lang.py <path>", file=sys.stderr)
        return 2
    path = sys.argv[1]
    base_blob = subprocess.check_output(
        ["git", "merge-base", "HEAD", "upstream/main"]
    ).decode().strip()
    base = json.loads(subprocess.check_output(["git", "show", f"{base_blob}:{path}"]))
    ours = json.loads(subprocess.check_output(["git", "show", f":2:{path}"]))
    theirs = json.loads(subprocess.check_output(["git", "show", f":3:{path}"]))

    merged = dict(theirs)
    for key, value in ours.items():
        if key in merged:
            continue
        if key in base and ours.get(key) == base.get(key):
            continue
        merged[key] = value

    with open(path, "w", encoding="utf-8") as handle:
        json.dump(merged, handle, ensure_ascii=False, indent=2)
        handle.write("\n")
    print(f"{path}: merged {len(merged)} entries")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
PY