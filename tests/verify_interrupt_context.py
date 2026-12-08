"""Independent golden-word ISR leaf-context fixture; not a hardware latency model."""
import unittest
from verify_expressions import Core

ENTER=[0x00fd,0x0e03,0x00fe,0x080a,0x00ff,0x018a,0x1283,0x1303]
# Deliberately alter flags (CLRF), W and PCLATH. No shared scratch or calls.
BODY=[0x305a,0x00a0,0x01a1,0x3018,0x008a]
LEAVE=[0x087f,0x008a,0x0e7e,0x0083,0x0efd,0x0e7d,0x0009]

class InterruptFixture(Core):
    def step(self):
        word=self.image[self.pc]
        if word==9:
            if not self.stack:
                raise ValueError("empty stack")
            self.pc=self.stack.pop()
            self.ram[11]|=128
            self.cycles+=2
        elif word&0x3f00==0x0e00:
            value=self.read(word&127)
            result=((value&15)<<4)|(value>>4)
            if word&128:
                self.write(word&127,result)
            else:
                self.w=result
            self.pc+=1
            self.cycles+=1
        else:
            super().step()

class ContextTests(unittest.TestCase):
    def test_golden_context_matrix(self):
        image=[0]*8192
        code=ENTER+BODY+LEAVE
        image[4:4+len(code)]=code
        for bank in range(4):
            for page in range(4):
                for flags in range(8):
                    for w in (0,1,128,255):
                        m=InterruptFixture(image)
                        resume=0x100+page*2048
                        status=0x18|(bank<<5)|flags
                        pclath=(page<<3)|5
                        m.ram[3]=status
                        m.ram[10]=pclath
                        m.ram[11]=0x25
                        m.w=w
                        m.ram[0x70:0x7d]=[i^0xa5 for i in range(0x70,0x7d)]
                        scratch=m.ram[0x70:0x7d].copy()
                        # Abstract hardware entry with GIE already cleared.
                        m.stack=[0x42,resume]
                        m.pc=4
                        for _ in code:
                            m.step()
                        self.assertEqual((m.pc,m.w,m.ram[3],m.ram[10],m.ram[11]),(resume,w,status,pclath,0xa5))
                        self.assertEqual(m.stack,[0x42])
                        self.assertEqual(m.ram[0x70:0x7d],scratch)
                        self.assertEqual(m.ram[0x20],0x5a)
if __name__=="__main__":
    unittest.main()
