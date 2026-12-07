import tempfile
import unittest
from pathlib import Path
from package_preview import archive, load_archive, manifest, verify, json_bytes, inventory, MANIFEST

class PackageTests(unittest.TestCase):
    def fixture(self, platform):
        binary="RSCode.exe" if platform=="windows-x86_64" else "rs-code"
        f={binary:b"fixture binary","docs/readme.md":b"preview"}
        f[MANIFEST]=json_bytes(manifest(f,"5.0.0-beta.1","a"*40,platform))
        return f
    def test_roundtrip_and_deterministic_archive(self):
        with tempfile.TemporaryDirectory() as root:
            for platform,suffix in [("windows-x86_64",".zip"),("linux-x86_64",".tar.gz")]:
                f=self.fixture(platform)
                a,b=(Path(root)/("a"+suffix),Path(root)/("b"+suffix))
                archive(f,a,platform);archive(f,b,platform)
                self.assertEqual(a.read_bytes(),b.read_bytes())
                self.assertEqual(verify(load_archive(a))["platform"],platform)
    def test_tampering_and_missing_file(self):
        f=self.fixture("windows-x86_64")
        f["RSCode.exe"]=b"altered"
        with self.assertRaises(ValueError): verify(f)
        del f["RSCode.exe"]
        with self.assertRaises(ValueError): verify(f)
    def test_inventory_does_not_export_paths(self):
        result=inventory({"packages":[{"name":"demo","version":"1.0.0","license":None,"source":None,
            "manifest_path":"/private/user/Cargo.toml","license_file":"/private/license"}]})
        self.assertNotIn("/private",str(result))
        self.assertTrue(result[0]["license_file_present"])

if __name__=="__main__": unittest.main()
