"""Independent generated ISR HEX test: injected boundary event, not timer model."""
import argparse
import copy
import hashlib
import json
import tempfile
from pathlib import Path
from verify_expressions import load
from verify_interrupt_context import InterruptFixture, ENTER, LEAVE
from verify_profiles import run, require

def evidence(binary, report):
    root=Path(__file__).resolve().parent.parent
    source=root/"examples/timer2_interrupt/main.rs"
    with tempfile.TemporaryDirectory() as tmp:
        out=Path(tmp)/"interrupt.hex"
        proc=run(Path(binary).resolve(strict=True),source,out,"pic16f887")
        require(proc.returncode==0 and out.is_file(), "interrupt fixture compile failed")
        raw=out.read_bytes()
    image=load(raw,"pic16f887",interrupt=True)
    reset=image[0]&0x7ff
    require(image[4:12]==ENTER and image[reset-7:reset]==LEAVE,"unexpected context sequence")
    require(image[12]==0x108c,"missing Timer2 flag clear")
    m=InterruptFixture(image)
    snapshots=[]
    for _ in range(400):
        if m.ram[11]&0xc0==0xc0:
            snapshots.append(copy.deepcopy(m))
        m.step()
    require(m.trace==[1] and m.ram[0x8c]&2 and len(snapshots)>30,"foreground/enable behavior failed")
    # First 64 enabled boundaries span main calculation and user call.
    checked=0
    stack_depths=set()
    for s in snapshots[:64]:
        before=(s.pc,s.w,s.ram[3],s.ram[10],s.stack.copy(),s.ram[0x20:0x60].copy(),s.ram[0x70:0x7d].copy())
        stack_depths.add(len(s.stack))
        s.ram[0x0c]|=2
        s.ram[11]&=0x7f
        s.stack.append(s.pc);s.pc=4
        for _ in range(100):
            returning=s.image[s.pc]==9
            s.step()
            if returning:
                break
        else:
            raise ValueError("ISR did not return")
        after=(s.pc,s.w,s.ram[3],s.ram[10],s.stack,s.ram[0x20:0x60],s.ram[0x70:0x7d])
        require(before==after,"context corruption")
        require(s.ram[8]==1 and s.ram[0x0c]&2==0 and s.ram[11]&0x80,"ISR output/flag/return")
        for _ in range(400):s.step()
        require(s.trace==[1] and not s.stack,"foreground changed after ISR")
        checked+=1
    require(1 in stack_depths,"no injection inside user call")
    Path(report).write_text(json.dumps({"schema_version":1,"target":"pic16f887","sha256":hashlib.sha256(raw).hexdigest(),
        "boundaries_passed":checked,"stack_depths":sorted(stack_depths),"physical_validation":False,
        "scope":"abstract_timer2_event_generated_hex"},indent=2)+"\n")
    print(f"{checked} generated interrupt boundaries passed")

if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("--binary",required=True)
    p.add_argument("--report",required=True)
    a=p.parse_args()
    evidence(a.binary,a.report)
