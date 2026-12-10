#!/usr/bin/env python3
"""Totals of the public testnet logs, for the Proofs page counter (testnet/stats.json).

Reads only the public logs on branch testnet-journal; no key, no network access.
Usage: stats_journaux.py <path to the testnet/ folder>   (prints the JSON)
"""
import datetime
import glob
import gzip
import json
import os
import sys


def lignes(chemin):
    try:
        with open(chemin) as f:
            for l in f:
                l = l.strip()
                if l:
                    yield json.loads(l)
    except FileNotFoundError:
        return


def journal(dossier):
    """A campaign log: its archived parts (journal-*.jsonl.gz, oldest first), then the live journal.jsonl."""
    for part in sorted(glob.glob(os.path.join(dossier, "journal-*.jsonl.gz"))):
        with gzip.open(part, "rt") as f:
            for l in f:
                l = l.strip()
                if l:
                    yield json.loads(l)
    yield from lignes(os.path.join(dossier, "journal.jsonl"))


def maintenant():
    return datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def tentatives(lignes_):
    t = {"total": 0, "refusees_par_les_regles": 0, "non_transmises": 0, "acceptees": 0, "derniere": None}
    for j in lignes_:
        t["total"] += 1
        issue = j.get("issue", "")
        if issue == "refusee-par-le-contrat":
            t["refusees_par_les_regles"] += 1
        elif issue.startswith("ALERTE"):
            t["acceptees"] += 1
        else:
            t["non_transmises"] += 1
        t["derniere"] = j.get("horodatage") or t["derniere"]
    return t


def main():
    racine = sys.argv[1] if len(sys.argv) > 1 else "testnet"
    forcees = tentatives(journal(os.path.join(racine, "campagne")))
    forcees["coeur"] = "v0.9.2"  # the campaign vault opened on 3 Dec. 2026

    permis = {"inscrits_sur_la_chaine": 0, "derniere": None}
    for j in journal(os.path.join(racine, "campagne-permis")):
        if j.get("issue") == "inscrit-sur-la-chaine":
            permis["inscrits_sur_la_chaine"] += 1
            permis["derniere"] = j.get("horodatage")

    agents = {"agents": 0, "demandes_mcp": 0, "paiements": 0, "refus_attendus": 0, "autres": 0, "derniere": None}
    noms = set()
    for j in journal(os.path.join(racine, "campagne-agents")):
        noms.add(j.get("agent"))
        agents["demandes_mcp"] += 1
        if j.get("action") == "pay" and j.get("obtenu") == "paid":
            agents["paiements"] += 1
        elif j.get("action") != "pay" and j.get("conforme"):
            agents["refus_attendus"] += 1
        else:
            agents["autres"] += 1
        agents["derniere"] = j.get("horodatage")
    agents["agents"] = len(noms - {None})
    reseau = [l for f in sorted(glob.glob(os.path.join(racine, "campagne-agents", "agent-*", "reseau", "journal.jsonl"))) for l in lignes(f)]
    agents["tentatives_forcees"] = tentatives(reseau)
    agents["tentatives_forcees"]["coeur"] = "v0.11"  # the agents' fixed-payee vaults

    print(json.dumps({
        "calcule_le": maintenant(),
        "reseau": "testnet-10",
        "source": "branch testnet-journal of github.com/lamaz-dev/plafond",
        "tentatives_forcees": forcees,
        "paiements_autorises": permis,
        "campagne_agents": agents,
    }, ensure_ascii=False, indent=1))


if __name__ == "__main__":
    main()
