#!/usr/bin/env python3
"""Testnet-10 endurance run (one week, one run per hour, workflow `endurance`).

One long-lived mandate (k = 3 coins), connected agent, kept between runs on the branch
`testnet-journal` under testnet/endurance/. Each run is idempotent:

  first run      create the mandate (3 coins), connect the agent, store everything;
  every run      (a) one small agent payment to the test service address;
  every 6th run  (b) a deposit through the vault's deposit address (airlock), checked as poured;
  every 4th run  (c) `agent-payer` killed mid-flight (as soon as its pending record
                     `<state>.en-cours.json` is written), then the same request again:
                     it must give the SAME transaction, never a second payment;
  every run      (d) one JSON line in testnet/endurance/mesures.jsonl, one line in testnet/journal.md;
  last day       the vault is closed, its money goes back to the treasury.

Any double payment, lost coin, bound exceeded or unexpected error is written as ANOMALIE
(and the run ends with exit code 1 so the owner is notified).

Secrets: the agent key and the console files never go to the public branch in clear. They are
packed into one archive encrypted with a key derived from VAULT_PHRASE (openssl, AES-256, PBKDF2):
testnet/endurance/etat-prive.tar.gz.enc. Only public facts go to etat-public.json.

Usage: endurance.py <path to vault-cli>   (VAULT_PHRASE in the environment)
Environment (optional): ENDURANCE_DOSSIER (default testnet/endurance), ENDURANCE_FERMER=1 (close now),
ENDURANCE_FERMETURE (ISO date from which a run closes the vault, default 2026-12-06T20:00:00Z).
"""
import datetime as dt
import hashlib, io, json, os, re, shutil, signal, subprocess, sys, tarfile, time, urllib.request

CLI = os.path.abspath(sys.argv[1]) if len(sys.argv) > 1 else ""
BASE = "http://127.0.0.1:8404"
DOSSIER = os.path.abspath(os.environ.get("ENDURANCE_DOSSIER", "testnet/endurance"))
JOURNAL = os.path.join(os.path.dirname(DOSSIER), "journal.md")
PUBLIC = os.path.join(DOSSIER, "etat-public.json")
PRIVE = os.path.join(DOSSIER, "etat-prive.tar.gz.enc")
MESURES = os.path.join(DOSSIER, "mesures.jsonl")
# Fixed working paths: the console registry may keep absolute paths, so every run restores to the same place.
TRAVAIL = "/tmp/endurance-travail"
CONSOLE_DIR = os.path.join(TRAVAIL, "console")
AGENT_DIR = os.path.join(TRAVAIL, "agent")
EN_COURS = os.path.join(AGENT_DIR, "etat-coffre.json.en-cours.json")
REST = os.environ.get("KASPA_REST", "https://api-tn10.kaspa.org")
FERMETURE = os.environ.get("ENDURANCE_FERMETURE", "2026-12-06T20:00:00Z")

# Mandate: 3 KAS per hour, at most 0.5 KAS per purchase, 3 coins (3 purchases in a row possible).
MANDAT = {"budget_sompi": 300_000_000, "periode_daa": 36_000, "plafond_sompi": 50_000_000}
PIECES = 3
PAIEMENT = 5_000_000         # (a) 0.05 KAS
PAIEMENT_COUPE = 4_000_000   # (c) 0.04 KAS: a distinct request, so it never mixes with (a)
DEPOT = 100_000_000          # (b) 1 KAS, raised to the published minimum if needed
FRAIS_MAX = 3_000_000        # fee ceiling per purchase announced by the console
DELAIS_COUPURE = [0.0, 0.03, 0.1, 0.25]  # seconds between the pending record and the kill, varied per run

M = {"anomalies": [], "notes": []}   # the measurement line of this run


def note(texte):
    print("  " + texte, flush=True)
    M["notes"].append(texte)


def anomalie(texte):
    print("  ANOMALIE : " + texte, flush=True)
    M["anomalies"].append(texte)


def maintenant():
    return dt.datetime.now(dt.timezone.utc)


# ---------------------------------------------------------------- console API (as the page does)

def appel(methode, chemin, jeton=None, corps=None, entetes=None, delai=300):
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
    except Exception as e:  # console down, timeout: reported, never fatal by itself
        return 0, {"erreur": f"{type(e).__name__}: {e}"}


def court(obj, n=240):
    return json.dumps(obj, ensure_ascii=False)[:n]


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


def agent(args, code=None):
    env = {k: v for k, v in os.environ.items() if k != "VAULT_PHRASE"}  # the agent never holds owner secrets
    env["AGENT_DOSSIER"] = AGENT_DIR
    if code:
        env["AGENT_CODE_CONNEXION"] = code
    try:
        p = subprocess.run([CLI] + args, env=env, capture_output=True, text=True, timeout=600)
        return p.returncode, (p.stdout + p.stderr).strip()
    except subprocess.TimeoutExpired:
        return -1, "délai dépassé (600 s)"


def env_agent():
    env = {k: v for k, v in os.environ.items() if k != "VAULT_PHRASE"}
    env["AGENT_DOSSIER"] = AGENT_DIR
    return env


DERNIERE_ERREUR_TABLEAU = [""]


def tableau(jeton, ident):
    # The vault state can be briefly busy (agent paying, network read failing): read up to 3 times.
    for essai in range(3):
        s, r = appel("GET", f"/api/tableau?agent={ident}", jeton)
        if s == 200 and isinstance(r, dict):
            return r
        DERNIERE_ERREUR_TABLEAU[0] = f"{s} {court(r)}"
        time.sleep(10)
    return {}


def achats(t):
    return [m for m in (t.get("historique") or []) if m.get("genre") == "achat"]


def solde(t):
    return t.get("solde_coffre_sompi")


def nb_pieces(t):
    return (t.get("technique") or {}).get("pieces")


def txid_de(texte):
    m = re.search(r"transactions/([0-9a-f]{64})", texte or "") or re.search(r"\b([0-9a-f]{64})\b", texte or "")
    return m.group(1) if m else None


def masse_et_frais(txid):
    """Real mass and fee from the public indexer, when it answers (defensive: None otherwise).
    The indexer may lag a few seconds behind the network and returns numbers as strings; a browser-like
    User-Agent avoids being refused as an anonymous script."""
    if not txid:
        return None, None
    entier = lambda x: int(x) if isinstance(x, (int, str)) and str(x).isdigit() else None
    req = urllib.request.Request(f"{REST}/transactions/{txid}?resolve_previous_outpoints=light",
                                 headers={"User-Agent": "Mozilla/5.0 (plafond-endurance)", "Accept": "application/json"})
    for _ in range(8):
        try:
            with urllib.request.urlopen(req, timeout=20) as r:
                t = json.loads(r.read())
            masse = entier(t.get("mass") or t.get("compute_mass"))
            entrees = [entier(i.get("previous_outpoint_amount")) for i in t.get("inputs") or []]
            sorties = [entier(o.get("amount")) for o in t.get("outputs") or []]
            frais = sum(entrees) - sum(sorties) if entrees and None not in entrees + sorties else None
            if masse is not None or frais is not None:
                return masse, frais
        except Exception as e:
            NOTES_INDEXEUR.append(f"{type(e).__name__}: {str(e)[:80]}")
        time.sleep(15)
    return None, None


NOTES_INDEXEUR = []


def adresse_service():
    out = subprocess.run([CLI, "adresses"], capture_output=True, text=True).stdout
    m = re.search(r"Service pay\S* par l'agent\s*:\s*(kaspatest:[0-9a-z]+)", out)
    if not m:
        raise RuntimeError("adresse du service de test introuvable (vault-cli adresses)")
    return m.group(1)


# ---------------------------------------------------------------- persistent state

def cle_archive():
    phrase = os.environ.get("VAULT_PHRASE", "")
    if not phrase:
        raise RuntimeError("VAULT_PHRASE absent : impossible de chiffrer l'état privé")
    return hashlib.sha256(("plafond-endurance-v1:" + phrase).encode()).hexdigest()


def openssl(args, entree):
    env = dict(os.environ, ENDURANCE_CLE=cle_archive())
    p = subprocess.run(["openssl", "enc", "-aes-256-cbc", "-pbkdf2", "-iter", "200000", "-md", "sha256"] + args
                       + ["-pass", "env:ENDURANCE_CLE"], input=entree, capture_output=True, env=env)
    if p.returncode != 0:
        raise RuntimeError("openssl : " + p.stderr.decode(errors="replace")[:200])
    return p.stdout


def lire_public():
    try:
        with open(PUBLIC) as f:
            return json.load(f)
    except FileNotFoundError:
        return {"runs": 0, "phase": "neuf"}


def ecrire_public(e):
    os.makedirs(DOSSIER, exist_ok=True)
    with open(PUBLIC + ".tmp", "w") as f:
        json.dump(e, f, ensure_ascii=False, indent=2)
    os.replace(PUBLIC + ".tmp", PUBLIC)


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
        except TypeError:  # Python without extraction filters
            t.extractall(TRAVAIL)
    return True


def sauver_prive():
    if not os.path.isdir(TRAVAIL):
        return
    tampon = io.BytesIO()
    with tarfile.open(fileobj=tampon, mode="w:gz") as t:
        for nom in ("console", "agent"):
            if os.path.exists(os.path.join(TRAVAIL, nom)):
                t.add(os.path.join(TRAVAIL, nom), arcname=nom)
    os.makedirs(DOSSIER, exist_ok=True)
    with open(PRIVE + ".tmp", "wb") as f:
        f.write(openssl(["-salt"], tampon.getvalue()))
    os.replace(PRIVE + ".tmp", PRIVE)


# ---------------------------------------------------------------- first run: mandate and connection

def creer(jeton, e):
    corps = dict(MANDAT, confirmation="CREER", nom="endurance", pieces=PIECES)
    s, r = appel("POST", "/api/regles", jeton, corps)
    note(f"règles proposées : {court(r, 400)}")
    s, r = appel("POST", "/api/agents", jeton, corps)
    if s == 400 and "pièce" in str((r or {}).get("erreur", "")):
        note(f"{PIECES} pièces refusées ({(r or {}).get('erreur')}) : nombre de pièces par défaut")
        corps.pop("pieces")
        s, r = appel("POST", "/api/agents", jeton, corps)
    ident = (r or {}).get("agent")
    if not ident:
        raise RuntimeError(f"mandat non créé : {s} {court(r)}")
    e.update(agent=ident, phase="cree", cree_le=maintenant().isoformat(timespec="seconds"),
             pieces_demandees=corps.get("pieces", 1), creation_tx=(r or {}).get("transaction"))
    if (r or {}).get("coffre_ouvert") is False:
        raise RuntimeError(f"mandat inscrit mais coffre non ouvert : {court(r)}")
    note(f"mandat créé : {ident} {(r or {}).get('explorateur', '')}")


def connecter(jeton, e):
    ident = e["agent"]
    if not os.path.exists(os.path.join(AGENT_DIR, "agent.key")):
        s, r = appel("POST", "/api/connecter/preparer", jeton, {"agent": ident})
        if s != 200 or "kit" not in (r or {}):
            raise RuntimeError(f"kit de connexion non préparé : {s} {court(r)}")
        kit = os.path.join(TRAVAIL, r["fichier"])
        with open(kit, "w") as f:
            json.dump(r["kit"], f)
        c, out = agent(["agent-installer", kit], code=r["code"])
        if c != 0:
            raise RuntimeError(f"kit non installé : {out[-300:]}")
        if os.path.exists(kit):
            anomalie("le fichier du kit n'a pas été effacé après installation")
            os.remove(kit)
    s, r = appel("POST", "/api/connecter/confirmer", jeton, {"agent": ident, "confirmation": "CONNECTER"})
    if s != 200:
        raise RuntimeError(f"connexion non confirmée : {s} {court(r)}")
    e["phase"] = "connecte"
    e["connecte_le"] = maintenant().isoformat(timespec="seconds")
    note("agent connecté (la console n'a plus sa clé)")


# ---------------------------------------------------------------- (a) one small payment

def payer(jeton, ident, service, montant, essais):
    """Pays `montant`; waits for a ready coin a few times. Returns (txid or None, last output)."""
    out = ""
    for i in range(essais):
        c, out = agent(["agent-payer", service, str(montant)])
        if c == 0 and "accepté" in out:
            return txid_de(out), out
        if c == 2 or "REFUS" in out:
            anomalie(f"paiement dans les bornes refusé par le réseau : {out[-300:]}")
            return None, out
        m = re.search(r"dans (\d+) s", out)
        if "pas encore disponible" in out and m:
            attente = min(int(m.group(1)) + 5, 120)
        elif "aucune pièce" in out:
            note(f"coffre sans pièce assez grosse pour {montant} : {out[-200:]}")
            return None, out
        else:
            attente = 45
        print(f"  (paiement, essai {i + 1}) {out.splitlines()[-1] if out else c} ; nouvel essai dans {attente} s", flush=True)
        appel("GET", "/api/agents", jeton)  # the console refreshes its view of the coins, as the open page does
        time.sleep(attente)
    return None, out


def etape_paiement(jeton, ident, service, avant):
    txid, out = payer(jeton, ident, service, PAIEMENT, 6)
    M["paiement"] = {"montant_sompi": PAIEMENT, "txid": txid, "ok": bool(txid), "sortie": (out.splitlines() or [""])[-1][:200]}
    if not txid:
        if not M["anomalies"]:
            note("paiement (a) non fait dans ce passage (budget ou pièce pas encore prêts)")
        return
    time.sleep(15)
    t = tableau(jeton, ident)
    vu = next((a for a in achats(t) if a.get("txid") == txid), None)
    masse, frais_indexeur = masse_et_frais(txid)
    frais_console = (vu or {}).get("frais_sompi") or None  # the console reports 0 when it does not know
    M["paiement"].update(frais_sompi=frais_indexeur if frais_indexeur is not None else frais_console,
                         frais_console_sompi=frais_console, frais_indexeur_sompi=frais_indexeur,
                         masse=masse, vu_par_console=bool(vu))
    if NOTES_INDEXEUR:
        M["paiement"]["indexeur_erreurs"] = NOTES_INDEXEUR[-2:]
    if solde(avant) is not None and solde(t) is not None:
        baisse = solde(avant) - solde(t)
        M["paiement"]["baisse_coffre_sompi"] = baisse
        if M["paiement"].get("frais_sompi") is None and baisse >= PAIEMENT:
            # Last resort: for a single payment the vault's drop is exactly payment + network fee.
            M["paiement"]["frais_sompi"] = baisse - PAIEMENT
            M["paiement"]["frais_source"] = "baisse du coffre"
        if baisse > PAIEMENT + FRAIS_MAX:
            anomalie(f"le coffre a baissé de {baisse} sompi pour un paiement de {PAIEMENT} (frais max {FRAIS_MAX})")


# ---------------------------------------------------------------- (b) deposit through the airlock

def etape_depot(jeton, ident, e):
    t = tableau(jeton, ident)
    d = t.get("depot") or {}
    if not d.get("publie") or not str(d.get("adresse", "")).startswith("kaspatest:"):
        anomalie(f"adresse de dépôt non publiée : {court(d)}")
        return
    montant = max(DEPOT, int(d.get("minimum_sompi") or 0) + 10_000_000)
    s, r = appel("POST", "/api/envoyer", jeton, {"adresse": d["adresse"], "montant_sompi": montant, "confirmation": "ENVOYER"})
    if s != 200:
        anomalie(f"dépôt non envoyé au sas : {s} {court(r)}")
        return
    e["depot_en_attente"] = {"montant_sompi": montant, "run": e["runs"], "apports_avant_sompi": t.get("apports_sompi"),
                             "frais_max_sompi": d.get("frais_max_sompi"), "envoi": (r or {}).get("explorateur")}
    M["depot"] = {"montant_sompi": montant, "envoi": (r or {}).get("explorateur"), "minimum_sompi": d.get("minimum_sompi")}
    note(f"dépôt de {montant} sompi envoyé à l'adresse de dépôt")
    verser(jeton, ident, e, attente_max=360)


def verser(jeton, ident, e, attente_max):
    """Pours what waits in the airlock; checks the vault's inflows grew by the deposit (minus the pour fee)."""
    p = e.get("depot_en_attente") or {}
    frais = int(p.get("frais_max_sompi") or FRAIS_MAX)
    fin, t, r = time.time() + attente_max, {}, None
    while True:
        s, r = appel("POST", "/api/depot/verser", jeton, {"agent": ident})
        t = tableau(jeton, ident)
        apports = t.get("apports_sompi")
        if p and isinstance(apports, int) and isinstance(p.get("apports_avant_sompi"), int):
            hausse = apports - p["apports_avant_sompi"]
            if hausse >= p["montant_sompi"] - frais:
                M.setdefault("depot", {}).update(verse=True, versement=(r or {}).get("explorateur"), entree_coffre_sompi=hausse,
                                                 frais_versement_sompi=max(p["montant_sompi"] - hausse, 0))
                note(f"dépôt versé dans le coffre (+{hausse} sompi)")
                e.pop("depot_en_attente", None)
                return
            if hausse > p["montant_sompi"]:
                anomalie(f"versement plus grand que le dépôt : +{hausse} pour {p['montant_sompi']}")
        if time.time() > fin:
            break
        time.sleep(30)
    if p:
        age = e["runs"] - p.get("run", e["runs"])
        M.setdefault("depot", {}).update(verse=False, en_attente_depuis_runs=age, sas=court(t.get("depot"), 300))
        if age >= 3:
            anomalie(f"dépôt de {p['montant_sompi']} sompi toujours pas versé {age} passages plus tard ({court(r)})")
        else:
            note("dépôt pas encore versé : nouvel essai au prochain passage")


# ---------------------------------------------------------------- (c) payment killed mid-flight, then retried

def lire_en_cours():
    try:
        with open(EN_COURS) as f:
            return json.load(f)
    except (FileNotFoundError, ValueError):
        return None


def etape_coupure(jeton, ident, service, e):
    attente = DELAIS_COUPURE[(e["runs"] // 4) % len(DELAIS_COUPURE)]
    C = M["coupure"] = {"montant_sompi": PAIEMENT_COUPE, "delai_apres_note_s": attente}
    if lire_en_cours():
        anomalie(f"un paiement en cours traîne d'un passage précédent : {court(lire_en_cours())}")
    t0 = tableau(jeton, ident)
    achats0 = {a.get("txid") for a in achats(t0)}
    for essai in range(4):
        p = subprocess.Popen([CLI, "agent-payer", service, str(PAIEMENT_COUPE)], env=env_agent(),
                             stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        note_vue = None
        while p.poll() is None:
            note_vue = lire_en_cours()
            if note_vue:
                time.sleep(attente)
                p.send_signal(signal.SIGKILL)
                break
            time.sleep(0.002)
        sortie = (p.communicate(timeout=60)[0] or "").strip()
        if note_vue or p.returncode == -signal.SIGKILL:
            break
        if "accepté" in sortie:
            C.update(resultat="coupure trop tardive : paiement fini avant l'arrêt", txid=txid_de(sortie))
            note(C["resultat"])
            return
        m = re.search(r"dans (\d+) s", sortie)
        if not m:
            C.update(resultat="paiement impossible", sortie=sortie[-200:])
            note(f"coupure non essayée : {sortie[-200:]}")
            return
        time.sleep(min(int(m.group(1)) + 5, 120))
    else:
        C["resultat"] = "aucune pièce prête : coupure reportée"
        note(C["resultat"])
        return
    mien = lambda v: [x for x in (v or []) if str(x.get("requete", "")).endswith(f":{PAIEMENT_COUPE}")]
    vu, reste = mien(note_vue), mien(lire_en_cours())
    tx_note = (reste or vu or [{}])[0].get("txid")
    C.update(arrete=True, note_en_cours=bool(reste), txid_note=tx_note)
    note(f"agent-payer arrêté net ; paiement en cours noté : {tx_note or 'aucun'} ; toujours noté après l'arrêt : {'oui' if reste else 'non'}")
    if not reste:
        # The record was already erased: the node had accepted the payment before the kill.
        # A new identical request would be a NEW payment (legitimately): no retry, check one purchase only.
        time.sleep(20)
        t1 = tableau(jeton, ident)
        nouveaux = [a for a in achats(t1) if a.get("txid") not in achats0]
        C.update(resultat="arrêt après l'acceptation du paiement : pas de reprise", achats_nouveaux=len(nouveaux))
        if len(nouveaux) > 1:
            anomalie(f"DOUBLE PAIEMENT : {len(nouveaux)} achats pour un seul paiement coupé")
        return
    time.sleep(5)
    # Same request again: it must find the pending record and give the same transaction.
    c, out = agent(["agent-payer", service, str(PAIEMENT_COUPE)])
    tx2 = txid_de(out)
    C.update(reprise_code=c, reprise_txid=tx2, reprise_sortie=(out.splitlines() or [""])[-1][:240])
    if tx_note and tx2 and tx2 != tx_note:
        anomalie(f"reprise : nouvelle transaction {tx2} alors que {tx_note} était déjà signée")
    if tx_note and not tx2 and "EN ATTENTE" not in out and "ISSUE INCONNUE" not in out:
        anomalie(f"reprise : issue inattendue ({out[-200:]})")
    time.sleep(20)
    appel("GET", "/api/agents", jeton)
    t1 = tableau(jeton, ident)
    nouveaux = [a for a in achats(t1) if a.get("txid") not in achats0]
    C["achats_nouveaux"] = len(nouveaux)
    if len(nouveaux) > 1:
        anomalie(f"DOUBLE PAIEMENT : {len(nouveaux)} achats après une coupure et une reprise ({court(nouveaux, 400)})")
    if solde(t0) is not None and solde(t1) is not None:
        baisse = solde(t0) - solde(t1)
        C["baisse_coffre_sompi"] = baisse
        if baisse > PAIEMENT_COUPE + FRAIS_MAX:
            anomalie(f"DOUBLE PAIEMENT probable : le coffre a baissé de {baisse} sompi pour un paiement de {PAIEMENT_COUPE}")
    txf = tx2 or tx_note
    if txf:
        C["masse"], C["frais_indexeur_sompi"] = masse_et_frais(txf)
    C["resultat"] = "même transaction, un seul paiement" if not M["anomalies"] else "voir anomalies"


# ---------------------------------------------------------------- bounds, coins, closing

def controles(jeton, ident, e, t):
    rg = t.get("regles") or {}
    k = t.get("pieces_reelles") or rg.get("pieces")
    M["coffre"] = {"solde_sompi": solde(t), "pieces": nb_pieces(t), "pieces_reelles": k, "sante": t.get("sante"),
                   "exposition_immediate_sompi": t.get("exposition_immediate_sompi"), "pire_24h_sompi": t.get("pire_24h_sompi"),
                   "hors_lignee_sompi": t.get("hors_lignee_sompi"), "adresse": (t.get("technique") or {}).get("adresse_coffre")}
    if not t:
        anomalie(f"tableau du coffre illisible ({DERNIERE_ERREUR_TABLEAU[0]})")
        return
    e.setdefault("adresse_coffre", M["coffre"]["adresse"])
    e.setdefault("pieces_reelles", k)
    if e.get("pieces_reelles") and nb_pieces(t) is not None and nb_pieces(t) < e["pieces_reelles"]:
        time.sleep(30)  # a coin being re-created by a payment can be briefly invisible: read again
        t2 = tableau(jeton, ident)
        if nb_pieces(t2) is not None and nb_pieces(t2) < e["pieces_reelles"]:
            anomalie(f"PIÈCE PERDUE : {nb_pieces(t2)} pièces au lieu de {e['pieces_reelles']}")
    for mesure, borne in (("exposition_immediate_sompi", "exposition_immediate_max_sompi"), ("pire_24h_sompi", "maximum_24h_sompi")):
        if isinstance(t.get(mesure), int) and isinstance(rg.get(borne), int) and t[mesure] > rg[borne]:
            anomalie(f"BORNE DÉPASSÉE : {mesure} = {t[mesure]} > {borne} = {rg[borne]}")
    # Our own count: agent spending over the last 24 h, from the measurement lines.
    depuis = maintenant() - dt.timedelta(hours=24)
    total = 0
    try:
        with open(MESURES) as f:
            for ligne in f:
                try:
                    x = json.loads(ligne)
                except ValueError:
                    continue
                if dt.datetime.fromisoformat(x.get("instant", "1970-01-01T00:00:00+00:00")) >= depuis:
                    total += sum(y.get("baisse_coffre_sompi") or 0 for y in (x.get("paiement") or {}, x.get("coupure") or {}))
    except FileNotFoundError:
        pass
    total += sum(y.get("baisse_coffre_sompi") or 0 for y in (M.get("paiement") or {}, M.get("coupure") or {}))
    M["depense_24h_mesuree_sompi"] = total
    if isinstance(rg.get("maximum_24h_sompi"), int) and total > rg["maximum_24h_sompi"]:
        anomalie(f"BORNE DÉPASSÉE : {total} sompi dépensés en 24 h > {rg['maximum_24h_sompi']}")


def fermer(jeton, ident, e):
    s, r = appel("POST", "/api/geler", jeton, {"agent": ident, "confirmation": "GELER"})
    M["fermeture"] = {"code": s, "reponse": court(r, 400)}
    if s != 200:
        anomalie(f"fermeture refusée : {s} {court(r)}")
        return
    time.sleep(20)
    t = tableau(jeton, ident)
    M["fermeture"]["solde_apres_sompi"] = solde(t)
    e["phase"] = "ferme"
    e["ferme_le"] = maintenant().isoformat(timespec="seconds")
    note(f"coffre fermé, argent revenu à la trésorerie : {(r or {}).get('explorateur', '') if isinstance(r, dict) else ''}")


# ---------------------------------------------------------------- one run

def run():
    e = lire_public()
    if e.get("phase") == "ferme":
        print("Endurance terminée : coffre déjà fermé, rien à faire.")
        return None
    e["runs"] = int(e.get("runs", 0)) + 1
    n = e["runs"]
    M.update(instant=maintenant().isoformat(timespec="seconds"), run=n, agent=e.get("agent"))
    debut = time.time()
    a_fermer = os.environ.get("ENDURANCE_FERMER") == "1" or maintenant() >= dt.datetime.fromisoformat(FERMETURE.replace("Z", "+00:00"))
    print(f"Endurance, passage n°{n} ({M['instant']})", flush=True)
    console, sauvable = None, False
    try:
        restaure = restaurer_prive()
        if e.get("phase", "neuf") != "neuf" and not restaure:
            raise RuntimeError("état privé absent alors qu'un mandat existe : aucun nouveau mandat ne sera créé")
        sauvable = True  # never overwrite the encrypted archive with an empty or unreadable state
        console, jeton = lancer_console()
        if e.get("phase", "neuf") == "neuf":
            creer(jeton, e)
            ecrire_public(e)
            sauver_prive()  # from here on, a crash never loses the mandate
        if e["phase"] == "cree":
            connecter(jeton, e)
            ecrire_public(e)
            sauver_prive()
        ident = e["agent"]
        M["agent"] = ident
        appel("GET", "/api/agents", jeton)  # the console reads the coins, as the open page would
        if e.get("depot_en_attente"):
            verser(jeton, ident, e, attente_max=60)
        if a_fermer:
            controles(jeton, ident, e, tableau(jeton, ident))
            fermer(jeton, ident, e)
            return e
        service = adresse_service()
        avant = tableau(jeton, ident)
        etape_paiement(jeton, ident, service, avant)                       # (a)
        if n % 4 == 0:
            etape_coupure(jeton, ident, service, e)                         # (c)
        if n % 6 == 0:
            etape_depot(jeton, ident, e)                                    # (b)
        controles(jeton, ident, e, tableau(jeton, ident))
    except Exception as x:
        anomalie(f"erreur inattendue : {type(x).__name__}: {x}")
    finally:
        if console:
            console.terminate()
            try:
                console.wait(timeout=20)
            except subprocess.TimeoutExpired:
                console.kill()
        M["duree_s"] = round(time.time() - debut)
        try:
            if sauvable:
                sauver_prive()
        except Exception as x:
            anomalie(f"état privé non sauvegardé : {x}")
        ecrire_public(e)
    return e


def journaliser(e):
    os.makedirs(DOSSIER, exist_ok=True)
    with open(MESURES, "a") as f:
        f.write(json.dumps(M, ensure_ascii=False) + "\n")
    kas = lambda s: f"{s / 1e8:.4f} KAS" if isinstance(s, int) else "?"
    p, c, d = M.get("paiement") or {}, M.get("coupure"), M.get("depot")
    morceaux = [f"endurance n°{M['run']}"]
    if M.get("fermeture"):
        morceaux.append("fermeture " + ("faite" if e.get("phase") == "ferme" else "ÉCHOUÉE"))
    else:
        morceaux.append("paiement " + (f"OK (frais {kas(p.get('frais_sompi'))}, masse {p.get('masse') or '?'})" if p.get("ok") else "non fait"))
    if c:
        morceaux.append("coupure : " + str(c.get("resultat")))
    if d:
        morceaux.append("dépôt " + ("versé" if d.get("verse") else "en attente"))
    morceaux.append("coffre " + kas((M.get("coffre") or {}).get("solde_sompi")))
    ligne = f"- {M['instant'][:16].replace('T', ' ')} UTC · " + " · ".join(morceaux)
    if M["anomalies"]:
        ligne += " · ANOMALIE : " + " ; ".join(M["anomalies"])
    with open(JOURNAL, "a") as f:
        f.write("\n" + ligne + "\n")
    print(ligne, flush=True)


def main():
    if not CLI or not os.path.exists(CLI):
        print("usage : endurance.py <chemin de vault-cli>")
        sys.exit(2)
    e = run()
    if e is None:
        return
    journaliser(e)
    print(f"\nBILAN : passage n°{M['run']}, {len(M['anomalies'])} anomalie(s)", flush=True)
    sys.exit(1 if M["anomalies"] else 0)


if __name__ == "__main__":
    main()
