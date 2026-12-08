"""Independent arithmetic/state audit of RX boundary observations."""
import json, subprocess, sys
from pathlib import Path
CASES={(0,0,1,0),(0,1,3,0),(1,0,1,0),(1,1,1,1)}
REC=[(0,1,6,32,165,2,1),(0,1,4,32,165,2,1),(0,1,4,32,165,2,1),(165,0,0,0,-1,2,1)]
def verify(output):
    seen={}; recovery={}; count=0
    for line in output.splitlines():
        if line.startswith("RX,"):
            wide,fast,lo,hi,frame,t,bit,n,head,errors,rcif,pending,accepted,lost=map(int,line.split(",")[1:])
            key=(wide,fast,lo,hi)
            if key not in CASES or frame not in range(3):
                raise ValueError(("unexpected",key,frame))
            expected_bit=((hi*256+lo if wide else lo)+1)*{(0,0):16,(0,1):4,(1,0):4,(1,1):1}[wide,fast]
            limit=10*expected_bit
            k=(*key,frame)
            if t!=seen.get(k,-2)+2 or t>limit:
                raise ValueError(("boundary",k,t))
            done=int(t==limit)
            total=frame+done
            size=min(total,2)
            expected=(expected_bit,size,0 if size else -1,2 if total==3 else 0,
                      32 if size else 0,1-done,size,int(total==3))
            actual=(bit,n,head,errors,rcif,pending,accepted,lost)
            if actual!=expected:
                raise ValueError((k,t,expected,actual))
            seen[k]=t;count+=1
        elif line.startswith("REC,"):
            wide,fast,lo,hi,stage,*actual=map(int,line.split(",")[1:])
            key=(wide,fast,lo,hi)
            if key not in CASES or stage!=recovery.get(key,-1)+1 or stage not in range(4) or tuple(actual)!=REC[stage]:
                raise ValueError(("recovery",key,stage,actual))
            recovery[key]=stage
    ends={(*key,f):10*((key[2]+256*key[3] if key[0] else key[2])+1)*{(0,0):16,(0,1):4,(1,0):4,(1,1):1}[key[:2]] for key in CASES for f in range(3)}
    if seen!=ends or recovery!={key:3 for key in CASES}:raise ValueError("incomplete RX observations")
    return {"schema_version":1,"scope":"rx_boundary_fifo_oracle","cases":len(CASES),"samples":count,"recovery_samples":16,"physical_validation":False}
if __name__=="__main__":
    run=subprocess.run(["cargo","test","--test","uart_rx_observation","--","--nocapture"],capture_output=True,text=True,check=True,timeout=120)
    result=verify(run.stdout)
    Path(sys.argv[1]).write_text(json.dumps(result,indent=2)+"\n",encoding="utf-8")
    print(result)
