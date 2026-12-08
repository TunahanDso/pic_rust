"""Evaluate a human-reviewed release evidence ledger. Offline, no publication.
A passing report means the ledger is structurally complete, NOT that evidence is authentic.
"""
import argparse
import json
import re
import sys
from pathlib import Path

GATES = ["ci","install","gui","safety","bench","pilot","rights","commerce","trust"]
LIMIT = 256 * 1024
STATUSES = {"pending", "blocked", "reviewed_pass"}
def require(ok, msg):
    if not ok:
        raise ValueError(msg)

def read_ledger(path):
    with Path(path).open("rb") as f:
        raw=f.read(LIMIT+1)
    require(len(raw)<=LIMIT,"ledger too large")
    def unique(pairs):
        d={}
        for key,value in pairs:
            require(key not in d,"duplicate JSON key")
            d[key]=value
        return d
    return json.loads(raw, object_pairs_hook=unique)

def evaluate(data, commit):
    require(isinstance(commit,str) and re.fullmatch(r"[0-9a-f]{40}",commit),"invalid expected commit")
    require(isinstance(data,dict) and set(data)=={"schema_version","candidate_commit","gates"},"invalid ledger fields")
    require(type(data["schema_version"]) is int and data["schema_version"]==1,"unsupported schema")
    require(data["candidate_commit"]==commit,"ledger is for a different commit")
    require(isinstance(data["gates"],dict) and set(data["gates"])==set(GATES),"missing or unknown gates")
    blockers=[]
    for name in GATES:
        g=data["gates"][name]
        require(isinstance(g,dict) and set(g)=={"status","reviewer_role","evidence_refs","note"},"invalid gate "+name)
        require(isinstance(g["status"],str) and g["status"] in STATUSES,"invalid status "+name)
        require(isinstance(g["reviewer_role"],str) and len(g["reviewer_role"])<=120,"invalid reviewer role")
        require(isinstance(g["note"],str) and len(g["note"])<=2000,"invalid note")
        refs=g["evidence_refs"]
        require(isinstance(refs,list) and len(refs)<=20 and all(isinstance(x,str) and 0<len(x)<=500 and x.strip()==x for x in refs),"invalid refs")
        if g["status"]=="reviewed_pass":
            require(g["reviewer_role"].strip() and refs and g["note"].strip(),"reviewed gate requires role, evidence and note")
        else:
            blockers.append(name)
    return {"candidate_commit":commit,"ledger_structurally_complete":not blockers,"blocked_or_pending":blockers,
            "evidence_authenticity_verified":False,"publication_authorized":False}

def main():
    p=argparse.ArgumentParser()
    p.add_argument("--ledger",required=True)
    p.add_argument("--commit",required=True)
    p.add_argument("--require-complete",action="store_true")
    a=p.parse_args()
    try:
        result=evaluate(read_ledger(a.ledger),a.commit)
    except (OSError,ValueError,TypeError) as e:
        print(f"Invalid release ledger: {e}",file=sys.stderr)
        return 2
    print(json.dumps(result,indent=2))
    return 1 if a.require_complete and not result["ledger_structurally_complete"] else 0
if __name__=="__main__":
    sys.exit(main())
