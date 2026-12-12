"""CEP-02 independent byte-expression execution oracle.
Decodes actual HEX words without Rust simulator, compiler IR or AST.
Limited classic PIC16 instruction subset, no peripheral/electrical/ISR fidelity.
"""
import argparse
import hashlib
import json
import random
import tempfile
import unittest
from pathlib import Path
from verify_profiles import PROFILES, read_hex, run, require

SEED = 0x545253
BUDGET = 12000

def load(raw, target, interrupt=False):
    flash, legacy, _ = PROFILES[target]
    count, _ = read_hex(raw, flash, legacy, interrupt=interrupt)
    data = {}
    for line in raw.decode("ascii").splitlines():
        record = bytes.fromhex(line[1:])
        if record[3] == 0:
            address = int.from_bytes(record[1:3], "big")
            data.update((address+i, v) for i,v in enumerate(record[4:-1]))
    return [data[2*i] | data[2*i+1]<<8 for i in range(count)]

class Core:
    def __init__(self, image):
        self.image = image
        self.pc = self.w = self.cycles = self.max_stack = 0
        self.ram = [0]*512
        self.ram[3] = 0x18
        self.stack = []
        self.trace = []
        self.tail = []

    def addr(self, f):
        if f in (2,3,4,10,11) or f >= 0x70:
            return f
        return f | ((self.ram[3] & 0x60)<<2)

    def read(self, f):
        a = self.addr(f)
        require(a != 2 and a != 0, "unmodeled PCL/INDF read")
        return self.ram[a]

    def write(self, f, v):
        a = self.addr(f)
        require(a != 2 and a != 0, "unmodeled PCL/INDF write")
        self.ram[a] = v & 255
        if a == 7:
            self.trace.append(v & 255)

    def flag(self, mask, value):
        self.ram[3] = (self.ram[3] & ~mask) | (mask if value else 0)

    def step(self):
        require(0 <= self.pc < len(self.image), "PC outside image")
        x = self.image[self.pc]
        self.pc += 1
        self.cycles += 1
        f = x & 127
        if x == 0:
            return
        if x == 8:
            require(bool(self.stack), "return stack underflow")
            self.pc = self.stack.pop()
            self.cycles += 1
            return
        if x & 0x3800 in (0x2000,0x2800):
            if x & 0x3800 == 0x2000:
                require(len(self.stack)<8, "return stack overflow")
                self.stack.append(self.pc)
                self.max_stack=max(self.max_stack,len(self.stack))
            self.pc = ((self.ram[10] & 0x18)<<8) | (x & 0x7ff)
            self.cycles += 1
            return
        if x & 0x3c00 == 0x3000:
            self.w=x&255
            return
        if x & 0x3f00 == 0x3a00:
            self.w ^= x&255
            self.flag(4,self.w==0)
            return
        if x & 0x3e00 in (0x3c00,0x3e00):
            k=x&255
            old=self.w
            if x&0x3e00==0x3c00:
                result=k-old
                self.flag(1,k>=old)
                self.flag(2,(k&15)>=(old&15))
            else:
                result=old+k
                self.flag(1,result>255)
                self.flag(2,(old&15)+(k&15)>15)
            self.w=result&255
            self.flag(4,self.w==0)
            return
        if x & 0x3c00 in (0x1000,0x1400,0x1800,0x1c00):
            op=x&0x3c00
            mask=1<<(x>>7&7)
            v=self.read(f)
            if op==0x1000:
                self.write(f,v&~mask)
            elif op==0x1400:
                self.write(f,v|mask)
            elif (op==0x1800 and not v&mask) or (op==0x1c00 and v&mask):
                self.pc+=1
                self.cycles+=1
            return
        if x&0x3f80==0x0080:
            self.write(f,self.w)
            return
        if x&0x3f80==0x0180:
            self.write(f,0)
            self.flag(4,True)
            return
        op=x&0x3f00
        require(op in (0x0200,0x0400,0x0500,0x0600,0x0700,0x0800,0x0b00),
                f"unmodeled opcode {x:04x}")
        v=self.read(f)
        if op==0x0200:
            result=v-self.w
            self.flag(1,result>=0)
            self.flag(2,(v&15)>=(self.w&15))
        elif op==0x0400:
            result=v|self.w
        elif op==0x0500:
            result=v&self.w
        elif op==0x0600:
            result=v^self.w
        elif op==0x0700:
            result=v+self.w
            self.flag(1,result>255)
            self.flag(2,(v&15)+(self.w&15)>15)
        elif op==0x0800:
            result=v
        else:
            result=v-1
        result &= 255
        if x&128:
            self.write(f,result)
        else:
            self.w=result
        if op==0x0b00:
            if result==0:
                self.pc+=1
                self.cycles+=1
        else:
            self.flag(4,result==0)

    def execute(self, budget=BUDGET):
        for i in range(budget):
            if i>=budget-32:
                self.tail.append((self.pc,len(self.trace),len(self.stack)))
            self.step()
            require(len(self.trace)<=128,"unexpected repeated output")
        require(not self.stack,"unbalanced return stack")
        # These fixtures end in loop {}; relocated loops use up to three PCs.
        require(len({p for p,_,_ in self.tail})<=3 and
                len({n for _,n,_ in self.tail})==1 and
                all(depth==0 for _,_,depth in self.tail),
                "fixture did not settle in terminal loop")
        return self.trace

def cases():
    helper = """fn trace(x:u8)->u8{write_reg(PORTC,x);x}
fn mix(a:u8,b:u8,c:u8)->u8{a.wrapping_add(b)^c}
fn inc(x:u8)->u8{x.wrapping_add(1)}
"""
    def wrap(body):
        return helper+"fn main(){write_reg(TRISC,0);"+body+"loop{}}"
    rng=random.Random(SEED)
    rows=[]
    for i in range(12):
        a,b,c,d,e=[rng.randrange(256) for _ in range(5)]
        # Python computes byte semantics independently; trace observes evaluation order.
        source=wrap(f"let x:u8=trace({a}).wrapping_sub(mix(trace({b}),inc(trace({c})),trace({d}).wrapping_add(trace({e}))));write_reg(PORTC,x);")
        expected=[a,b,c,d,e,(a-(((b+((c+1)&255))&255)^((d+e)&255)))&255]
        rows.append((f"seeded_{i:02}",source,expected,False))
    rows.extend([
      ("edge_wrap",wrap("let x:u8=trace(0).wrapping_sub(trace(255));write_reg(PORTC,x);"),[0,255,1],False),
      ("deep_live",wrap("let x:u8=trace(1).wrapping_add(trace(2).wrapping_add(trace(3).wrapping_add(inc(trace(4)))));write_reg(PORTC,x);"),[1,2,3,4,11],False),
      ("condition",wrap("if trace(9).wrapping_sub(inc(trace(3)))==5{write_reg(PORTC,77);}else{write_reg(PORTC,99);}"),[9,3,77],False),
      ("paged",wrap("write_reg(PORTB,0);"*400+"let x:u8=trace(10).wrapping_add(inc(trace(5)));write_reg(PORTC,x);"),[10,5,16],True),
    ])
    return rows

def evidence(binary, report):
    binary=Path(binary).resolve(strict=True)
    rows=[]
    with tempfile.TemporaryDirectory(prefix="rustpic-oracle-") as d:
        root=Path(d)
        for target,(flash,_,_) in PROFILES.items():
            for name,source,expected,paged in cases():
                if paged and flash==2048:
                    continue
                src=root/"input.rs"
                out=root/f"{target}-{name}.hex"
                src.write_text(source,encoding="utf-8")
                p=run(binary,src,out,target)
                require(p.returncode==0 and out.is_file(),f"{target}/{name}: {p.stderr.decode(errors='replace')[:500]}")
                raw=out.read_bytes()
                words=load(raw,target)
                require(not paged or len(words)>2048,"page boundary not exercised")
                m=Core(words)
                observed=m.execute()
                require(observed==expected,f"{target}/{name}: expected {expected}, got {observed}")
                rows.append({"target":target,"case":name,"expected_portc_writes":expected,
                    "observed_portc_writes":observed,"words":len(words),"max_stack":m.max_stack,
                    "instruction_budget":BUDGET,"cycles_at_budget":m.cycles,
                    "sha256":hashlib.sha256(raw).hexdigest()})
    result={"schema_version":1,"scope":"independent_limited_instruction_semantics",
        "seed":SEED,"cases_passed":len(rows),"physical_validation":False,"cases":rows}
    Path(report).write_text(json.dumps(result,indent=2)+"\n",encoding="utf-8")
    print(f"{len(rows)} independent instruction-model cases passed")

class OracleTests(unittest.TestCase):
    def test_golden_wrap_and_call(self):
        # MOVLW 0xff; MOVWF 0x20; MOVLW 2; ADDWF 0x20,W;
        # CALL 7; MOVWF PORTC; GOTO 6; RETURN
        m=Core([0x30ff,0x00a0,0x3002,0x0720,0x2007,0x0087,0x2806,8])
        self.assertEqual(m.execute(100),[1])
        self.assertEqual(m.max_stack,1)
    def test_golden_page_and_skip(self):
        image=[0]*2054
        # BSF PCLATH,3; CALL page1:0; BCF PCLATH,3; MOVWF PORTC; GOTO 4
        image[:5]=[0x158a,0x2000,0x118a,0x0087,0x2804]
        image[2048:2054]=[0x3000,0x00a0,0x1c20,0x3042,8,0x2805]
        # BTFSS 0x20,0 does not skip (bit clear), so W=0x42.
        m=Core(image)
        self.assertEqual(m.execute(100),[0x42])
    def test_unknown_and_stack_underflow(self):
        for words in ([0x0063],[8],[0x2000]):
            with self.assertRaises(ValueError):
                Core(words).execute(100)
    def test_fixture_count_and_seed(self):
        self.assertEqual(cases(),cases())
        self.assertEqual(len(cases()),16)

if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("--self-test",action="store_true")
    p.add_argument("--binary")
    p.add_argument("--report")
    a=p.parse_args()
    if a.self_test:
        unittest.main(argv=["verify_expressions"])
    elif a.binary and a.report:
        evidence(a.binary,a.report)
    else:
        p.error("--binary and --report required")
