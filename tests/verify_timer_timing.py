"""Independent closed-form checks of Timer0 and Timer1 observation streams.
Instruction boundary model only, not physical silicon timing.
"""
import json
import subprocess
import sys
from pathlib import Path

def main():
    run=subprocess.run(["cargo","test","--test","timer_observation","--","--nocapture"],
                       capture_output=True,text=True,check=True,timeout=120)
    seen={}
    for line in run.stdout.splitlines():
        if not line or not line[0].isdigit() or "," not in line:
            continue
        timer,config,t,counter,flag,cycles=map(int,line.split(","))
        key=(timer,config)
        if timer==0 and 0<=config<=8:
            divisor=1 if config==8 else 2<<config
            elapsed=max(0,t-2)//divisor
            expected=((254+elapsed)%256,4 if elapsed>=2 else 0,6+t)
            first,last=0,3*divisor+3
        elif timer==1 and 0<=config<=3:
            divisor=1<<config
            elapsed=t//divisor
            expected=((65534+elapsed)%65536,1 if elapsed>=2 else 0,5+t)
            first,last=1,3*divisor+1
        else:
            raise AssertionError("unexpected timer configuration")
        if t!=seen.get(key,first-1)+1 or t>last:
            raise AssertionError(("missing/duplicate sample",key,t))
        if (counter,flag,cycles)!=expected:
            raise AssertionError((key,t,expected,(counter,flag,cycles)))
        seen[key]=t
    wanted={(0,b):3*(1 if b==8 else 2<<b)+3 for b in range(9)}
    wanted.update({(1,b):3*(1<<b)+1 for b in range(4)})
    if seen!=wanted:
        raise AssertionError("incomplete matrix")
    report={"schema_version":1,"scope":"instruction_boundary_internal_clock_only",
            "cases":len(seen),"samples":sum(v+(k[0]==0) for k,v in seen.items()),
            "physical_validation":False}
    Path(sys.argv[1]).write_text(json.dumps(report,indent=2)+"\n")
    print(report)
if __name__=="__main__":
    main()
