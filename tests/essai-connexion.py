#!/usr/bin/env python3
"""Testnet trial: a connected agent pays for real.

Drives the owner console over its local API, exactly as the page does:
create a mandate (lineage vault), prepare the connection kit, install it on the
agent side, confirm (the console erases its copy of the agent key), then the agent
pays on its own with `agent-payer`. An over-the-cap payment must be refused by the
network. The vault is closed at the end, its money goes back to the treasury.

Usage: essai-connexion.py <path to vault-cli>   (VAULT_PHRASE in the environment)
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


def agent(args, dossier, code=None):
    env = {k: v for k, v in os.environ.items() if k != "VAULT_PHRASE"}  # the agent never holds owner secrets
    env["AGENT_DOSSIER"] = dossier
    if code:
        env["AGENT_CODE_CONNEXION"] = code
    p = subprocess.run([CLI] + args, env=env, capture_output=True, text=True, timeout=600)
    return p.returncode, (p.stdout + p.stderr).strip()


def main():
    travail = tempfile.mkdtemp(prefix="essai-cx-")
    dossier_agent = os.path.join(travail, "agent")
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
        if not ticket:
            etape("console lancée", False, "pas de lien de session")
            return
        s, r = appel("POST", "/api/session", entetes={"X-Ticket": ticket})
        jeton = (r or {}).get("jeton")
        etape("session ouverte", s == 200 and bool(jeton), "" if jeton else str(r))
        if not jeton:
            return

        # Mandate: 10 KAS per hour, at most 1 KAS per purchase.
        s, r = appel("POST", "/api/agents", jeton, {
            "confirmation": "CREER", "nom": "essai-connexion",
            "budget_sompi": 1_000_000_000, "periode_daa": 36_000, "plafond_sompi": 100_000_000,
        })
        ident = (r or {}).get("agent")
        etape("mandat créé, coffre ouvert", s == 200 and ident and r.get("coffre_ouvert", True) is not False,
              r.get("explorateur") or r.get("detail") or str(r))
        if not ident:
            return

        s, r = appel("POST", "/api/connecter/preparer", jeton, {"agent": ident})
        ok = s == 200 and "kit" in (r or {})
        etape("kit de connexion préparé", ok, "" if ok else str(r))
        if not ok:
            return
        kit = os.path.join(travail, r["fichier"])
        with open(kit, "w") as f:
            json.dump(r["kit"], f)

        c, out = agent(["agent-installer", kit], dossier_agent, code=r["code"])
        etape("kit installé côté agent", c == 0, out.splitlines()[-1] if out else "")
        if c != 0:
            print(out)
            return
        etape("fichier du kit effacé", not os.path.exists(kit))

        s, r = appel("POST", "/api/connecter/confirmer", jeton, {"agent": ident, "confirmation": "CONNECTER"})
        etape("connexion confirmée, console sans la clé de l'agent", s == 200, "" if s == 200 else str(r))

        # Vendor: the test service address.
        out = subprocess.run([CLI, "adresses"], capture_output=True, text=True).stdout
        vendeur = re.search(r"Service pay\S* par l'agent\s*:\s*(kaspatest:[0-9a-z]+)", out).group(1)

        # 1) Real payment within budget: 0.1 KAS. The vault coin must mature first: retry each minute.
        paye = False
        for essai in range(20):
            c, out = agent(["agent-payer", vendeur, "10000000"], dossier_agent)
            if c == 0 and "accepté" in out:
                paye = True
                break
            print(f"  (essai {essai + 1}) {out.splitlines()[-1] if out else c}", flush=True)
            time.sleep(60)
        etape("l'agent connecté paie seul (0,1 KAS)", paye, next((l for l in out.splitlines() if "accepté" in l), out[-200:]))

        # 2) Over the per-purchase cap (2 KAS > 1 KAS), local check off: the network must refuse.
        c, out = agent(["agent-payer", vendeur, "200000000", "--sans-verif"], dossier_agent)
        etape("paiement au-delà du plafond refusé par le réseau", c == 2 and "REFUS" in out,
              out.splitlines()[-1] if out else str(c))

        s, r = appel("GET", f"/api/evenements?agent={ident}", jeton)
        print("  évènements :", json.dumps(r, ensure_ascii=False)[:800], flush=True)

        # 3) Close: everything goes back to the treasury.
        s, r = appel("POST", "/api/geler", jeton, {"agent": ident, "confirmation": "GELER"})
        etape("coffre fermé, argent revenu", s == 200, json.dumps(r, ensure_ascii=False)[:300])
    finally:
        console.terminate()
        n_ok = sum(1 for _, ok in RESULTATS if ok)
        print(f"\nBILAN : {n_ok}/{len(RESULTATS)} étapes réussies", flush=True)
        sys.exit(0 if RESULTATS and n_ok == len(RESULTATS) else 1)


if __name__ == "__main__":
    main()
