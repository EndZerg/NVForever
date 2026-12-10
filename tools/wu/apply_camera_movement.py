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
for file in ("wu_movement.rs", "wu_movement_math.rs", "wu_stance_core.rs", "wu_native_bridge.rs"):
    (root / "engine/nvf-play/src" / file).write_bytes((root / "tools/wu" / file).read_bytes())
lib = root / "engine/nvf-play/src/lib.rs"
s = lib.read_text(encoding="utf-8")
anchor = "pub mod wu_movement;\n"
if s.count(anchor) != 1:
    raise RuntimeError("WU movement module anchor missing or ambiguous")
lib.write_text(s.replace(anchor, anchor + "pub mod wu_stance_core;\npub mod wu_native_bridge;\n"), encoding="utf-8")
for file in ("wu_preset_core.rs","wu_preset_ui.rs","wu_animation_catalog.rs"):
    (root / "engine/nvforever/src" / file).write_bytes((root / "tools/wu" / file).read_bytes())
(root / "crates/fnv-combat/src/wu_ammo_core.rs").write_bytes((root / "tools/wu/wu_ammo_core.rs").read_bytes())
print("WU movement integration and inactive ammunition damage core applied.")
