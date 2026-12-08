#!/usr/bin/env python3
"""Public campaign: several AI-agent stand-ins pay through the MCP server, each from its own
core v0.11 vault with a fixed payee, on Kaspa testnet-10 (automated by Plafond, test coins only).

Every agent runs its own `vault-cli agent-mcp` process (through the Python kit, exactly as an AI
agent's MCP client would) and mixes:
  pay           a normal payment to the fixed payee          expected: paid
  too_fast      a payment before the vault's rate allows it   expected: not_yet_available
  over_cap      a payment above the per-payment cap           expected: over_vault_cap
  other_payee   a payment to an address the MCP allow list    expected: refused_by_vault_rules
                accepts but the vault's script does not
  unknown_payee a payment to an address not on the list       expected: payee_not_allowed
  replay        the last paid request again, same key          expected: already_paid (nothing paid twice)
  key_reuse     the last key with another amount               expected: idempotency_key_reused
These refusals come from the tool (the MCP server and the vault's local rules). Refusals by the
network itself are made at the end of each run by `vault-cli campagne` on the same vaults (forced
past the tool): see journal-reseau.jsonl in each agent's folder.

Any request other than `pay` that ends `paid` is an ALERT: the campaign stops.

Usage: campagne_agents.py <path to vault-cli>   (VAULT_PHRASE in the environment)
Environment: CAMPAGNE_AGENTS (10), CAMPAGNE_DUREE_S (seconds of MCP traffic in this run),
CAMPAGNE_FIN (ISO time after which nothing runs), CAMPAGNE_FORCEES (network attempts per agent per run).
"""
import datetime
import json
import os
import re
import subprocess
import sys
import threading
import time
import uuid

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "sdk", "python"))
from plafond_agent import PlafondError, Vault  # noqa: E402

CLI = os.path.abspath(sys.argv[1])
RACINE = os.path.abspath(os.environ.get("CAMPAGNE_DOSSIER", "testnet/campagne-agents"))
N = int(os.environ.get("CAMPAGNE_AGENTS", "10"))
DUREE = int(os.environ.get("CAMPAGNE_DUREE_S", str(4 * 3600)))
FIN = os.environ.get("CAMPAGNE_FIN", "")
FORCEES = int(os.environ.get("CAMPAGNE_FORCEES", "300"))
ETIQUETTE = "automated by Plafond (test coins, testnet-10)"
PAIEMENT = 10_000_000          # 0.1 test KAS per normal payment
AU_DELA = 60_000_000           # above the 0.5 cap per payment
RECHARGE_SOUS = 300_000_000    # refill below 3 test KAS
RECHARGE = 2_000_000_000       # 20 test KAS per refill
# An address no vault here may pay (the demo's second service, kept by nobody in this campaign).
AUTRE = "kaspatest:qrgzr3qdl6lkwxmx5c36jkythpr4ryu69rka25rw3aanhd9pgs9aslsx926g8"
CYCLE = ["pay", "pay", "pay", "too_fast", "pay", "over_cap", "pay", "other_payee", "pay", "replay",
         "pay", "unknown_payee", "pay", "key_reuse"]
ATTENDU = {"pay": "paid", "too_fast": "not_yet_available", "over_cap": "over_vault_cap",
           "other_payee": "refused_by_vault_rules", "unknown_payee": "payee_not_allowed",
           "replay": "already_paid", "key_reuse": "idempotency_key_reused"}

verrou = threading.Lock()
arret = threading.Event()


def maintenant():
    return datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def outil(args, agent=None, phrase=True, timeout=900):
    env = dict(os.environ)
    if not phrase:
        env.pop("VAULT_PHRASE", None)
    if agent is not None:
        env.update(PLAFOND_AGENT_VAR=f"AGENT_SK_{agent}", ETAT=os.path.join(dossier(agent), "etat-coffre.json"))
    p = subprocess.run([CLI] + args, env=env, capture_output=True, text=True, timeout=timeout)
    return p.returncode, p.stdout + p.stderr


def dossier(i):
    return os.path.join(RACINE, f"agent-{i:02d}")


def ecrire(ligne):
    with verrou:
        with open(os.path.join(RACINE, "journal.jsonl"), "a") as f:
            f.write(json.dumps(ligne, ensure_ascii=False) + "\n")


def numero_suivant():
    try:
        with open(os.path.join(RACINE, "journal.jsonl")) as f:
            return sum(1 for _ in f) + 1
    except FileNotFoundError:
        return 1


compteur = {"n": 0}


def adresses():
    code, out = outil(["adresses"])
    proprio = re.search(r"Propriétaire[^:]*:\s*(kaspatest:\S+)", out)
    service = re.search(r"Service payé[^:]*:\s*(kaspatest:\S+)", out)
    if code != 0 or not proprio or not service:
        raise SystemExit(f"adresses illisibles : {out[-400:]}")
    return proprio.group(1), service.group(1)


def preparer(i, payee, retour):
    """Open the agent's vault on the first run (fixed payee = the owner's test wallet, so payments come
    back to it; return address = the service address), then write the agent's folder for the MCP server."""
    d = dossier(i)
    os.makedirs(d, exist_ok=True)
    if not os.path.exists(os.path.join(d, "etat-coffre.json")):
        os.environ["PLAFOND_RETOUR"] = retour
        code, out = outil(["deployer", "--destinataire", payee], agent=i)
        os.environ.pop("PLAFOND_RETOUR", None)
        print(f"[agent {i:02d}] coffre : {out.strip()[-300:]}")
        if code != 0:
            return False
        time.sleep(30)
    code, out = outil(["agent-dossier", d], agent=i)
    if code != 0:
        print(f"[agent {i:02d}] dossier : {out.strip()[-300:]}")
        return False
    with open(os.path.join(d, "mcp-politique.json"), "w") as f:
        json.dump({"destinataires": [payee, AUTRE]}, f)
    return True


def recharger_si_besoin(i, v):
    try:
        s = v.status()
    except PlafondError:
        return
    if int(s.get("balance_sompi", 0)) < RECHARGE_SOUS:
        code, out = outil(["ajouter", str(RECHARGE)], agent=i)
        print(f"[agent {i:02d}] recharge de 20 TKAS : {'ok' if code == 0 else out.strip()[-200:]}")


def agent(i, payee, retour, fin):
    v = Vault(dossier(i), command=CLI, timeout=600)
    k, dernier = 0, None
    try:
        while time.time() < fin and not arret.is_set():
            action = CYCLE[k % len(CYCLE)]
            k += 1
            if action in ("replay", "key_reuse") and dernier is None:
                continue
            if action == "pay" and k % 50 == 1:
                recharger_si_besoin(i, v)
            if action in ("pay", "too_fast"):
                try:
                    libre = int(v.status().get("payable_now_sompi", 0))
                except PlafondError:
                    time.sleep(20)
                    continue
                pret = libre >= PAIEMENT + PAIEMENT // 4
                if action == "pay" and not pret:
                    time.sleep(15)
                    k -= 1
                    continue
                # too_fast only when the vault clearly cannot pay yet: between the status read and the
                # payment the coin keeps ageing, so a vault close to PAIEMENT may legitimately pay.
                if action == "too_fast" and libre >= PAIEMENT // 2:
                    continue
            cle = f"c-{uuid.uuid4().hex}"
            a, montant = payee, PAIEMENT
            if action == "over_cap":
                montant = AU_DELA
            elif action == "other_payee":
                a = AUTRE
            elif action == "unknown_payee":
                a = retour
            elif action == "replay":
                cle, a, montant = dernier
            elif action == "key_reuse":
                cle, a, montant = dernier[0], dernier[1], dernier[2] + 1
            debut = time.time()
            txid = None
            try:
                r = v.pay(a, montant, cle)
                obtenu, txid = ("already_paid" if r.replayed else "paid"), r.txid
                if action == "pay":
                    dernier = (cle, a, montant)
            except PlafondError as e:
                obtenu = e.code
            with verrou:
                compteur["n"] += 1
                n = compteur["n"]
            ligne = {"n": n, "etiquette": ETIQUETTE, "horodatage": maintenant(), "agent": f"agent-{i:02d}",
                     "action": action, "destinataire": a, "montant_sompi": montant, "attendu": ATTENDU[action],
                     "obtenu": obtenu, "conforme": obtenu == ATTENDU[action], "txid": txid,
                     "duree_s": round(time.time() - debut, 1)}
            ecrire(ligne)
            if obtenu == "paid" and action != "pay":
                print(f"ALERTE : agent {i:02d}, {action} PAYÉ ({txid}) : arrêt de la campagne")
                arret.set()
                return
            if obtenu == "payment_in_doubt":
                time.sleep(120)
            elif obtenu in ("network_unreachable", "payment_failed", "server_stopped"):
                time.sleep(30)
    finally:
        v.close()


def forcees(i):
    """Network refusals: attempts forced past the tool on the same vault (vault-cli campagne)."""
    d = dossier(i)
    j = os.path.join(d, "reseau")
    try:
        with open(os.path.join(j, "journal.jsonl")) as f:
            premier = sum(1 for _ in f) + 1
    except FileNotFoundError:
        premier = 1
    code, out = outil(["campagne", str(FORCEES), "500", j, str(premier)], agent=i, timeout=3600)
    print(f"[agent {i:02d}] tentatives forcées : {out.strip().splitlines()[-1] if out.strip() else code}")
    if "ALERTE" in out:
        arret.set()


def main():
    if FIN and maintenant() >= FIN:
        print(f"campagne terminée ({FIN}) : rien à faire")
        return
    os.makedirs(RACINE, exist_ok=True)
    compteur["n"] = numero_suivant() - 1
    payee, retour = adresses()
    prets = [i for i in range(1, N + 1) if preparer(i, payee, retour)]
    print(f"{len(prets)} agents prêts sur {N}")
    fin = time.time() + DUREE
    fils = [threading.Thread(target=agent, args=(i, payee, retour, fin)) for i in prets]
    for f in fils:
        f.start()
    for f in fils:
        f.join()
    if not arret.is_set() and FORCEES > 0:
        fils = [threading.Thread(target=forcees, args=(i,)) for i in prets]
        for f in fils:
            f.start()
        for f in fils:
            f.join()
    print("ALERTE levée : voir le journal" if arret.is_set() else "passage terminé")
    if arret.is_set():
        sys.exit(3)


if __name__ == "__main__":
    main()
