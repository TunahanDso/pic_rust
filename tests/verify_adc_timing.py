"""Independent arithmetic audit of actual ADC boundary observations.
No physical acquisition or analog circuit model.
"""
import json
import subprocess
import sys
from pathlib import Path
from itertools import product

def verify(stdout):
    seen={}
    samples=0
    codes=(-1,0,1,255,256,511,512,1023)
    wanted=set(product(range(4),(1,2),(0,1),codes))
    for line in stdout.splitlines():
        if not line.startswith("ADC,"):
            continue
        channel,clock,right,code,t,go,flag,hi,lo,pending,cycles=map(int,line.split(",")[1:])
        key=(channel,clock,right,code)
        if key not in wanted:
            raise ValueError(("unexpected case",key))
        duration={1:22,2:88}[clock]
        if t!=seen.get(key,-1)+1 or not 0<=t<=duration+3:
            raise ValueError(("missing/duplicate/out-of-range sample",key,t))
        completed=code>=0 and t>=duration
        packed=(code if right else code*64) if completed else 0
        expected=(int(t>0 and not completed),int(completed),packed//256,packed%256,
                  int(code>=0 and 0<t<duration),12+t)
        actual=(go,flag,hi,lo,pending,cycles)
        if actual!=expected:
            raise ValueError((key,t,expected,actual))
        seen[key]=t
        samples+=1
    if seen!={key:{1:22,2:88}[key[1]]+3 for key in wanted}:
        raise ValueError("incomplete ADC matrix")
    return {"schema_version":1,"scope":"independent_adc_instruction_boundary_oracle",
            "cases":len(seen),"samples":samples,"physical_validation":False}

def main():
    run=subprocess.run(["cargo","test","--test","adc_observation","--","--nocapture"],
                       capture_output=True,text=True,check=True,timeout=120)
    result=verify(run.stdout)
    Path(sys.argv[1]).write_text(json.dumps(result,indent=2)+"\n",encoding="utf-8")
    print(result)
if __name__=="__main__":
    main()
