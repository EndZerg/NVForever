"""List candidate animation assets from a user-owned extracted folder or ZIP.
No archive extraction, no redistribution, no modifications to the mod.
Path guesses are suggestions only, not validation of KF skeleton or tracks.
"""
import argparse
import json
from pathlib import Path
import re
import zipfile

PATTERNS = {
    "prone": r"prone|crawl|lying|laydown|getdown|getup",
    "lean": r"lean|peek",
    "vault": r"vault|mantle|hurdle",
    "climb": r"climb|mantle|ledge",
}

def inspect(paths):
    result = {k: [] for k in PATTERNS}
    for path in sorted(set(paths)):
        norm = path.replace("\\", "/")
        if not norm.lower().endswith(".kf"):
            continue
        low = norm.lower()
        for key, pattern in PATTERNS.items():
            if re.search(pattern, low):
                view = "first" if "_1stperson" in low or "firstperson" in low else "unknown-or-third"
                result[key].append({"path": norm, "view_hint": view})
    return result

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    args = parser.parse_args()
    if args.source.is_dir():
        paths = [str(p.relative_to(args.source)) for p in args.source.rglob("*") if p.is_file()]
    elif zipfile.is_zipfile(args.source):
        with zipfile.ZipFile(args.source) as z:
            paths = [i.filename for i in z.infolist() if not i.is_dir()]
    else:
        parser.error("Use an extracted folder or ZIP archive (extract 7z/RAR locally first).")
    print(json.dumps(inspect(paths), indent=2, ensure_ascii=False))

if __name__ == "__main__":
    main()
