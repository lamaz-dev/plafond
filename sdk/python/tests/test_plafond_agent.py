"""Kit tests against a fake MCP server (no network, no Plafond binary)."""

import os
import stat
import sys
import tempfile
import textwrap
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), ".."))
from plafond_agent import PlafondError, Vault  # noqa: E402

FAKE = textwrap.dedent('''\
    #!/usr/bin/env python3
    import json, os, sys
    assert sys.argv[1:] == ["agent-mcp"] and os.environ.get("AGENT_DOSSIER") and "VAULT_PHRASE" not in os.environ
    paid = {}
    for line in sys.stdin:
        m = json.loads(line)
        if "id" not in m:
            continue
        def out(r):
            print(json.dumps({"jsonrpc": "2.0", "id": m["id"], "result": r}), flush=True)
        def tool(body, err=False):
            out({"content": [{"type": "text", "text": json.dumps(body)}], "structuredContent": body, "isError": err})
        if m["method"] == "initialize":
            out({"protocolVersion": "2025-06-18"})
        elif m["params"]["name"] == "plafond_status":
            tool({"ok": True, "cap_per_payment_sompi": 48500000, "payable_now_sompi": 48500000})
        else:
            a = m["params"]["arguments"]
            if a["amount_sompi"] > 48500000:
                tool({"ok": False, "code": "over_vault_cap", "message": "above the vault cap"}, True)
            elif a["idempotency_key"] in paid:
                tool({"ok": True, "status": "already_paid", "replayed": True, "txid": paid[a["idempotency_key"]], "amount_sompi": a["amount_sompi"], "to": a["to"]})
            else:
                paid[a["idempotency_key"]] = "%064x" % (len(paid) + 1)
                tool({"ok": True, "status": "paid", "replayed": False, "txid": paid[a["idempotency_key"]], "amount_sompi": a["amount_sompi"], "to": a["to"]})
''')


class KitTests(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.mkdtemp()
        self.cmd = os.path.join(self.d, "fake-plafond")
        with open(self.cmd, "w") as f:
            f.write(FAKE)
        os.chmod(self.cmd, os.stat(self.cmd).st_mode | stat.S_IEXEC)
        os.environ["VAULT_PHRASE"] = "must-not-reach-the-agent-side"
        self.v = Vault(self.d, command=self.cmd)

    def tearDown(self):
        self.v.close()
        os.environ.pop("VAULT_PHRASE", None)

    def test_status(self):
        self.assertEqual(self.v.status()["cap_per_payment_sompi"], 48500000)

    def test_pay_and_safe_retry(self):
        r1 = self.v.pay("kaspatest:qq", 10_000_000, idempotency_key="order-1")
        r2 = self.v.pay("kaspatest:qq", 10_000_000, idempotency_key="order-1")
        self.assertEqual(r1.txid, r2.txid)
        self.assertFalse(r1.replayed)
        self.assertTrue(r2.replayed)

    def test_refusal_carries_code_and_key(self):
        with self.assertRaises(PlafondError) as c:
            self.v.pay("kaspatest:qq", 60_000_000, idempotency_key="order-2")
        self.assertEqual(c.exception.code, "over_vault_cap")
        self.assertEqual(c.exception.idempotency_key, "order-2")

    def test_invalid_amount_never_sent(self):
        for bad in (0, -1, 1.5, True):
            with self.assertRaises(PlafondError):
                self.v.pay("kaspatest:qq", bad)


if __name__ == "__main__":
    unittest.main()
