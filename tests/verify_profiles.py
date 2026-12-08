"""Independent structural and repeatability evidence for RustPIC CLI.
Not an electrical, hardware or full semantic verification. Run with Python 3.
"""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile
import unittest

PROFILES = {
    "pic16f882": (2048, False, False), "pic16f883": (4096, False, False),
    "pic16f884": (4096, False, True), "pic16f886": (8192, False, False),
    "pic16f887": (8192, False, True), "pic16f873a": (4096, True, False),
    "pic16f874a": (4096, True, True), "pic16f876a": (8192, True, False),
    "pic16f877a": (8192, True, True),
}
SCENARIOS = {
    "gpio": "fn main(){loop{gpio_high();delay_ms(10);gpio_low();delay_ms(10);}}",
    "arithmetic": "fn main(){let a:u8=255;let b:u8=a.wrapping_add(2);if b==1{gpio_high();}else{gpio_low();}loop{}}",
    "helper": "fn sum(a:u8,b:u8)->u8{a.wrapping_add(b)} fn main(){let x:u8=sum(12,56);if x==68{gpio_high();}else{gpio_low();}loop{}}",
}
def require(condition, message):
    if not condition:
        raise ValueError(message)

def read_hex(raw, flash, legacy, interrupt=False):
    data, eof = {}, False
    for line in raw.decode("ascii").splitlines():
        require(not eof and line.startswith(":"), "invalid record or trailing record after EOF")
        require(len(line) >= 11 and all(c in "0123456789abcdefABCDEF" for c in line[1:]), "invalid hex characters")
        b = bytes.fromhex(line[1:])
        require(len(b) == b[0]+5 and sum(b)%256 == 0, "record length/checksum")
        addr = int.from_bytes(b[1:3], "big")
        if b[3] == 1:
            require(b[0] == 0 and addr == 0, "malformed EOF")
            eof = True
            continue
        require(b[3] == 0 and b[0] > 0 and addr+b[0] <= 65536, "unsupported or overflowing record")
        for i,v in enumerate(b[4:-1]):
            require(addr+i not in data, "overlapping data")
            data[addr+i] = v
    require(eof, "missing EOF")
    require(all((a^1) in data for a in data), "partial word")
    words = {a//2: data[a] | (data[a+1]<<8) for a in data if a%2==0}
    require(all(w<=0x3fff for w in words.values()), "not a 14-bit word")
    config = {0x2007:0x3f71} if legacy else {0x2007:0x23e1,0x2008:0x3fff}
    for a,expected in config.items():
        require(words.pop(a,None)==expected, "configuration mismatch")
    require(5<=len(words)<=flash and set(words)==set(range(len(words))),"sparse or overflowing flash")
    if interrupt:
        require(not legacy and words[0]&0x3800==0x2800 and 5<=words[0]&0x7ff<len(words) and words[4]==0x00fd,
                "interrupt image vector mismatch")
    else:
        require(words[0]==0x2805 and words[4]==0x2804,"reset/interrupt vector regression")
    return len(words), config

def run(binary, source, output, target):
    return subprocess.run([str(binary),str(source),str(output),"--target",target],
                          capture_output=True,timeout=30,check=False)

def evidence(binary, report):
    binary=Path(binary).resolve(strict=True)
    rows=[]
    with tempfile.TemporaryDirectory(prefix="trs-firmware-") as temp:
        root=Path(temp)
        for target,(flash,legacy,port_d) in PROFILES.items():
            for scenario,source in SCENARIOS.items():
                src=root/"input.rs"; src.write_text(source,encoding="utf-8")
                outputs=[]
                for i in range(2):
                    out=root/f"{target}-{scenario}-{i}.hex"
                    proc=run(binary,src,out,target)
                    require(proc.returncode==0 and out.is_file(), f"{target}/{scenario} build failed: {proc.stderr.decode(errors='replace')[:500]}")
                    outputs.append(out.read_bytes())
                require(outputs[0]==outputs[1],f"{target}/{scenario}: nondeterministic HEX")
                words,config=read_hex(outputs[0],flash,legacy)
                rows.append({"target":target,"scenario":scenario,"words":words,"flash_limit":flash,
                             "config":{hex(k):hex(v) for k,v in config.items()},
                             "sha256":hashlib.sha256(outputs[0]).hexdigest(),"reproducible":True})
            # Target-specific unsupported registers must fail without producing fresh output.
            src=root/"negative.rs"
            src.write_text("fn main(){write_reg(PORTD,1);}" if not port_d else
                           ("fn main(){write_reg(ANSEL,0);}" if legacy else "fn main(){write_reg(CMCON,0);}"),encoding="utf-8")
            out=root/f"{target}-negative.hex"
            proc=run(binary,src,out,target)
            require(proc.returncode!=0 and not out.exists(),f"{target}: unsupported register unexpectedly emitted HEX")
        src=root/"unsupported.rs";src.write_text("fn main(){}",encoding="utf-8")
        out=root/"unsupported.hex"
        require(run(binary,src,out,"pic18f4550").returncode!=0 and not out.exists(),"unsupported target emitted HEX")
        src.write_text("fn main(){let a:u8=1;a=2;}",encoding="utf-8")
        require(run(binary,src,out,"pic16f887").returncode!=0 and not out.exists(),"immutable assignment emitted HEX")
    payload={"schema_version":1,"scope":"structural_and_repeatability_only",
             "positive_cases":len(rows),"negative_cases":len(PROFILES)+2,"cases":rows}
    Path(report).write_text(json.dumps(payload,indent=2)+"\n",encoding="utf-8")
    print(f"{len(rows)} profile/scenario pairs reproduced; {len(PROFILES)+2} negative cases rejected.")

class ParserTests(unittest.TestCase):
    def test_rejects_invalid(self):
        for raw in (b"",b":00000001FE\n",b":00000001FF\n:00000001FF\n",b":0100000000FF\n:00000001FF\n"):
            with self.subTest(raw=raw),self.assertRaises(ValueError):
                read_hex(raw,8192,False)
    def test_known_vectors(self):
        def record(addr,kind,data):
            b=bytes([len(data),addr>>8,addr&255,kind])+data
            return b":"+ (b+bytes([-sum(b)%256])).hex().upper().encode()+b"\n"
        words=[0x2805,0,0,0,0x2804]
        flash=b"".join(w.to_bytes(2,"little") for w in words)
        raw=record(0,0,flash)+record(0x400e,0,b"\xe1\x23")+record(0x4010,0,b"\xff\x3f")+record(0,1,b"")
        self.assertEqual(read_hex(raw,8192,False)[0],5)
        with self.assertRaises(ValueError):
            read_hex(raw,8192,True)
        with self.assertRaises(ValueError):
            read_hex(raw,4,False)

if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("--binary")
    p.add_argument("--report")
    p.add_argument("--self-test",action="store_true")
    a=p.parse_args()
    if a.self_test:
        unittest.main(argv=["verify_profiles"],exit=True)
    if not a.binary or not a.report: p.error("--binary and --report required")
    evidence(a.binary,a.report)
