#!/usr/bin/env python3
"""Testnet trial (cycle 1, 29 Nov 2026): KAS sent DIRECTLY to a vault address (not through its deposit
address) carry no lineage. They are not part of the vault; the owner must be able to bring them back
to the return address. Here: open a mandate, close it, send 1 KAS to the old vault address, then the
console's "send back" button (POST /api/depot/renvoyer) must return it.

Usage: essai-hors-lignee.py <path to vault-cli>   (VAULT_PHRASE in the environment)
"""
import json, os, re, subprocess, sys, tempfile, time, urllib.request

CLI = os.path.abspath(sys.argv[1])
BASE = "http://127.0.0.1:8404"
RESULTATS = []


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


def cherche(obj, cle):
    if isinstance(obj, dict):
        if isinstance(obj.get(cle), str):
            return obj[cle]
        for v in obj.values():
            r = cherche(v, cle)
            if r:
                return r
    if isinstance(obj, list):
        for v in obj:
            r = cherche(v, cle)
            if r:
                return r
    return None


def main():
    travail = tempfile.mkdtemp(prefix="essai-hl-")
    console = subprocess.Popen([CLI, "console"], cwd=travail, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                               stderr=subprocess.STDOUT, text=True, env=dict(os.environ, PLAFOND_SANS_NAVIGATEUR="1"))
    ident = jeton = None
    try:
        ticket, fin = None, time.time() + 120
        while time.time() < fin and ticket is None:
            ligne = console.stdout.readline()
            if not ligne:
                break
            m = re.search(r"#ticket=([0-9a-f]+)", ligne)
            ticket = m.group(1) if m else None
        s, r = appel("POST", "/api/session", entetes={"X-Ticket": ticket or ""})
        jeton = (r or {}).get("jeton")
        etape("session ouverte", bool(jeton))
        if not jeton:
            return
        s, r = appel("POST", "/api/agents", jeton, {"confirmation": "CREER", "nom": "essai-hors-lignee",
                                                    "budget_sompi": 1_000_000_000, "periode_daa": 36_000, "plafond_sompi": 100_000_000})
        ident = (r or {}).get("agent")
        etape("mandat créé, coffre ouvert", s == 200 and bool(ident), (r or {}).get("explorateur") or str(r))
        if not ident:
            return
        coffre = None
        for _ in range(12):
            s, r = appel("GET", f"/api/tableau?agent={ident}", jeton)
            coffre = cherche(r, "adresse_coffre")
            if coffre:
                break
            time.sleep(15)
        etape("adresse du coffre lue", bool(coffre), coffre or "")
        s, r = appel("POST", "/api/geler", jeton, {"agent": ident, "confirmation": "GELER"})
        etape("coffre fermé", s == 200, (r or {}).get("explorateur", "") if isinstance(r, dict) else str(r))
        ident_ferme = s == 200
        if not coffre:
            return
        time.sleep(20)
        envoye = False
        for essai in range(6):
            s, r = appel("POST", "/api/envoyer", jeton, {"adresse": coffre, "montant_sompi": 100_000_000, "confirmation": "ENVOYER"})
            if s == 200:
                envoye = True
                break
            print(f"  (envoi {essai + 1}) {s} {json.dumps(r, ensure_ascii=False)[:200]}", flush=True)
            time.sleep(20)
        etape("1 KAS envoyé directement à l'adresse du coffre fermé (sans lignée)", envoye, (r or {}).get("explorateur", "") if envoye else "")
        if not envoye:
            return
        rendu = False
        for essai in range(10):
            time.sleep(20)
            s, r = appel("POST", "/api/depot/renvoyer", jeton, {"agent": ident, "confirmation": "RENVOYER"})
            print(f"  (renvoi {essai + 1}) {s} {json.dumps(r, ensure_ascii=False)[:200]}", flush=True)
            if s == 200 and (r or {}).get("transactions"):
                rendu = True
                break
        etape("pièce sans lignée rendue à l'adresse de retour", rendu, (r or {}).get("explorateur", "") if rendu else "")
    finally:
        console.terminate()
        n_ok = sum(1 for _, ok in RESULTATS if ok)
        print(f"\nBILAN : {n_ok}/{len(RESULTATS)} étapes réussies", flush=True)
        sys.exit(0 if RESULTATS and n_ok == len(RESULTATS) else 1)


if __name__ == "__main__":
    main()
