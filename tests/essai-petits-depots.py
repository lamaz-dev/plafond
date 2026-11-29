#!/usr/bin/env python3
"""Testnet trial: very small deposits are sent back whole to the return address.

Through the owner console's local API, as the page does:
  1. vault open: a 0.01 KAS deposit (too small to be poured) is sent back with "Send back to my return address";
  2. vault closed: a late 0.01 KAS deposit at the old deposit address is sent back the same way.

Usage: essai-petits-depots.py <path to vault-cli>   (VAULT_PHRASE in the environment)
"""
import json, os, re, subprocess, sys, tempfile, time, urllib.request

CLI = os.path.abspath(sys.argv[1])
BASE = "http://127.0.0.1:8404"
RESULTATS = []
PETIT = 1_000_000  # 0.01 KAS, under the pour threshold (~0.0105 KAS)


def etape(nom, ok, detail=""):
    RESULTATS.append((nom, ok))
    print(f"[{'OK' if ok else 'ÉCHEC'}] {nom}" + (f" : {detail}" if detail else ""), flush=True)


def appel(methode, chemin, jeton=None, corps=None, entetes=None):
    h = {"Content-Type": "application/json"}
    if jeton:
        h["X-Jeton"] = jeton
    h.update(entetes or {})
    data = json.dumps(corps).encode() if corps is not None else (b"" if methode == "POST" else None)
    req = urllib.request.Request(BASE + chemin, data=data, headers=h, method=methode)
    try:
        with urllib.request.urlopen(req, timeout=300) as r:
            return r.status, json.loads(r.read() or b"null")
    except urllib.error.HTTPError as e:
        return e.code, json.loads(e.read() or b"null")


def adresses_depot(obj, chemin=""):
    """Every kaspatest:p… address found under a key mentioning a deposit."""
    out = []
    if isinstance(obj, dict):
        for k, v in obj.items():
            out += adresses_depot(v, chemin + "." + k)
    elif isinstance(obj, list):
        for v in obj:
            out += adresses_depot(v, chemin)
    elif isinstance(obj, str) and obj.startswith("kaspatest:p") and ("depot" in chemin or "sas" in chemin):
        out.append((chemin, obj))
    return out


def renvoyer(jeton, ident, nom):
    """Retry until the small deposit is confirmed and sent back (at most ~5 min)."""
    for essai in range(10):
        s, r = appel("POST", "/api/depot/renvoyer-petits", jeton, {"agent": ident, "confirmation": "RENVOYER_PETITS"})
        if s == 200:
            etape(nom, r.get("renvoyes", 0) >= 1, r.get("explorateur") or str(r))
            return
        print(f"  (essai {essai + 1}) {s} {json.dumps(r, ensure_ascii=False)[:200]}", flush=True)
        time.sleep(30)
    etape(nom, False, "pas de petit dépôt renvoyé")


def envoyer(jeton, adresse, nom):
    for essai in range(10):
        s, r = appel("POST", "/api/envoyer", jeton, {"adresse": adresse, "montant_sompi": PETIT, "confirmation": "ENVOYER"})
        if s == 200:
            etape(nom, True, r.get("explorateur") or "")
            return True
        print(f"  (essai {essai + 1}) {s} {json.dumps(r, ensure_ascii=False)[:200]}", flush=True)
        time.sleep(20)
    etape(nom, False, json.dumps(r, ensure_ascii=False)[:300])
    return False


def main():
    travail = tempfile.mkdtemp(prefix="essai-petits-")
    console = subprocess.Popen([CLI, "console"], cwd=travail, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                               stderr=subprocess.STDOUT, text=True, env=dict(os.environ, PLAFOND_SANS_NAVIGATEUR="1"))
    try:
        ticket = None
        fin = time.time() + 120
        while time.time() < fin and ticket is None:
            ligne = console.stdout.readline()
            if not ligne:
                break
            m = re.search(r"#ticket=([0-9a-f]+)", ligne)
            if m:
                ticket = m.group(1)
        s, r = appel("POST", "/api/session", entetes={"X-Ticket": ticket or ""})
        jeton = (r or {}).get("jeton")
        etape("session ouverte", bool(jeton))
        if not jeton:
            return

        s, r = appel("POST", "/api/agents", jeton, {
            "confirmation": "CREER", "nom": "essai-petits-depots",
            "budget_sompi": 1_000_000_000, "periode_daa": 36_000, "plafond_sompi": 100_000_000,
        })
        ident = (r or {}).get("agent")
        etape("mandat créé, coffre ouvert", s == 200 and ident and r.get("coffre_ouvert", True) is not False,
              r.get("explorateur") or str(r))
        if not ident:
            return

        # Deposit address, once the creation is confirmed.
        depot = None
        for _ in range(12):
            s, r = appel("GET", "/api/agents", jeton)
            mien = [x for x in (r.get("agents", []) if isinstance(r, dict) else []) if isinstance(x, dict) and x.get("id") == ident]
            cand = adresses_depot(mien[0] if mien else r)
            if cand:
                print("  adresses trouvées :", cand, flush=True)
                depot = cand[0][1]
                break
            time.sleep(15)
        etape("adresse de dépôt affichée", depot is not None, depot or json.dumps(r, ensure_ascii=False)[:600])
        if not depot:
            return

        # 1) Vault open.
        if envoyer(jeton, depot, "petit dépôt de 0,01 KAS envoyé (coffre ouvert)"):
            time.sleep(20)
            renvoyer(jeton, ident, "petit dépôt renvoyé entier (coffre ouvert)")

        # 2) Vault closed, late small deposit at the old deposit address.
        s, r = appel("POST", "/api/geler", jeton, {"agent": ident, "confirmation": "GELER"})
        etape("coffre fermé", s == 200, r.get("explorateur") if isinstance(r, dict) else str(r))
        time.sleep(20)
        if envoyer(jeton, depot, "dépôt tardif de 0,01 KAS à l'ancienne adresse"):
            time.sleep(20)
            renvoyer(jeton, ident, "dépôt tardif renvoyé entier (coffre fermé)")
    finally:
        console.terminate()
        n_ok = sum(1 for _, ok in RESULTATS if ok)
        print(f"\nBILAN : {n_ok}/{len(RESULTATS)} étapes réussies", flush=True)
        sys.exit(0 if RESULTATS and n_ok == len(RESULTATS) else 1)


if __name__ == "__main__":
    main()
