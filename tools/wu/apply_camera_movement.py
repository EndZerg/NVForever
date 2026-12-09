"""Apply the in-progress WU movement integration to the v0.2 baseline.
Not a release build: remaining stance/animation/preset work is tracked in scope.
"""
from pathlib import Path
import runpy
import json
root = Path(__file__).resolve().parents[2]
runpy.run_path(str(root / "tools/wu/apply_bodycam_v02.py"))
ops = json.loads((root / "tools/wu/movement_edits.json").read_text(encoding="utf-8"))
for file, old, new, count in ops:
    p = root / file
    s = p.read_text(encoding="utf-8")
    n = s.count(old)
    if n != count:
        raise RuntimeError(f"{file}: expected {count}, found {n}: {old[:120]}")
    p.write_text(s.replace(old, new), encoding="utf-8")
for file in ("wu_movement.rs", "wu_movement_math.rs"):
    (root / "engine/nvf-play/src" / file).write_bytes((root / "tools/wu" / file).read_bytes())
print("WU movement first integration applied; not a full package.")
