"""Minimal Python agent paying from a Plafond vault (testnet-10).

    AGENT_DOSSIER=/path/to/agent python3 agent_plafond.py kaspatest:qq... 10000000
"""
import os
import sys

from plafond_agent import PlafondError, Vault

to, amount = sys.argv[1], int(sys.argv[2])
with Vault(os.environ["AGENT_DOSSIER"]) as vault:
    s = vault.status()
    print(f"payable now: {s.get('payable_now_sompi')} sompi, cap per payment: {s.get('cap_per_payment_sompi')}")
    try:
        r = vault.pay(to, amount, idempotency_key=f"demo-{to[-8:]}-{amount}")
        print(f"paid {r.amount_sompi} sompi, tx {r.txid}{' (replayed)' if r.replayed else ''}")
    except PlafondError as e:
        print(f"refused: {e.code} ({e.message})")
