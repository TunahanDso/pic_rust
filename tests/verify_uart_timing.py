"""Independent expected 8N1 boundary model, not physical timing validation."""
import json
import subprocess
import sys
from pathlib import Path

CASES=((0,0,1,0),(0,0,3,0),(0,1,1,0),(0,1,3,0),
       (1,0,1,0),(1,0,1,1),(1,1,1,0),(1,1,1,1))
def verify(output):
    seen={}
    count=0
    for line in output.splitlines():
        if not line.startswith("UART,"):
            continue
        wide,fast,lo,hi,t,bit,level,txif,trmt,n,rejected,last,start,end=map(int,line.split(",")[1:])
        key=(wide,fast,lo,hi)
        if key not in CASES:
            raise ValueError(("unexpected",key))
        expected_bit=((hi*256+lo if wide else lo)+1)*{(0,0):16,(0,1):4,(1,0):4,(1,1):1}[wide,fast]
        prev=seen.get(key,-1)
        if t!=prev+(1 if prev<5 else 2) or t>20*expected_bit+3:
            raise ValueError(("boundary",key,t,prev))
        frame=10*expected_bit
        done=min(2,t//frame)
        if t==0 or done==2:
            pin=1
        else:
            byte=(0xa5,0x5a)[done]
            index=(t%frame)//expected_bit
            pin=([0]+[(byte>>i)&1 for i in range(8)]+[1])[index]
        expected=(expected_bit,pin,int(t<3 or t>=frame),int(t==0 or done==2),
                  done,int(t>=5),(-1,0xa5,0x5a)[done],
                  15+(done-1)*frame if done else 0,15+done*frame if done else 0)
        actual=(bit,level,txif,trmt,n,rejected,last,start,end)
        if actual!=expected:
            raise ValueError((key,t,expected,actual))
        seen[key]=t
        count+=1
    expected_ends={key:20*((key[2]+256*key[3] if key[0] else key[2])+1)*{(0,0):16,(0,1):4,(1,0):4,(1,1):1}[key[:2]]+3 for key in CASES}
    if seen!=expected_ends:
        raise ValueError(("incomplete matrix",seen))
    return {"schema_version":1,"scope":"uart_tx_boundary_observations","cases":len(seen),"samples":count,"physical_validation":False}
if __name__=="__main__":
    run=subprocess.run(["cargo","test","--test","uart_observation","--","--nocapture"],capture_output=True,text=True,check=True,timeout=120)
    result=verify(run.stdout)
    Path(sys.argv[1]).write_text(json.dumps(result,indent=2)+"\n",encoding="utf-8")
    print(result)
