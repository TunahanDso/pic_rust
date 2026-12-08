"""Offline exact-candidate package audit. Never extracts or executes archive members."""
import argparse
import hashlib
import json
import os
import re
import stat
import sys
import tempfile
from pathlib import Path
from package_preview import load_archive, verify, MANIFEST, require

MAX_ARCHIVE = 160 * 1024 * 1024
MAX_MANIFEST = 2 * 1024 * 1024
WINDOWS_RESERVED = re.compile(r"^(CON|PRN|AUX|NUL|COM[1-9¹²³]|LPT[1-9¹²³])$", re.I)

def unique_json(raw):
    require(len(raw) <= MAX_MANIFEST, "manifest too large")
    def unique(pairs):
        result = {}
        for key, value in pairs:
            require(key not in result, "duplicate JSON key")
            result[key] = value
        return result
    return json.loads(raw, object_pairs_hook=unique)

def validate_windows_paths(names):
    # Reject Win32 aliases, case-colliding file/directory names and file-as-parent.
    nodes = {}
    for name in names:
        parts = name.split("/")
        for i, part in enumerate(parts):
            require(part and not part.endswith((" ", ".")) and
                    not any(c in part for c in '<>:"\\|?*') and
                    not WINDOWS_RESERVED.fullmatch(part.split(".")[0].rstrip(" ")),
                    "unsafe Windows path")
            path = "/".join(parts[:i+1])
            key = path.casefold()
            kind = "file" if i == len(parts)-1 else "dir"
            require(key not in nodes or nodes[key] == (path, kind),
                    "Windows path collision")
            nodes[key] = (path, kind)

def audit(path, expected_sha, commit, version, platform):
    require(re.fullmatch(r"[0-9a-fA-F]{64}", expected_sha) is not None, "invalid expected SHA-256")
    require(re.fullmatch(r"[0-9a-f]{40}", commit) is not None, "invalid expected commit")
    require(platform in ("windows-x86_64", "linux-x86_64"), "invalid platform")
    suffix = ".zip" if platform == "windows-x86_64" else ".tar.gz"
    path = Path(path)
    require(path.name.endswith(suffix), "archive extension/platform mismatch")
    require(stat.S_ISREG(path.lstat().st_mode), "archive must be a regular file")
    # Audit the exact same private snapshot that was hashed, not a reopened source.
    with tempfile.TemporaryDirectory(prefix="trs-package-audit-") as folder:
        snapshot = Path(folder) / ("package" + suffix)
        digest = hashlib.sha256()
        total = 0
        with path.open("rb") as source, snapshot.open("xb") as dest:
            require(stat.S_ISREG(os.fstat(source.fileno()).st_mode), "not a regular file")
            while chunk := source.read(1024 * 1024):
                total += len(chunk)
                require(total <= MAX_ARCHIVE, "compressed archive exceeds limit")
                digest.update(chunk)
                dest.write(chunk)
        actual = digest.hexdigest()
        require(actual == expected_sha.lower(), "archive SHA-256 mismatch")
        files = load_archive(snapshot)
        require(MANIFEST in files, "missing package manifest")
        manifest = unique_json(files[MANIFEST])
        require(isinstance(manifest, dict), "invalid manifest")
        require(manifest.get("source_commit") == commit, "candidate commit mismatch")
        require(manifest.get("version") == version, "candidate version mismatch")
        require(manifest.get("platform") == platform, "candidate platform mismatch")
        if platform == "windows-x86_64":
            validate_windows_paths(files)
        verify(files)
        return {"archive_sha256": actual, "source_commit": commit, "version": version,
                "platform": platform, "verified_payload_files": len(files)-1,
                "integrity_verified": True, "publisher_identity_verified": False,
                "publication_authorized": False}

def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--archive", required=True)
    p.add_argument("--sha256", required=True, help="Expected inner archive digest from a trusted independent source")
    p.add_argument("--commit", required=True)
    p.add_argument("--version", required=True)
    p.add_argument("--platform", choices=["windows-x86_64", "linux-x86_64"], required=True)
    a = p.parse_args()
    try:
        result = audit(a.archive, a.sha256, a.commit, a.version, a.platform)
    except Exception as e:
        # Archive parser errors also fail closed; no traceback or success JSON.
        print(f"Package verification failed: {type(e).__name__}: {e}", file=sys.stderr)
        return 2
    print(json.dumps(result, indent=2))
    return 0

if __name__ == "__main__":
    sys.exit(main())
