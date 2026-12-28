"""Verify the shipped Luau packages and flat layout settings."""
from pathlib import Path
import tomllib

root = Path(__file__).resolve().parents[1]
common = ["telemetry.luau", "presentation.luau", "main.luau"]
permissions = {"game.read", "events", "ui.overlay", "config"}
for name, extended in (("codemod.toml", False), ("codemod.extended.toml", True)):
    manifest = tomllib.loads((root / name).read_text(encoding="utf-8"))
    assert (manifest["version"], manifest["api"], manifest["runtime"]) == ("0.5.1", "0.2", "luau")
    assert manifest["scripts"] == (["extended.luau"] + common if extended else common)
    assert set(manifest["permissions"]) == permissions | ({"game.write"} if extended else set())
    assert manifest["permissions"] == manifest["script-permissions"]
    assert all((root / script).is_file() for script in manifest["scripts"])

settings = tomllib.loads((root / "config.toml").read_text(encoding="utf-8"))
assert set(settings) == {"enabled", "show_vitals", "show_weapon", "scale", "opacity", "side_margin", "panel_y"}
for setting in settings.values():
    assert setting["description"]
    if setting["type"] == "float":
        assert setting["min"] <= setting["default"] <= setting["max"]
    else:
        assert setting["type"] == "bool" and isinstance(setting["default"], bool)

installer = (root / "Install-Hud.ps1").read_text(encoding="utf-8")
assert "'digits.luau'" not in installer and "'assets'" not in installer
assert all("'" + filename + "'" in installer for filename in common)
print("PASS: both API 0.2 packages, flat settings and installer inputs")
