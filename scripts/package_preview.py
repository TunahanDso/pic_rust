"""Build and verify portable TRS preview packages; stdlib only.
Reproducible archive for identical input bytes and compression implementation,
not a claim of reproducible executable builds or publisher signature.
"""
import argparse
import gzip
import hashlib
import io
import json
import re
import tarfile
import zipfile
from pathlib import Path, PurePosixPath

LIMIT = 128 * 1024 * 1024
MAX_FILES = 4096
MANIFEST = "package-manifest.json"

def require(ok, message):
    if not ok:
        raise ValueError(message)

def sha(data):
    return hashlib.sha256(data).hexdigest()

def safe_name(name):
    p = PurePosixPath(name)
    return (bool(name) and not p.is_absolute() and p.as_posix() == name
            and all(x not in (".", "..") for x in p.parts)
            and not any(c in name for c in "\\:\x00")
            and not any(ord(c) < 32 for c in name))

def json_bytes(obj):
    return (json.dumps(obj, ensure_ascii=False, sort_keys=True, indent=2) + "\n").encode()

def collect(root):
    files = {}
    total = 0
    for p in sorted(root.rglob("*")):
        require(not p.is_symlink(), "symlink not allowed")
        if p.is_dir():
            continue
        require(p.is_file(), "regular files only")
        name = p.relative_to(root).as_posix()
        require(safe_name(name) and name != MANIFEST, "invalid or reserved path")
        require(p.stat().st_size <= LIMIT, "file too large")
        data = p.read_bytes()
        total += len(data)
        require(total <= LIMIT and len(files) < MAX_FILES, "package limits exceeded")
        files[name] = data
    return files

def inventory(metadata):
    # Do not publish manifest_path, target_directory, workspace paths or raw package IDs.
    return sorted([{"name": p["name"], "version": p["version"],
                    "license": p.get("license"), "license_file_present": bool(p.get("license_file")),
                    "source_kind": (p.get("source") or "workspace").split("+", 1)[0]}
                   for p in metadata["packages"]],
                  key=lambda p: (p["name"], p["version"], p["source_kind"]))

def manifest(files, version, commit, platform):
    require(re.fullmatch(r"[0-9a-f]{40}", commit) is not None, "invalid source SHA")
    require(re.fullmatch(r"\d+\.\d+\.\d+(?:-[A-Za-z0-9.-]+)?", version) is not None, "invalid version")
    binary = "RSCode.exe" if platform == "windows-x86_64" else "rs-code"
    require(binary in files and len(files[binary]) > 0, "missing binary")
    return {"schema_version": 1, "version": version, "source_commit": commit,
            "platform": platform, "channel": "development-preview",
            "publisher_signature": "not_provided",
            "files": {name: {"size": len(data), "sha256": sha(data)}
                      for name, data in sorted(files.items())}}

def verify(files):
    require(MANIFEST in files, "missing manifest")
    m = json.loads(files[MANIFEST])
    require(m["platform"] in ("windows-x86_64", "linux-x86_64"), "unsupported platform")
    expected = manifest({n:d for n,d in files.items() if n != MANIFEST},
                        m["version"], m["source_commit"], m["platform"])
    require(m == expected, "package manifest or content mismatch")
    return m

def archive(files, output, platform):
    if platform == "windows-x86_64":
        with zipfile.ZipFile(output, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as z:
            for name, data in sorted(files.items()):
                info = zipfile.ZipInfo(name, (1980, 1, 1, 0, 0, 0))
                info.create_system = 3
                info.external_attr = 0o100644 << 16
                z.writestr(info, data, compress_type=zipfile.ZIP_DEFLATED, compresslevel=9)
    else:
        with output.open("wb") as raw, gzip.GzipFile(filename="", fileobj=raw, mtime=0, compresslevel=9) as g:
            with tarfile.open(fileobj=g, mode="w", format=tarfile.PAX_FORMAT) as t:
                for name, data in sorted(files.items()):
                    info = tarfile.TarInfo(name)
                    info.size = len(data)
                    info.mode = 0o755 if name == "rs-code" else 0o644
                    info.mtime = 0
                    t.addfile(info, io.BytesIO(data))

def load_archive(path):
    files = {}
    total = 0
    def add(name, size, reader):
        nonlocal total
        require(safe_name(name) and name not in files and len(files)<MAX_FILES, "invalid/duplicate archive entry")
        require(0 <= size <= LIMIT-total, "archive size limit")
        data = reader.read(size+1)
        require(len(data)==size, "archive entry length")
        total += size
        files[name]=data
    if path.suffix == ".zip":
        with zipfile.ZipFile(path) as z:
            for i in z.infolist():
                require(not i.is_dir() and ((i.external_attr >> 16) & 0o170000) == 0o100000, "not regular zip entry")
                with z.open(i) as r:
                    add(i.filename,i.file_size,r)
    else:
        with tarfile.open(path, "r:gz") as t:
            for i in t:
                require(i.isfile(), "not regular tar entry")
                with t.extractfile(i) as r:
                    add(i.name,i.size,r)
    return files

def main():
    p=argparse.ArgumentParser()
    p.add_argument("--stage",type=Path,required=True)
    p.add_argument("--metadata",type=Path,required=True)
    p.add_argument("--lock",type=Path,required=True)
    p.add_argument("--version",required=True)
    p.add_argument("--commit",required=True)
    p.add_argument("--platform",choices=["windows-x86_64","linux-x86_64"],required=True)
    p.add_argument("--output",type=Path,required=True)
    a=p.parse_args()
    files=collect(a.stage)
    require("dependency-inventory.json" not in files, "reserved inventory name")
    metadata=json.loads(a.metadata.read_text(encoding="utf-8-sig"))
    files["dependency-inventory.json"]=json_bytes({"schema_version":1,"scope":"resolved_cargo_packages",
        "lock_sha256":sha(a.lock.read_bytes()),"packages":inventory(metadata),
        "notice":"Inventory only; license obligations and distribution rights require review."})
    files[MANIFEST]=json_bytes(manifest(files,a.version,a.commit,a.platform))
    archive(files,a.output,a.platform)
    verify(load_archive(a.output))
    digest=sha(a.output.read_bytes())
    a.output.with_name(a.output.name+".sha256").write_text(f"{digest}  {a.output.name}\n",encoding="ascii")
    print(f"Verified {len(files)} entries; {a.output.name}: {digest}")

if __name__=="__main__":
    main()
