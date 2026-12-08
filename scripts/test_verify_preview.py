import hashlib
import tempfile
import unittest
from pathlib import Path
from package_preview import archive, manifest, json_bytes, MANIFEST
from verify_preview import audit, validate_windows_paths, unique_json

COMMIT = "a"*40
VERSION = "5.0.0-beta.2.2"

class AuditTests(unittest.TestCase):
    def fixture(self, root, platform="windows-x86_64", extra=None, change=None):
        f = {"RSCode.exe" if platform.startswith("windows") else "rs-code": b"fixture"}
        f.update(extra or {})
        f[MANIFEST] = json_bytes(manifest(f, VERSION, COMMIT, platform))
        if change:
            change(f)
        p = Path(root)/("preview.zip" if platform.startswith("windows") else "preview.tar.gz")
        archive(f,p,platform)
        return p,hashlib.sha256(p.read_bytes()).hexdigest()
    def test_both_platforms(self):
        with tempfile.TemporaryDirectory() as t:
            for platform in ("windows-x86_64","linux-x86_64"):
                p,h=self.fixture(t,platform)
                result=audit(p,h,COMMIT,VERSION,platform)
                self.assertTrue(result["integrity_verified"])
                self.assertFalse(result["publisher_identity_verified"])
                self.assertFalse(result["publication_authorized"])
    def test_wrong_digest_commit_and_version(self):
        with tempfile.TemporaryDirectory() as t:
            p,h=self.fixture(t)
            for digest,commit,version in [("b"*64,COMMIT,VERSION),(h,"b"*40,VERSION),(h,COMMIT,"5.0.0")]:
                with self.assertRaises(ValueError):
                    audit(p,digest,commit,version,"windows-x86_64")
    def test_modified_payload_even_with_new_outer_digest(self):
        with tempfile.TemporaryDirectory() as t:
            p,h=self.fixture(t,change=lambda f:f.update({"RSCode.exe":b"modified"}))
            with self.assertRaises(ValueError):
                audit(p,h,COMMIT,VERSION,"windows-x86_64")
    def test_windows_aliases(self):
        for names in [["a","A"],["docs/a","DOCS/b"],["x","x/y"],["CON.txt"],["LPT¹.txt"],["test."],["a?b"]]:
            with self.subTest(names=names),self.assertRaises(ValueError):
                validate_windows_paths(names)
        validate_windows_paths(["docs/a","docs/b","RSCode.exe"])
    def test_duplicate_manifest_fields(self):
        with self.assertRaises(ValueError):
            unique_json(b'{"schema_version":1,"schema_version":1}')

if __name__=="__main__":unittest.main()
