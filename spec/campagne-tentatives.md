# Overspend campaign on Kaspa testnet-10 / Campagne de tentatives de dépassement

*English first · [Français plus bas](#français)*

**What this is.** Automated attempts made **by Plafond itself** against its own campaign vault, on
Kaspa's test network (testnet-10, test coins with no value). Every line of the log is labelled
`"etiquette": "tentative automatisée par Plafond"` (automated attempt by Plafond), so it cannot be
mixed up with attempts made by anyone else. This is a demonstration on a test network, not an audit.

**What one attempt is.** A real transaction, signed with the vault's agent key, different from every
other one, that presents the vault's real script and breaks exactly one rule of the contract:

| Kind (`genre`) | What the transaction tries | Expected node answer |
|---|---|---|
| `au-dela-du-maximum` | pay more than the maximum per payment (by 1 to 1,000,000 sompi), while announcing exactly the wait that amount would need, on a coin old enough | `script ran, but verification failed` |
| `trop-tot` | pay an allowed amount, but announce a shorter wait than that amount requires | `failed to verify the signature script: Unsatisfied lock time` (the age check inside the script) |

It is sent to a public node with no local check. **Only** attempts where the node ran the vault's
script and the targeted rule failed are counted (`"issue": "refusee-par-le-contrat"`). Anything else
(node unreachable, another reason) is logged as `autre-issue-non-comptee` and not counted. An accepted
attempt would be logged as `ALERTE-ACCEPTEE` and stop the campaign.

**What a refusal proves, and what it does not.** A refused transaction is **not** recorded on the
blockchain: the network rejects it. The evidence is this log, which keeps each signed transaction in
full (`transactions-*.jsonl.gz`, Kaspa RPC format) with its id, the node and the node's exact answer.
Anyone can send a logged transaction to a testnet-10 node again while the vault coin it spends has not
moved, and should get the same refusal. The contract rules themselves are also checked by the tests
against Kaspa's script engine (`cli/src/lignee.rs`, `cli/src/campagne.rs`). The campaign tests two rules of the contract; it does not show that the contract has no other flaw.

**Correction, 3 December 2026.** Before this date, the hourly public agent's forced over-cap payment
rebuilt the vault script with an inflated capacity. Nodes refused those payments because the script
was not the vault's own, without running the cap rule; those refusals did not demonstrate the rule
and are not counted here. The tool now always presents the vault's real script.

**Where.** Workflow `.github/workflows/campagne.yml`; log on branch `testnet-journal`, folder
`testnet/campagne/` (`journal.jsonl`: one line per attempt, numbered `n`).

## Français

**De quoi il s'agit.** Des tentatives automatisées **par Plafond lui-même** contre son propre coffre de
campagne, sur le réseau de test de Kaspa (testnet-10, jetons de test sans valeur). Chaque ligne du
journal porte `"etiquette": "tentative automatisée par Plafond"`, pour ne pas la confondre avec les
tentatives de tiers. C'est une démonstration sur un réseau de test, pas un audit.

**Une tentative.** Une vraie transaction, signée par la clé d'agent du coffre, différente de toutes les
autres, qui présente le vrai script du coffre et viole une seule règle du contrat : paiement au-delà du
maximum (`au-dela-du-maximum`), ou paiement permis mais avant l'attente exigée (`trop-tot`). Elle est
envoyée à un nœud public sans contrôle local. **Seules** comptent les tentatives où le nœud a exécuté
le script du coffre et où la règle visée a échoué. Toute autre issue est journalisée à part, non
comptée ; une tentative acceptée serait une alerte et arrêterait la campagne.

**Ce qu'un refus prouve, et ce qu'il ne prouve pas.** Une transaction refusée n'est **pas** inscrite
sur la chaîne. La preuve est ce journal, qui garde chaque transaction signée complète, son identifiant,
le nœud et sa réponse exacte. N'importe qui peut renvoyer une transaction du journal à un nœud tant
que la pièce qu'elle dépense n'a pas bougé. Les règles sont aussi vérifiées par les tests avec le
moteur de scripts de Kaspa. La campagne teste deux règles du contrat ; elle ne montre pas que le contrat n'a pas d'autre faille.

**Correction du 3 décembre 2026.** Avant cette date, le paiement forcé de l'agent public présentait au
réseau un script reconstruit avec une capacité gonflée : les nœuds le refusaient parce que ce n'était
pas le script du coffre, sans exécuter la règle du plafond. Ces refus ne démontraient pas la règle et
ne sont pas comptés ici. L'outil présente désormais toujours le vrai script du coffre.
