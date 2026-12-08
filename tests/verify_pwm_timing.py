"""Independent closed-form oracle for observed F887 Timer2/PWM samples.
No silicon timing claim: instruction-boundary, NOP-only steady configuration.
"""
import csv
import json
import subprocess
import sys
from pathlib import Path

def main():
    result = subprocess.run(["cargo", "test", "--test", "pwm_observation", "--", "--nocapture"],
                            capture_output=True, text=True, check=True, timeout=120)
    counts = {}
    for line in result.stdout.splitlines():
        if not line or not line[0].isdigit() or "," not in line:
            continue
        bits, pr, post, t, counter, flag, period, a, b, pins, cycles = next(csv.reader([line]))
        bits, pr, post, t, counter, flag, period, pins, cycles = map(int, (bits,pr,post,t,counter,flag,period,pins,cycles))
        scale = (1,4,16,16)[bits]
        p = (pr+1)*scale
        phase = t % p
        # Duty codes 7 and 9, latched at the first period boundary.
        qa, qb = (min(7*scale,4*p), min(9*scale,4*p)) if t >= p else (0,0)
        expected = (phase//scale, 2 if t >= p*post else 0, p, qa/4, qb/4,
                    (4 if phase*4 < qa else 0) | (2 if phase*4 < qb else 0), t+15)
        actual = (counter,flag,period,float(a),float(b),pins,cycles)
        if actual != expected:
            raise AssertionError((bits,pr,post,t,expected,actual))
        key = (bits,pr,post)
        if t != counts.get(key,0)+1:
            raise AssertionError("missing or duplicate observation")
        counts[key] = t
    expected_counts = {(bits,pr,post):(pr+1)*(1,4,16,16)[bits]*(post+2)
                       for bits in range(4) for pr in (0,3,9,31) for post in (1,3,16)}
    if counts != expected_counts:
        raise AssertionError("incomplete matrix")
    report = {"scope":"instruction_boundary_model_only","cases":len(counts),
              "samples":sum(counts.values()),"physical_validation":False}
    Path(sys.argv[1]).write_text(json.dumps(report,indent=2)+"\n")
    print(report)

if __name__ == "__main__":
    main()
