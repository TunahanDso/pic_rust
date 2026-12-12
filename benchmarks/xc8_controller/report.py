"""Compare programmed words and configuration without treating sparse holes as code."""
import csv
import json
import pathlib
import re
import sys

def decode(path):
    data = {}
    base = 0
    eof = False
    for line in path.read_text().splitlines():
        assert line.startswith(":") and not eof
        raw = bytes.fromhex(line[1:])
        assert len(raw) == raw[0] + 5 and sum(raw) % 256 == 0
        address = int.from_bytes(raw[1:3], "big")
        kind, body = raw[3], raw[4:-1]
        if kind == 0:
            for i, b in enumerate(body):
                key = base + address + i
                assert key not in data or data[key] == b
                data[key] = b
        elif kind == 1:
            assert not body
            eof = True
        elif kind in (2, 4):
            assert len(body) == 2
            base = int.from_bytes(body, "big") << (4 if kind == 2 else 16)
        else:
            assert kind in (3, 5)
    assert eof
    words = {}
    for address in sorted({a // 2 for a in data}):
        assert 2*address in data and 2*address+1 in data
        words[address] = data[2*address] | data[2*address+1] << 8
    code = {a: v for a, v in words.items() if a < 8192}
    assert code and all(v <= 0x3fff for v in code.values())
    return dict(programmed_words=len(code), address_span=max(code)+1,
                non_erased_words=sum(v!=0x3fff for v in code.values()),
                flash_percent=round(len(code)*100/8192, 4),
                config1=hex(words[0x2007]) if 0x2007 in words else None,
                config2=hex(words[0x2008]) if 0x2008 in words else None,
                other_words={hex(a):hex(v) for a,v in words.items() if a>=8192})

def main():
    root = pathlib.Path(sys.argv[1]); root.mkdir(exist_ok=True)
    results = []
    for name in ("RustPIC","O0","O1","O2","O3","Os"):
        folder = root/name
        path = folder/"controller.hex"
        row = {"variant":name}
        if not path.exists():
            row["status"]="NO HEX"
        else:
            try:
                row.update(decode(path))
                row["status"]="HEX VALID"
            except Exception as e:
                row["status"]="INVALID HEX: "+repr(e)
        log=folder/"build.log"
        if log.exists():
            row["memory_summary"]=[x.strip() for x in log.read_text(errors="replace").splitlines() if re.search(r"program space|data space|memory summary|program memory|data memory", x,re.I)]
        results.append(row)
    (root/"hex-summary.json").write_text(json.dumps(results,indent=2)+"\n")
    print(json.dumps(results,indent=2))
if __name__=="__main__":
    main()
