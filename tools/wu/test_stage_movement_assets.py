import tempfile
import unittest
from pathlib import Path
from stage_movement_assets import destination, inventory, stage

class StagingTest(unittest.TestCase):
    def test_whitelist_and_private_namespace(self):
        raw = "Data/Meshes/AnimGroupOverride/EM_Prone/_male/sneakmtidle.kf"
        self.assertEqual(destination(raw), "meshes/wu/movement/animgroupoverride/em_prone/_male/sneakmtidle.kf")
        self.assertIsNone(destination("Data/NVSE/Plugins/test.dll"))
        self.assertIsNone(destination("meshes/../test.kf"))
        self.assertIsNone(destination("meshes/characters/_male/mtidle.kf"))
        self.assertIsNone(destination("meshes/characters/_male/idleanims/Mantle/Base/SpecialIdle_ClimbUp.kf"))
        self.assertIsNone(destination("meshes/characters/_male/idleanims/Climbing/SpecialIdle_ClimbUp.kf"))

    def test_copy_and_conflict(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            rel = Path("meshes/characters/_male/idleanims/Mantle/Low Obstacle/SpecialIdle_ClimbUp.kf")
            a, b = root / "a", root / "b"
            for source in (a, b):
                (source / rel).parent.mkdir(parents=True)
                (source / rel).write_bytes(b"fixture only")
                (source / "script.esp").write_bytes(b"not copied")
            out = root / "result"
            self.assertEqual(stage([a, b], out), 1)
            self.assertFalse((out / "script.esp").exists())
            self.assertEqual(len(list(out.rglob("*.kf"))), 1)
            with self.assertRaises(FileExistsError):
                stage([a], out)
            (b / rel).write_bytes(b"conflict")
            with self.assertRaises(ValueError):
                inventory([a, b])

if __name__ == "__main__":
    unittest.main()
