"""Stage locally installed, user-supplied WU movement animation assets only.

No third-party assets are shipped or fetched. The output is a new local MO2
mod directory outside this repository. A private VFS namespace prevents
the source mods' global overrides/scripts from becoming active.
This helper checks file paths and duplicates, not KF decoding or rig validity.
"""
from pathlib import Path
import argparse
import hashlib
import json
import shutil
import tempfile

ROOT = next((p for p in Path(__file__).resolve().parents if (p / ".git").exists() and (p / "tools/wu").is_dir()), None)
PRONE_ROOTS = tuple(
    "meshes/animgroupoverride/" + name + "/_male/"
    for name in ("em_prone", "em_prone_move", "em_prone_move360", "em_prone_move360weap")
)
EXACT = {
    "meshes/characters/_male/idleanims/mantle/base/specialidle_climbup.kf",
    "meshes/characters/_male/idleanims/mantle/low obstacle/specialidle_climbup.kf",
    "meshes/characters/_male/idleanims/mantle/sprint/specialidle_climbup.kf",
    "meshes/characters/_male/idleanims/climbing/specialidle_climbup.kf",
}

def destination(relative):
    parts = relative.replace(chr(92), "/").lower().split("/")
    if any(p in ("", ".", "..") for p in parts) or "meshes" not in parts:
        return None
    original = "/".join(parts[parts.index("meshes"):])
    if not original.endswith(".kf"):
        return None
    if original not in EXACT and not original.startswith(PRONE_ROOTS):
        return None
    if any(":" in p for p in parts):
        return None
    return "meshes/wu/movement/" + original[len("meshes/"):]

def digest(path):
    h = hashlib.sha256()
    with path.open("rb") as f:
        for block in iter(lambda: f.read(1024 * 1024), b""):
            h.update(block)
    return h.hexdigest()

def inventory(sources):
    found = {}
    for folder in sources:
        root = Path(folder).resolve(strict=True)
        if not root.is_dir():
            raise ValueError("Source must be an extracted mod directory")
        for path in sorted(root.rglob("*")):
            if path.is_symlink() or not path.is_file() or path.suffix.lower() != ".kf":
                continue
            if not path.resolve().is_relative_to(root):
                continue
            rel = path.relative_to(root).as_posix()
            target = destination(rel)
            if not target:
                continue
            sha = digest(path)
            if target in found and found[target][1] != sha:
                raise ValueError("Conflicting copies of " + target)
            found[target] = (path, sha)
    return found

def stage(sources, output):
    output = Path(output).resolve()
    if ROOT is not None and output.is_relative_to(ROOT):
        raise ValueError("Output must be outside the Git repository")
    if output.exists():
        raise FileExistsError("Use a new empty destination; existing mods are not changed")
    files = inventory(sources)
    if not files:
        raise ValueError("No matching KF assets found in the supplied directories")
    if not output.parent.is_dir():
        raise ValueError("The destination parent directory must exist")
    tmp = Path(tempfile.mkdtemp(prefix=".wu-assets-", dir=output.parent))
    try:
        for rel, (src, sha) in sorted(files.items()):
            dest = tmp / rel
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(src, dest)
            if digest(dest) != sha:
                raise OSError("Source changed during copy: " + rel)
        manifest = {
            "format": "WU movement assets 1",
            "note": "User-local assets only. File staging does not prove animation compatibility.",
            "files": [{"path": rel, "sha256": sha} for rel, (_, sha) in sorted(files.items())],
        }
        (tmp / "WU-local-asset-manifest.json").write_text(json.dumps(manifest, indent=2), encoding="utf-8")
        tmp.rename(output)
    finally:
        if tmp.exists():
            shutil.rmtree(tmp)
    return len(files)

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", action="append", required=True, help="Extracted original mod root; repeat for each mod")
    parser.add_argument("--output", required=True, help="New local MO2 mod folder, outside the repository")
    args = parser.parse_args()
    print("Staged", stage(args.source, args.output), "local KF assets; no scripts or DLLs copied.")

if __name__ == "__main__":
    main()
