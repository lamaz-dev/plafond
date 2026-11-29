# Plafond : synthèse d'architecture et de sécurité

*Porte d'entrée pour un relecteur ou un auditeur. 29 novembre 2026. English: [`audit-summary.md`](audit-summary.md).*

**Contrats :** `contracts/coeur.sil` (cœur v0.9.2, 550 octets) et `contracts/sas.sil` (sas v0.2.1, 264 octets),
compilateur SilverScript figé `7eb04634`, empreintes dans `contracts/EMPREINTES.txt`.
**Réseau :** Kaspa (covenants, lignées KIP-20). **Statut :** essayé sur testnet-10, **non audité**, aucun déploiement mainnet.

## 1. Le principe
Un coffre non dépositaire encadre le budget d'un agent IA. Les fonds sont dans des contrats dont Plafond n'a
pas la clé de dépense.
- **Rythme imposé par le consensus.** Pour dépenser `s` sompi (frais compris), une pièce du coffre doit avoir
  attendu `ceil(s × R / C)` unités DAA (verrou relatif, `OpCheckSequenceVerify`). Ni compteur, ni oracle,
  ni date fournie par l'agent.
- **Identité = adresse + lignée.** Un coffre est le couple (script, identifiant de lignée KIP-20). La création
  ouvre `k` pièces (1 à 4) ; chaque dépense laisse au plus une héritière par pièce : pas de pièce ajoutée,
  pas de fusion. D'autres pièces peuvent se trouver à la même adresse sans faire partie du coffre.
- **Rechargement sans clé.** Un dépôt à l'adresse du sas ne peut que regonfler une pièce de la lignée
  (sans signature) ou revenir à l'adresse de retour (clé du propriétaire).
- **Propriétaire.** Rechargement, retrait partiel (frais au rythme du contrat) ou gel, seulement vers le
  coffre ou l'adresse de retour fixée à la création.

## 2. La borne
Pour un coffre de `k` pièces, de capacité `C` (sompi) et de période `R` (unités DAA), sur toute fenêtre de `D` :

**perte ≤ k × (C + C·D/R)**, plus au plus `C` par pièce, une seule fois, si une pièce est gelée (F4).

- Tient **sous les hypothèses du §4**, même si la clé de l'agent et celle du propriétaire sont volées, quels
  que soient les dépôts, rechargements, retraits partiels et pièces envoyées par des tiers.
- **Unités.** Exacte en sompi et en blocs DAA. En devise, elle suit le cours du KAS ; en temps réel, elle
  suit la cadence du réseau (environ 10 blocs par seconde aujourd'hui ; si elle augmente, l'agent dépense
  plus vite par heure, R6).

## 3. Ce qui est vérifié
| Couche | Méthode | Résultat | Document |
|---|---|---|---|
| Preuve | démonstration écrite, lemmes, sabotages | borne par fenêtre glissante, k emplacements | `borne-de-perte-v0.9.md` |
| Arithmétique et récurrence | solveur SMT (Z3) | délai dans `[0, 2^32)` ; équivalence exacte, au sompi près, entre la règle du script et celle de l'outil pour les coffres créés par l'outil (sinon le moteur refuse : R59) ; borne par pièce prouvée par récurrence sur les 7 transitions ; chaque règle retirée la casse | `preuve-machine-v0.9.2.md`, `tools/z3/` |
| Bytecode | lecture opcode par opcode, exécution symbolique | les 26 `require` du cœur et les 10 du sas présents dans le bytecode, aucun manquant ; le compilateur n'ajoute que taille de signature et contrôle `[0, 2^32)` ; empreintes recalculées identiques à celles publiées | `coeur-bytecode-v0.9.2.md` |
| Tests | vrai moteur `kaspa-txscript` 2.2.0 | 250 tests ; pour le cœur v0.9.2 : 105 attaques refusées, 41 sabotages détectés, fuzzing d'état | `borne-de-perte-v0.9.md` §9.8 |
| Revues adverses | boîte noire (contrats nus), chasse sur le bytecode brut, relectures externes | aucun vol, aucun contournement | `cycles/`, `red-team/` |
| Outil face au réseau | modèle de réorganisations, échecs apparents | achats non comptés deux fois ; un paiement qui semble échouer n'est jamais repayé avec une autre pièce (agent, relais x402) | `red-team/chaos-reseau-2026-11-29.md` |
| Réseau réel | testnet-10, 28 et 29 nov. 2026 | création, versement d'un dépôt sans signature, paiement d'un agent connecté, dépassement refusé, retrait partiel, fermeture | `essai-testnet-2026-11-28-v0.9.2.md`, branche `testnet-journal` |
| Console et passerelle | test d'intrusion, boîte blanche (site malveillant dans un autre onglet, autre programme de la machine, agent compromis, vendeur malveillant) | tenu : autre site, DNS rebinding, CORS, cadres, rejeu du ticket, injection dans la page, fuite de clés, falsification des adresses affichées ; corrigé : mandat à adresse de retour extérieure sans mot de passe (P2), arrêt du programme par une seule requête (P1, P1b, copie corrigée de `tiny_http`), reçu du vendeur dans le journal (P4), contrôles du cours (P6) ; 13 points mineurs notés | `red-team/intrusion-console-2026-11-29.md` |
| Chaîne d'approvisionnement | `cargo deny` à chaque envoi, SBOM SPDX et attestations de provenance à chaque release, `./verify-proof.sh` (recompilation, empreintes, tests, Z3) | licences et sources contrôlées ; une alerte connue sur une dépendance du compilateur figé, sans chemin utilisé, documentée | `cli/deny.toml`, `THIRD-PARTY.md` |
| Endurance | testnet-10, un passage par heure du 29 nov. au 6 déc. 2026 (paiements, coupure et reprise, dépôts, contrôle des bornes) | en cours | `testnet/README.md`, branche `testnet-journal` |

## 4. Hypothèses et limites assumées
**Hypothèses.** Règles de lignée et de verrou relatif du consensus Kaspa telles que copiées dans les tests ;
compilateur figé ; coffre créé par l'outil (réglages bornés : `C × (R + 1) ≤ 2^63 − 1`).

**Limites connues.**
1. **Marge au gel (F4).** La branche « gel » ne contrôle que sa propre sortie (adresse de retour, au moins
   `v − C`) : une clé de propriétaire volée peut envoyer au plus `C` par pièce, une fois, chez un tiers.
2. **Intégration vendeur (F2).** `pay` ne vérifie pas que la sortie du bénéficiaire ne porte aucune lignée :
   un vendeur qui vérifie lui-même doit la refuser (le relais x402 de Plafond n'est pas exposé).
3. **Ancrage de l'identité.** La vérification d'une adresse de dépôt part de la clé publique du propriétaire,
   que le payeur doit connaître par un autre canal ; une fausse fiche cohérente avec une fausse clé passe
   pour qui ne connaît pas la vraie.
4. **Quorum de nœuds.** « Adresse vérifiée » exige l'accord de deux nœuds publics, dont l'indépendance réelle
   n'est pas vérifiée.
5. **Outil.** Mémoire des demandes du routeur et de la passerelle perdue au redémarrage ; fermeture annulée
   par une réorganisation de plus de ~10 s non couverte.
6. **Cours affiché.** Le cours vient d'une source extérieure, contrôlée (plausibilité, cohérence entre devises,
   sauts) ; une première lecture fausse mais cohérente passe encore. La borne, elle, est en monnaie du réseau.
7. **Poste du propriétaire.** Un programme malveillant qui lit les fichiers de l'utilisateur ou la mémoire
   de la console n'est pas couvert ; le plan de réponse à incident est dans `INCIDENT-RESPONSE.md`.

**À examiner en priorité par un auditeur.**
- Le passage de 1 emplacement (prouvé par la machine) à `k` emplacements sous les règles KIP-20.
- Le lien entre le source, les 550 octets compilés et le modèle du solveur (transcrit à la main).
- Le comportement mainnet : frais et masse KIP-9 sous congestion, relais des dépenses sans signature, mises
  à jour du nœud (prévu : pilote à très petits montants après l'audit, `ROADMAP.md`).
