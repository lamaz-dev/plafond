# Testnet-10 runs

Push a list of commands in `commande.txt` (on `main`) to run them on Kaspa testnet-10 with the
repository's test funds (workflow `testnet-10`, owner only). The raw log and the public state of the
test vaults are kept on the separate branch
[`testnet-journal`](https://github.com/lamaz-dev/plafond/blob/testnet-journal/testnet/journal.md),
so that `main` only holds code and documents.

## Essai d'endurance (une semaine, un passage par heure)

Le workflow `endurance testnet-10` (`.github/workflows/endurance.yml`) tourne seul sur GitHub Actions,
chaque heure, jusqu'au 6 décembre 2026 à 23 h 59 UTC ; il ne dépend de l'ordinateur de personne.
Il partage le groupe `testnet` avec le workflow `testnet-10` : les deux ne tournent jamais en même temps.

- Premier passage : un mandat de 3 pièces (3 TKAS par heure, 0,5 TKAS au plus par achat) est créé
  et son agent est connecté (la console n'a plus sa clé).
- À chaque passage : un petit paiement de l'agent (0,05 TKAS) vers l'adresse du service de test.
- Tous les 4 passages : `agent-payer` est arrêté net dès que son paiement en cours est noté
  (`etat-coffre.json.en-cours.json`), puis la même demande est relancée : elle doit retrouver la
  même transaction, jamais payer deux fois.
- Tous les 6 passages : un dépôt de 1 TKAS par l'adresse de dépôt (sas) du coffre, vérifié versé.
- Le dernier jour (à partir du 6 décembre 20 h UTC) : le coffre est fermé, l'argent revient à la trésorerie.
  Un lancement manuel avec « fermer » coché le ferme tout de suite.

Où lire les résultats, sur la branche `testnet-journal` :

- `testnet/endurance/mesures.jsonl` : une ligne JSON par passage (frais et masse réels quand
  l'indexeur les donne, solde et pièces du coffre, issue de chaque étape, anomalies) ;
- `testnet/journal.md` : une ligne courte par passage, commençant par « endurance n° » ;
- `testnet/endurance/etat-public.json` : le mandat suivi (identifiant, adresse du coffre, phase).

Toute anomalie (double paiement, pièce perdue, borne dépassée, erreur inattendue) est écrite
« ANOMALIE » et le passage échoue, ce qui prévient le propriétaire. La clé de l'agent et les fichiers
de la console ne sont jamais publiés en clair : ils sont dans `etat-prive.tar.gz.enc`, chiffré avec
une clé dérivée du secret `VAULT_PHRASE`.
