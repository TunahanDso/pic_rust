"""Independent, deliberately limited PIC16 instruction/peripheral test model.
Not a cycle-accurate MSSP, electrical, or silicon simulator.
"""
import sys
from pathlib import Path

def load(path):
    data = {}
    eof = False
    for line in Path(path).read_text().splitlines():
        assert line.startswith(":") and not eof
        b = bytes.fromhex(line[1:])
        assert len(b) == b[0] + 5 and sum(b) % 256 == 0
        addr = int.from_bytes(b[1:3], "big")
        if b[3] == 1:
            assert b[0] == 0 and addr == 0
            eof = True
        else:
            assert b[3] == 0
            for i, value in enumerate(b[4:-1]):
                assert addr+i not in data
                data[addr+i] = value
    assert eof and len(data) % 2 == 0
    words = {a//2: data[a] | data[a+1]<<8 for a in data if a%2==0}
    assert all(w <= 0x3fff for w in words.values())
    assert words.pop(0x2007) == 0x23e1
    assert words.pop(0x2008) == 0x3fff
    assert set(words) == set(range(len(words))) and len(words) <= 2048
    return [words[i] for i in range(len(words))]

class LCD:
    def __init__(self):
        self.last = 0
        self.mode4 = False
        self.pending = None
        self.cells = {}
        self.addr = 0
        self.clear_events = []
    def expander(self, x, cycle):
        falling = self.last & 4 and not x & 4
        self.last = x
        if not falling: return
        nib = x >> 4
        if not self.mode4:
            if nib == 2:
                self.mode4 = True
            return
        if self.pending is None:
            self.pending = (nib, x&1)
            return
        hi, rs = self.pending
        self.pending = None
        assert rs == x&1
        value = hi<<4 | nib
        if rs:
            self.cells[self.addr] = chr(value)
            self.addr += 1
        elif value == 1:
            self.clear_events.append((cycle,self.lines()))
            self.cells.clear()
            self.addr = 0
        elif value & 128:
            self.addr = value & 127
    def lines(self):
        return tuple("".join(self.cells.get(start+i," ") for i in range(16)).rstrip() for start in (0,64))

class CPU:
    def __init__(self, words, keys=""):
        self.words = words
        self.ram = [0]*512
        self.ram[0x88] = 255
        self.ram[0x87] = 255
        self.ram[3] = 0x18
        self.w = self.pc = self.cycles = 0
        self.stack = []
        self.keys = keys
        self.lcd = LCD()
        self.trans = None
        self.port_events = []
        self.directions = []
    def address(self, f):
        if f in (3,10,11) or f >= 0x70: return f
        return f | ((self.ram[3] >> 5 & 3) << 7)
    def read(self, f):
        a = self.address(f)
        if a == 8:
            tris = self.ram[0x88]
            val = self.ram[8] & ~tris
            t = self.cycles - 180000
            if t >= 0 and t//130000 < len(self.keys) and t%130000 < 65000:
                key = self.keys[t//130000]
                layout = ("123/","456X","789-","*0#+")
                for row, line in enumerate(layout):
                    if key in line:
                        col = 1<<line.index(key)
                        if not tris & col and val & col:
                            val |= (16<<row) & tris
            return val
        return self.ram[a]
    def write(self, f, v):
        a = self.address(f)
        v &= 255
        self.ram[a] = v
        if a == 8:
            self.port_events.append((self.cycles,v))
        elif a == 0x88:
            self.directions.append(v)
        elif a == 0x91:
            if v & 1:
                assert self.trans is None
                self.trans = []
            elif v & 4:
                assert self.trans is not None and len(self.trans)==2
                assert self.trans[0]==0x70
                self.lcd.expander(self.trans[1],self.cycles)
                self.trans = None
            self.ram[a] = 0
            self.ram[0x0c] |= 8
        elif a == 0x13:
            assert self.trans is not None
            self.trans.append(v)
            self.ram[0x0c] |= 8
    def flag(self, mask, value):
        self.ram[3] = (self.ram[3] & ~mask) | (mask if value else 0)
    def step(self):
        x = self.words[self.pc]
        self.pc += 1
        self.cycles += 1
        f = x & 127
        if x == 0: return
        if x == 8:
            self.pc = self.stack.pop(); self.cycles += 1; return
        if x & 0x3800 in (0x2000,0x2800):
            if x & 0x3800 == 0x2000:
                assert len(self.stack)<8
                self.stack.append(self.pc)
            self.pc=x&0x7ff; self.cycles+=1; return
        if x & 0x3c00 == 0x3000:
            self.w=x&255; return
        if x & 0x3f00 == 0x3a00:
            self.w ^= x&255; self.flag(4,self.w==0); return
        if x & 0x3e00 in (0x3c00,0x3e00):
            k=x&255; old=self.w
            if x&0x3e00==0x3c00: # SUBLW: literal minus W
                result=k-old
                self.flag(1,k>=old)
                self.flag(2,(k&15)>=(old&15))
            else: # ADDLW: W plus literal
                result=old+k
                self.flag(1,result>255)
                self.flag(2,(old&15)+(k&15)>15)
            self.w=result&255
            self.flag(4,self.w==0)
            return
        if x & 0x3c00 in (0x1000,0x1400,0x1800,0x1c00):
            op=x&0x3c00; mask=1<<(x>>7&7); v=self.read(f)
            if op==0x1000: self.write(f,v&~mask)
            elif op==0x1400: self.write(f,v|mask)
            elif (op==0x1800 and not v&mask) or (op==0x1c00 and v&mask):
                self.pc+=1; self.cycles+=1
            return
        if x&0x3f80==0x0080:
            self.write(f,self.w); return
        if x&0x3f80==0x0180:
            self.write(f,0); self.flag(4,True); return
        op=x&0x3f00; v=self.read(f)
        if op==0x0200:
            result=v-self.w; self.flag(1,result>=0)
        elif op==0x0400: result=v|self.w
        elif op==0x0500: result=v&self.w
        elif op==0x0600: result=v^self.w
        elif op==0x0700:
            result=v+self.w; self.flag(1,result>255)
        elif op==0x0800: result=v
        elif op==0x0b00: result=v-1
        else: raise AssertionError(f"unimplemented opcode {x:04x}")
        result &= 255
        if x&128: self.write(f,result)
        else: self.w=result
        if op==0x0b00:
            if result==0: self.pc+=1; self.cycles+=1
        else: self.flag(4,result==0)
    def until(self, predicate, budget):
        stop=self.cycles+budget
        while self.cycles<stop:
            self.step()
            if predicate(self): return
        raise AssertionError(f"cycle budget exceeded at PC {self.pc}, LCD {self.lcd.lines()}")

def main(directory):
    path=Path(directory)
    def cpu(name,keys=""):
        return CPU(load(path/(name+".hex")),keys)
    c=cpu("arithmetic")
    c.until(lambda x:x.ram[8]==1,10000)
    print("arithmetic: 12+56 -> correct GPIO branch")
    c=cpu("blink")
    c.until(lambda x:len(x.port_events)>=4,1200000)
    times=[t for t,v in c.port_events if t>20]
    assert len(times)>=3 and all(498000<y-x<502000 for x,y in zip(times,times[1:]))
    print("blink: half-period within 498-502 ms in instruction model")
    c=cpu("keypad_scan")
    c.until(lambda x:247 in x.directions,100000)
    assert {254,253,251,247}.issubset(c.directions)
    assert all(v in (255,254,253,251,247) for v in c.directions)
    print("keypad: one driven column")
    c=cpu("lcd")
    c.until(lambda x:x.lcd.lines()[0]=="RUSTPIC",200000)
    print("LCD: RUSTPIC")
    for keys, expected in [("12*56#",("12*56#","68")),("99*99#",("99*99#","198")),("0*0#",("0*0#","0")),("356",("MAX 2 DIGITS","")),("*",("INVALID INPUT","")),("12##",("INVALID INPUT",""))]:
        c=cpu("calculator",keys)
        c.until(lambda x:x.lcd.lines()==expected,2000000)
        shown=c.cycles
        # Verify actual reset after result and one warning, in addition to text.
        if keys in ("12*56#","356"):
            c.until(lambda x:x.lcd.lines()==("",""),3500000)
            elapsed=c.cycles-shown
            target=3000000 if keys=="12*56#" else 1000000
            assert target-10000<=elapsed<=target+30000,elapsed
        print(f"calculator {keys!r}: {expected}")
if __name__=="__main__":
    main(sys.argv[1])
