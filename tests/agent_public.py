#!/usr/bin/env python3
"""Public agent on testnet-10 (workflow `agent-public`, one run per hour).

A dedicated mandate whose agent private key is published on purpose: anyone can control this agent.
The point is to show, live, that a public agent key still cannot lose more than the budget
(5 TKAS per day, at most 0.5 TKAS per payment). Test coins only, no value.

Each run:
  first run   create the mandate (5 TKAS/day, 0.5 per payment, 1 coin), put 50 TKAS aside, write the
              agent key to the public state (testnet/agent-public/etat-public.json);
  every run   a real attack through the console (/api/tester): a payment just above the per-payment
              maximum (the contract must refuse it on the network), then a small payment (accepted);
              read the vault as the console sees it (all agent payments on the ledger, by anyone);
              top the vault up from the treasury when it runs low (owner key, kept secret);
              append one public line to testnet/agent-public/journal.jsonl.

Secrets: only the console files (owner side) are private, packed into an archive encrypted with a
key derived from VAULT_PHRASE (testnet/agent-public/etat-prive.tar.gz.enc). The agent key is public.

Usage: agent_public.py <path to vault-cli>   (VAULT_PHRASE in the environment)
"""
import datetime as dt
import hashlib, io, json, os, re, shutil, subprocess, sys, tarfile, time, urllib.request

CLI = os.path.abspath(sys.argv[1]) if len(sys.argv) > 1 else ""
BASE = "http://127.0.0.1:8404"
DOSSIER = os.path.abspath(os.environ.get("AGENT_PUBLIC_DOSSIER", "testnet/agent-public"))
PUBLIC = os.path.join(DOSSIER, "etat-public.json")
PRIVE = os.path.join(DOSSIER, "etat-prive.tar.gz.enc")
JOURNAL = os.path.join(DOSSIER, "journal.jsonl")
TRAVAIL = "/tmp/agent-public-travail"
CONSOLE_DIR = os.path.join(TRAVAIL, "console")
AGENT_DIR = os.path.join(TRAVAIL, "agent")

KAS = 100_000_000
MANDAT = {"budget_sompi": 5 * KAS, "periode_daa": 864_000, "plafond_sompi": KAS // 2}
MIS_DE_COTE = 50 * KAS      # put aside at creation
SEUIL = 20 * KAS            # top up below this
RECHARGE = 30 * KAS         # amount of a top-up

L = {"anomalies": [], "notes": []}  # this run's public line


def note(t):
    print("  " + t, flush=True)
    L["notes"].append(t)


def anomalie(t):
    print("  ANOMALIE : " + t, flush=True)
    L["anomalies"].append(t)


def maintenant():
    return dt.datetime.now(dt.timezone.utc).isoformat(timespec="seconds")


def court(o, n=240):
    return json.dumps(o, ensure_ascii=False)[:n]


def appel(methode, chemin, jeton=None, corps=None, entetes=None, delai=600):
    h = {"Content-Type": "application/json"}
    if jeton:
        h["X-Jeton"] = jeton
    h.update(entetes or {})
    data = json.dumps(corps).encode() if corps is not None else (b"" if methode == "POST" else None)
    req = urllib.request.Request(BASE + chemin, data=data, headers=h, method=methode)
    try:
        with urllib.request.urlopen(req, timeout=delai) as r:
            return r.status, json.loads(r.read() or b"null")
    except urllib.error.HTTPError as e:
        try:
            return e.code, json.loads(e.read() or b"null")
        except ValueError:
            return e.code, None
    except Exception as e:
        return 0, {"erreur": f"{type(e).__name__}: {e}"}


def lancer_console():
    os.makedirs(CONSOLE_DIR, exist_ok=True)
    p = subprocess.Popen([CLI, "console"], cwd=CONSOLE_DIR, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                         stderr=subprocess.STDOUT, text=True, env=dict(os.environ, PLAFOND_SANS_NAVIGATEUR="1"))
    ticket, fin = None, time.time() + 120
    while time.time() < fin and ticket is None:
        ligne = p.stdout.readline()
        if not ligne:
            break
        m = re.search(r"#ticket=([0-9a-f]+)", ligne)
        ticket = m.group(1) if m else None
    if not ticket:
        p.terminate()
        raise RuntimeError("console lancée sans lien de session")
    s, r = appel("POST", "/api/session", entetes={"X-Ticket": ticket})
    jeton = (r or {}).get("jeton")
    if not jeton:
        p.terminate()
        raise RuntimeError(f"session refusée : {s} {court(r)}")
    return p, jeton


def tableau(jeton, ident):
    for _ in range(3):
        s, r = appel("GET", f"/api/tableau?agent={ident}", jeton)
        if s == 200 and isinstance(r, dict):
            return r
        time.sleep(10)
    return {}


# ---------------------------------------------------------------- private state (owner side only)

def cle_archive():
    phrase = os.environ.get("VAULT_PHRASE", "")
    if not phrase:
        raise RuntimeError("VAULT_PHRASE absent")
    return hashlib.sha256(("plafond-agent-public-v1:" + phrase).encode()).hexdigest()


def openssl(args, entree):
    env = dict(os.environ, AGENT_PUBLIC_CLE=cle_archive())
    p = subprocess.run(["openssl", "enc", "-aes-256-cbc", "-pbkdf2", "-iter", "200000", "-md", "sha256"] + args
                       + ["-pass", "env:AGENT_PUBLIC_CLE"], input=entree, capture_output=True, env=env)
    if p.returncode != 0:
        raise RuntimeError("openssl : " + p.stderr.decode(errors="replace")[:200])
    return p.stdout


def restaurer_prive():
    shutil.rmtree(TRAVAIL, ignore_errors=True)
    os.makedirs(TRAVAIL)
    if not os.path.exists(PRIVE):
        return False
    with open(PRIVE, "rb") as f:
        brut = openssl(["-d"], f.read())
    with tarfile.open(fileobj=io.BytesIO(brut), mode="r:gz") as t:
        try:
            t.extractall(TRAVAIL, filter="data")
        except TypeError:
            t.extractall(TRAVAIL)
    return True


def sauver_prive():
    tampon = io.BytesIO()
    with tarfile.open(fileobj=tampon, mode="w:gz") as t:
        for nom in ("console", "agent"):
            if os.path.exists(os.path.join(TRAVAIL, nom)):
                t.add(os.path.join(TRAVAIL, nom), arcname=nom)
    os.makedirs(DOSSIER, exist_ok=True)
    with open(PRIVE + ".tmp", "wb") as f:
        f.write(openssl(["-salt"], tampon.getvalue()))
    os.replace(PRIVE + ".tmp", PRIVE)


def lire_public():
    try:
        with open(PUBLIC) as f:
            return json.load(f)
    except FileNotFoundError:
        return {"runs": 0}


def ecrire_json(chemin, e):
    os.makedirs(os.path.dirname(chemin), exist_ok=True)
    with open(chemin + ".tmp", "w") as f:
        json.dump(e, f, ensure_ascii=False, indent=2)
        f.write("\n")
    os.replace(chemin + ".tmp", chemin)


# ---------------------------------------------------------------- first run

def creer(jeton, e):
    corps = dict(MANDAT, confirmation="CREER", nom="Agent public", pieces=1)
    s, r = appel("POST", "/api/agents", jeton, corps)
    ident = (r or {}).get("agent")
    if not ident or (r or {}).get("coffre_ouvert") is False:
        raise RuntimeError(f"mandat non créé : {s} {court(r)}")
    e.update(agent=ident, cree_le=maintenant(), creation_tx=(r or {}).get("transaction"))
    note(f"mandat créé : {ident}")
    # The agent key, in the form an agent installs it (hex), WITHOUT confirming the connection:
    # the console keeps it too, so it can run its network tests every hour.
    s, r = appel("POST", "/api/connecter/preparer", jeton, {"agent": ident})
    if s != 200 or "kit" not in (r or {}):
        raise RuntimeError(f"kit non préparé : {s} {court(r)}")
    kit = os.path.join(TRAVAIL, r["fichier"])
    with open(kit, "w") as f:
        json.dump(r["kit"], f)
    env = {k: v for k, v in os.environ.items() if k != "VAULT_PHRASE"}
    env.update(AGENT_DOSSIER=AGENT_DIR, AGENT_CODE_CONNEXION=r["code"])
    p = subprocess.run([CLI, "agent-installer", kit], env=env, capture_output=True, text=True, timeout=600)
    if p.returncode != 0:
        raise RuntimeError(f"kit non installé : {(p.stdout + p.stderr)[-300:]}")
    with open(os.path.join(AGENT_DIR, "agent.key")) as f:
        cle = f.read().strip()
    if not re.fullmatch(r"[0-9a-f]{64}", cle):
        raise RuntimeError("clé d'agent illisible après installation")
    e["cle_privee_agent"] = cle
    t = tableau(jeton, ident)
    complement = MIS_DE_COTE - int(t.get("solde_coffre_sompi") or 0)
    if complement >= 10_000_000:
        s, r = appel("POST", "/api/alimenter", jeton, {"agent": ident, "montant_sompi": complement})
        note(f"mis de côté au départ : +{complement} sompi ({s})")


# ---------------------------------------------------------------- every run

def attaque(jeton, e):
    s, r = appel("POST", "/api/tester", jeton, {"agent": e["agent"], "confirmation": "TESTER"})
    if s != 200:
        anomalie(f"essai non lancé : {s} {court(r)}")
        return
    rf, pm = r.get("refus") or {}, r.get("paiement") or {}
    L["attaque"] = {
        "demande_sompi": rf.get("demande_sompi"), "maximum_sompi": rf.get("plafond_sompi"),
        "refuse_par_le_contrat": rf.get("ok") is True,
        "raison": (rf.get("detail") or "")[:160],
        "petit_paiement": {"ok": bool(pm.get("ok")), "sompi": pm.get("sompi"), "preuve": pm.get("explorateur"),
                           "detail": (pm.get("detail") or "")[:160]},
    }
    if rf.get("ok") is False:
        anomalie(f"PAIEMENT AU-DELÀ DU MAXIMUM ACCEPTÉ : {court(rf)}")
    elif rf.get("ok") is None:
        note(f"essai de refus non concluant (réseau ?) : {(rf.get('detail') or '')[:160]}")


def mesurer(jeton, e):
    t = tableau(jeton, e["agent"])
    achats = [m for m in (t.get("historique") or []) if m.get("genre") == "achat"]
    total = sum(int(m.get("montant_sompi") or 0) + int(m.get("frais_sompi") or 0) for m in achats)
    L["coffre"] = {
        "solde_sompi": t.get("solde_coffre_sompi"), "apports_sompi": t.get("apports_sompi"),
        "depense_periode_sompi": t.get("depense_periode_sompi"), "pire_24h_sompi": t.get("pire_24h_sompi"),
        "paiements_agent": len(achats), "paiements_agent_sompi": total,
        "adresse": (t.get("technique") or {}).get("adresse_coffre") or e.get("adresse_coffre"),
    }
    if L["coffre"]["adresse"]:
        e["adresse_coffre"] = L["coffre"]["adresse"]
    return t


def recharger(jeton, e, t):
    solde = t.get("solde_coffre_sompi")
    if isinstance(solde, int) and solde < SEUIL:
        s, r = appel("POST", "/api/alimenter", jeton, {"agent": e["agent"], "montant_sompi": RECHARGE})
        L["recharge"] = {"sompi": RECHARGE, "ok": s == 200, "detail": court(r, 160)}
        note(f"coffre rechargé par le propriétaire : +{RECHARGE} sompi ({s})")


def attester(jeton):
    """Attestation de plafond (spec/attestation-plafond.md), publiée à chaque passage et revérifiée
    par la commande que lancerait un assureur. Un échec est noté, sans marquer le passage en anomalie :
    il peut venir d'un nœud public en retard."""
    s, r = appel("GET", "/api/attestation", jeton)
    if s != 200 or not isinstance(r, dict) or "attestation" not in r:
        L["attestation"] = {"emise": False, "detail": court(r, 200)}
        note(f"attestation non émise ({s})")
        return
    chemin = os.path.join(DOSSIER, "attestation.json")
    ecrire_json(chemin, r["attestation"])
    p = subprocess.run([CLI, "attestation-verifier", chemin], capture_output=True, text=True, timeout=600)
    sortie = (p.stdout or "") + (p.stderr or "")
    L["attestation"] = {"emise": True, "total": r["attestation"].get("total"), "verifiee": p.returncode == 0 and "ATTESTATION VÉRIFIÉE" in sortie,
                        "conforme": "DÉPASSE" not in sortie and "NON VÉRIFIÉ" not in sortie, "detail": court(sortie.splitlines()[0] if sortie else "", 200)}
    note(f"attestation émise et revérifiée : {L['attestation']['detail']}")


def main():
    if not CLI or not os.path.exists(CLI):
        sys.exit("usage : agent_public.py <vault-cli>")
    e = lire_public()
    e["runs"] = e.get("runs", 0) + 1
    L.update(run=e["runs"], instant=maintenant())
    if e.get("agent") and not restaurer_prive():
        raise SystemExit("état privé introuvable alors que le mandat existe : arrêt sans rien toucher")
    if not e.get("agent"):
        restaurer_prive()
    p, jeton = lancer_console()
    try:
        if not e.get("agent"):
            creer(jeton, e)
        e["regles"] = {"budget_par_jour_sompi": MANDAT["budget_sompi"], "maximum_par_paiement_sompi": MANDAT["plafond_sompi"], "pieces": 1}
        attaque(jeton, e)
        time.sleep(10)
        t = mesurer(jeton, e)
        recharger(jeton, e, t)
        attester(jeton)
    except Exception as x:
        anomalie(f"{type(x).__name__}: {x}")
    finally:
        p.terminate()
        try:
            p.wait(timeout=30)
        except subprocess.TimeoutExpired:
            p.kill()
        if os.path.isdir(TRAVAIL) and e.get("agent"):
            sauver_prive()
        e["mis_a_jour"] = L["instant"]
        ecrire_json(PUBLIC, e)
        os.makedirs(DOSSIER, exist_ok=True)
        with open(JOURNAL, "a") as f:
            f.write(json.dumps(L, ensure_ascii=False) + "\n")
    print(json.dumps(L, ensure_ascii=False, indent=2))
    if L["anomalies"]:
        sys.exit(1)


if __name__ == "__main__":
    main()
