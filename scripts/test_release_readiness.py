import tempfile
import unittest
from pathlib import Path
from release_readiness import evaluate, read_ledger, GATES

SHA="a"*40
def fixture(status="pending"):
    return {"schema_version":1,"candidate_commit":SHA,"gates":{
        k:{"status":status,"reviewer_role":"","evidence_refs":[],"note":""} for k in GATES}}
class GateTests(unittest.TestCase):
    def test_all_pending(self):
        r=evaluate(fixture(),SHA)
        self.assertEqual(r["blocked_or_pending"],GATES)
        self.assertFalse(r["ledger_structurally_complete"])
        self.assertFalse(r["publication_authorized"])
    def test_wrong_commit_and_missing_gate(self):
        with self.assertRaises(ValueError): evaluate(fixture(),"b"*40)
        f=fixture();del f["gates"]["bench"]
        with self.assertRaises(ValueError): evaluate(f,SHA)
    def test_no_evidence_no_pass(self):
        with self.assertRaises(ValueError): evaluate(fixture("reviewed_pass"),SHA)
    def test_complete_is_not_authenticity_or_permission(self):
        f=fixture("reviewed_pass")
        for g in f["gates"].values():
            g.update(reviewer_role="test fixture",evidence_refs=["fixture"],note="synthetic test only")
        r=evaluate(f,SHA)
        self.assertTrue(r["ledger_structurally_complete"])
        self.assertFalse(r["evidence_authenticity_verified"])
        self.assertFalse(r["publication_authorized"])
    def test_duplicate_json_rejected(self):
        with tempfile.TemporaryDirectory() as d:
            p=Path(d)/"ledger.json";p.write_text('{"x":1,"x":2}')
            with self.assertRaises(ValueError): read_ledger(p)
if __name__=="__main__": unittest.main()
