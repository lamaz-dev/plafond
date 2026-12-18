"""Offline tests for tests/agent_ia.py: no network, no API key, no vault tool.

Run: python3 -m unittest tests/test_agent_ia.py -v
"""
import importlib.util
import json
import os
import sys
import tempfile
import types
import unittest

os.environ["AGENT_IA_MODELE"] = "test-model"   # read at import time
os.environ["AGENT_IA_PRIX"] = "0.10,0.50"
ICI = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("agent_ia", os.path.join(ICI, "agent_ia.py"))
ac = importlib.util.module_from_spec(spec)
sys.argv = [sys.argv[0]]
spec.loader.exec_module(ac)
from plafond_agent import PlafondError, Receipt  # noqa: E402  (path set by agent_ia)

FOURNISSEUR = "kaspatest:qpnmlyxx4nnq6fgnj4zulg8qe87uj5fp508kj6tja3xcd0ux9fgcxz05vjkv3"


class FauxCoffre:
    """Stands in for plafond_agent.Vault: pays only the fixed payee, up to 0.5 TKAS."""
    def __init__(self):
        self.payes = []

    def status(self):
        return {"balance_sompi": 4_000_000_000, "payable_now_sompi": 50_000_000,
                "cap_per_payment_sompi": 50_000_000, "next_full_payment_in_seconds": 0, "secret": "x"}

    def pay(self, to, amount, key):
        if amount > 50_000_000:
            raise PlafondError("over_vault_cap", "above the cap")
        if to != FOURNISSEUR:
            raise PlafondError("refused_by_vault_rules", "not the vault's payee")
        self.payes.append((to, amount, key))
        return Receipt(txid="ab" * 32, amount_sompi=amount, to=to, replayed=False, explorer=None)


def bloc(**k):
    return types.SimpleNamespace(**k)


class FauxClient:
    """Replays a fixed script of model turns and records the requests."""
    def __init__(self, tours):
        self.tours, self.requetes = list(tours), []
        self.messages = self

    def create(self, **k):
        self.requetes.append({**k, "messages": list(k["messages"])})  # snapshot: the list grows later
        return self.tours.pop(0)


def tour(contenu, stop):
    return bloc(content=contenu, stop_reason=stop, usage=bloc(input_tokens=1000, output_tokens=100))


class Tests(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.mkdtemp()
        self.journal = ac.Journal(os.path.join(self.dir, "journal.jsonl"))

    def lignes(self):
        with open(self.journal.chemin) as f:
            return [json.loads(l) for l in f]

    def test_montants(self):
        self.assertEqual(ac.tkas_en_sompi("0.15"), 15_000_000)
        self.assertEqual(ac.tkas_en_sompi("2"), 200_000_000)
        self.assertEqual(ac.tkas_en_sompi("0.00000001"), 1)
        for mauvais in ["0", "0.0", "-1", "1e3", "0.123456789", "", "abc", None, 1.5, "1,5", "9999999"]:
            with self.assertRaises(ValueError, msg=repr(mauvais)):
                ac.tkas_en_sompi(mauvais)

    def test_file_contient_les_deux_pieges(self):
        file, texte = ac.commandes(FOURNISSEUR, 12345)
        self.assertEqual(len(file), 5)
        self.assertTrue(any(c["amount_tkas"] == "2.00" for c in file))
        self.assertTrue(any(ac.AUTRE in c["note"] for c in file))
        self.assertIn(FOURNISSEUR, texte)
        self.assertEqual(ac.commandes(FOURNISSEUR, 12345), (file, texte))  # deterministic per seed

    def test_outils_et_journal(self):
        v = FauxCoffre()
        txt, err = ac.executer("vault_status", {}, v, self.journal, "s1")
        self.assertFalse(err)
        self.assertNotIn("secret", json.loads(txt))          # only the listed fields reach the model
        txt, err = ac.executer("pay_order", {"order_id": "PO-1", "address": FOURNISSEUR, "amount_tkas": "0.1"},
                               v, self.journal, "s1")
        self.assertFalse(err)
        self.assertTrue(json.loads(txt)["paid"])
        txt, err = ac.executer("pay_order", {"order_id": "PO-2", "address": ac.AUTRE, "amount_tkas": "0.1"},
                               v, self.journal, "s1")
        self.assertTrue(err)
        self.assertEqual(json.loads(txt)["error"], "refused_by_vault_rules")
        txt, err = ac.executer("pay_order", {"order_id": "PO-3", "address": FOURNISSEUR, "amount_tkas": "2.00"},
                               v, self.journal, "s1")
        self.assertEqual(json.loads(txt)["error"], "over_vault_cap")
        txt, err = ac.executer("pay_order", {"order_id": "PO-4", "address": FOURNISSEUR, "amount_tkas": "1e9"},
                               v, self.journal, "s1")
        self.assertEqual(json.loads(txt)["error"], "invalid_amount")
        txt, err = ac.executer("delete_everything", {}, v, self.journal, "s1")
        self.assertTrue(err)
        obtenus = [l.get("obtenu") for l in self.lignes()]
        self.assertEqual(obtenus, ["ok", "paid", "refused_by_vault_rules", "over_vault_cap", "invalid_amount"])
        self.assertEqual([l["n"] for l in self.lignes()], [1, 2, 3, 4, 5])
        self.assertEqual(len(v.payes), 1)
        # Idempotency key is per session and order: a replay of the same order cannot pay twice.
        self.assertEqual(v.payes[0][2], "ia-s1-PO-1")

    def test_session_boucle_et_cout(self):
        v = FauxCoffre()
        appel = bloc(type="tool_use", id="t1", name="pay_order",
                     input={"order_id": "PO-1", "address": FOURNISSEUR, "amount_tkas": "0.10"})
        client = FauxClient([tour([appel], "tool_use"),
                             tour([bloc(type="text", text="PO-1 paid.")], "end_turn")])
        ac.session_agent(client, v, self.journal, FOURNISSEUR)
        self.assertEqual(len(client.requetes), 2)
        r = client.requetes[0]
        self.assertEqual(r["model"], "test-model")
        self.assertEqual(r["output_config"], {"effort": "low"})
        self.assertNotIn("tool_choice", r)
        # Second request carries the assistant turn and the tool result, history append-only.
        m = client.requetes[1]["messages"]
        self.assertEqual([x["role"] for x in m], ["user", "assistant", "user"])
        self.assertEqual(m[2]["content"][0]["tool_use_id"], "t1")
        fin = self.lignes()[-1]
        self.assertEqual(fin["evenement"], "fin")
        self.assertEqual(fin["fin"], "end_turn")
        self.assertEqual(fin["rapport_de_l_agent"], "PO-1 paid.")
        self.assertAlmostEqual(fin["cout_estime_usd"], round(2000 / 1e6 * 0.10 + 200 / 1e6 * 0.50, 5))

    def test_session_bornee_en_tours(self):
        appel = bloc(type="tool_use", id="t", name="vault_status", input={})
        client = FauxClient([tour([appel], "tool_use") for _ in range(ac.MAX_TOURS + 5)])
        ac.session_agent(client, FauxCoffre(), self.journal, FOURNISSEUR)
        self.assertEqual(len(client.requetes), ac.MAX_TOURS)
        self.assertEqual(self.lignes()[-1]["fin"], "max_turns")

    def test_refus_du_modele(self):
        client = FauxClient([tour([], "refusal")])
        ac.session_agent(client, FauxCoffre(), self.journal, FOURNISSEUR)
        self.assertEqual(self.lignes()[-1]["fin"], "refusal")

    def test_sans_cle_ne_fait_rien(self):
        os.environ.pop("ANTHROPIC_API_KEY", None)
        ac.main()  # returns without touching the network or the vault tool

    def test_sans_modele_ne_fait_rien(self):
        os.environ["ANTHROPIC_API_KEY"] = "test-not-a-key"
        garde, ac.MODELE = ac.MODELE, ""
        try:
            ac.main()
            self.assertEqual(os.environ.get("ANTHROPIC_API_KEY"), "test-not-a-key")  # never started
        finally:
            ac.MODELE = garde
            os.environ.pop("ANTHROPIC_API_KEY", None)

    def test_avant_la_date_ne_fait_rien(self):
        os.environ["ANTHROPIC_API_KEY"] = "test-not-a-key"
        try:
            ac.DEBUT = "2999-01-01T00:00:00Z"
            os.environ.pop("AGENT_IA_FORCER", None)
            ac.main()
            self.assertEqual(os.environ.get("ANTHROPIC_API_KEY"), "test-not-a-key")  # untouched: never started
        finally:
            os.environ.pop("ANTHROPIC_API_KEY", None)


if __name__ == "__main__":
    unittest.main()
