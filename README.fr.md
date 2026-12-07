<p align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/plafond-logo-transparent.png">
  <img src="docs/assets/plafond-logo-transparent-clair.png" alt="Plafond" width="360">
</picture>
</p>

<h3 align="center">Tout le monde vend des limites. Personne ne les prouve. Plafond prouve.</h3>

<p align="center">Plafond limite ce que vos agents IA peuvent dépenser, avec une limite imposée par le réseau Kaspa (aujourd'hui son réseau de test), dans les règles du coffre, même si la clé d'un agent fuit. Votre entreprise pourra produire une attestation de son exposition maximale, que son assureur ou son auditeur pourra vérifier par lui-même, sans passer par nous.<br><sub>Réseau de test seulement, pas encore audité : n'utilisez pas de vrais fonds.</sub></p>

<p align="center">
<a href="https://github.com/lamaz-dev/plafond/actions/workflows/ci.yml"><img alt="Tests" src="https://github.com/lamaz-dev/plafond/actions/workflows/ci.yml/badge.svg?branch=main"></a>
<a href="https://github.com/lamaz-dev/plafond/releases"><img alt="Release" src="https://img.shields.io/github/v/release/lamaz-dev/plafond?include_prereleases&label=release"></a>
<a href="LICENSE"><img alt="License: ISC" src="https://img.shields.io/badge/license-ISC-blue"></a>
<img alt="Network: testnet-10" src="https://img.shields.io/badge/network-testnet--10-orange">
</p>

<p align="center"><a href="https://lamaz-dev.github.io/plafond/">Site</a> · <a href="https://github.com/lamaz-dev/plafond/releases">Télécharger</a> · <a href="GATEWAY.fr.md">Passerelle</a> · <a href="DEMO.fr.md">Lancer la démo</a> · <a href="ROADMAP.md">Feuille de route</a> · <a href="SECURITY.md">Sécurité</a></p>

# Plafond

Des limites de dépense pour agents IA, imposées par des covenants Kaspa. Le projet s'appelait auparavant `kaspa-agent-vault`.

Les agents ne se verront confier de l'argent à grande échelle que si leur exposition financière est mesurable, vérifiable et imposée par le réseau. Plafond répond en permanence à une seule question, en quatre chiffres :

| | |
|---|---|
| **Perte maximale maintenant** | ce qui pourrait partir si tous les agents devenaient hostiles à l'instant |
| **Perte maximale sur 24 h** | la même chose, sur les prochaines 24 heures |
| **Imposé par le réseau** | ce que le réseau impose lui-même |
| **Hors limite** | ce que le réseau n'atteint pas, dit clairement |

Les budgets, coffres et modes de paiement sont les moyens ; la perte maximale, imposée par le réseau, est le produit ([spécification du moteur](spec/moteur-de-risque.md)).

**Notre recommandation :** l'agent paie le vendeur directement en KAS depuis son coffre (en cours). En KAS, la limite est tenue par le réseau jusqu'au paiement du vendeur. Avec une carte, elle s'arrête à la recharge.

*[English](README.md) · Français*


## Essayer en 3 étapes (réseau de test, sans installation)

1. **Téléchargez** le fichier de votre système depuis la [dernière version](https://github.com/lamaz-dev/plafond/releases) et décompressez-le.
2. **Lancez** `Plafond.bat` (Windows) ou `./plafond` (Linux, macOS) : la console s'ouvre dans votre navigateur, avec un compte d'essai et deux adresses.
3. **Obtenez des pièces de test gratuites** sur le [faucet testnet-10](https://faucet-tn10.kaspanet.io/) pour l'adresse de trésorerie, puis *Créer un budget* et *Tester l'agent* : un paiement au-delà du plafond est envoyé au réseau avec le vrai script du coffre et doit être refusé par le contrat, puis un petit paiement passe (corrigé en v0.9.6 ; les versions précédentes présentaient un autre script, voir la [correction](spec/campagne-tentatives.md#français)).

Vous préférez la ligne de commande ou compiler vous-même ? Voir [Compiler et tester](#compiler-et-tester) et [DEMO.fr.md](DEMO.fr.md).

**État**

- ✅ testnet-10
- ✅ **règle sans mémoire depuis le cœur v0.7 (archivé)** : 289 octets, 5 paramètres, une seule règle pour l'agent (attendre en proportion de ce qu'il dépense), imposée par le verrou relatif du réseau ([contrat](contracts/archive/coeur-v0.7.sil))
- ✅ **destinataire imposé, facultatif** (cœur v0.11, 682 octets, ce que l'outil crée pour un coffre à destinataire à partir de la v0.11.0 ; essayé sur testnet-10 le 7 déc. 2026) : fixé à la création, il fait que `pay` n'accepte qu'un paiement vers un seul script. Le réseau borne alors combien l'agent dépense et à qui : tant que les règles du coffre tiennent, une clé d'agent volée ne peut payer que ce destinataire, au rythme du coffre. Le réseau impose le script du destinataire, pas qui le contrôle : vérifiez l'adresse du destinataire à la création. Les frais de paiement sont alors au plus le quart de ce que reçoit le destinataire, et celui-ci reçoit une pièce ordinaire, sans identifiant de covenant. Sans lui, `pay` se comporte comme en v0.9.2 ([cœur v0.11](contracts/coeur.sil), bytecode [v0.10](spec/coeur-v0.10-bytecode.md) et [v0.11](spec/coeur-v0.11-bytecode.md), notes red team [v0.10](spec/red-team/coeur-v0.10-2026-12-03.md) et [v0.11](spec/red-team/coeur-v0.11-2026-12-03.md))
- ✅ **coffre à lignée avec sas de recharge sans clé** (ce que l'outil crée pour un coffre sans destinataire imposé ; essayé sur testnet-10, voir le [rapport](spec/essai-testnet-2026-11-28-v0.9.2.md)) : cœur v0.9.2 (550 octets) et une adresse de dépôt (sas) de 264 octets. Le coffre est une lignée KIP-20 de pièces dont le nombre est fixé à la création et ne peut jamais grandir : le plafond tient pour tout le coffre, sur toute fenêtre, même sous attaque. L'argent envoyé au sas ne peut que regonfler une pièce de cette lignée ou revenir à l'adresse de retour ; une pièce de poussière envoyée à l'adresse du coffre ne peut ni recevoir de dépôt, ni être dépensée par l'agent. La v0.9.2 ajoute le retrait partiel : le propriétaire reprend une partie d'une pièce vers l'adresse de retour sans fermer le coffre, avec des frais limités au rythme d'un paiement d'agent (une clé de propriétaire volée ne peut pas vider le coffre en frais) ; et tout ce qui part vers l'adresse de retour est une pièce ordinaire, sans aucun identifiant de covenant ([cœur v0.9.2](contracts/archive/coeur-v0.9.2.sil), [sas v0.2.1](contracts/sas.sil), [preuve](spec/borne-de-perte-v0.9.md), notes red team : [lignée](spec/red-team/lignee-2026-11-27.md), [retrait partiel](spec/red-team/retrait-2026-11-27.md), [v0.9.2](spec/red-team/coeur-v0.9.2-2026-11-28.md))
- ✅ **adresse de retour** : même avec la clé du propriétaire, l'argent du coffre ne peut aller qu'au coffre ou à l'adresse de retour choisie à la création (par défaut la trésorerie du propriétaire ; au choix un Ledger, un multisig ou un conservateur), sauf au plus `C` par pièce, une fois, lors d'un gel : la marge de frais du gel peut partir chez un tiers au lieu des mineurs ([F4](spec/red-team/coeur-v0.9.2-2026-11-28.md))
- ✅ **borne de perte** : un coffre créé avec `k` pièces (1 à 4) perd au plus `k × (C + C·D/R)` sur toute fenêtre de `D` unités DAA (plus au plus `C` par pièce, une fois, si une pièce est gelée), et environ `k × C·t/R` depuis sa création, dans la limite de son capital, quoi que fasse l'agent ; l'étape par pièce est aussi vérifiée par la machine, par récurrence avec un solveur SMT ([rapport](spec/preuve-machine-v0.9.2.md)) ; démontrée sur papier et vérifiée par des tests contre le vrai moteur de script Kaspa ([preuve v0.9](spec/borne-de-perte-v0.9.md)). Exacte en KAS et en blocs du réseau : en euros, elle suit le cours du KAS, et le rythme accélère si le réseau produit plus de blocs par seconde ([modèle de menace R6](spec/threat-model.md))
- ✅ **synthèse de sécurité d'une page pour les relecteurs** : [spec/synthese-audit.md](spec/synthese-audit.md)
- ✅ reproductible en une commande : `./verify-proof.sh`
- ✅ tests automatiques à chaque envoi, longue campagne de fuzzing chaque semaine
- ✅ **passerelle d'entreprise** : un seul point d'entrée pour plusieurs agents, sans clé de propriétaire, clés d'API stockées en empreinte, arrêt d'urgence persistant, journal d'audit chaîné ([GATEWAY.fr.md](GATEWAY.fr.md))
- ⚠️ relectures adverses automatisées seulement ; pas encore d'audit humain indépendant
- ⚠️ aucun déploiement sur le réseau principal ; ne pas utiliser avec de vrais fonds

Historique : jusqu'à la v0.5.1, le coffre était un seau à jetons avec état et lignée KIP-20 ([preuve v0.5.1](spec/borne-de-perte.md)) ; l'outil sait toujours geler ces coffres. Avis de sécurité : [faille de rythme v0.4, corrigée en v0.5](spec/advisories/2026-11-20-v0.4-temps-mis-de-cote.md) · [constats de la première relecture adverse (automatisée), corrigés en v0.5.1](spec/advisories/2026-11-20-v0.5-relecture-independante.md).
Signalez les failles en privé, comme indiqué dans [SECURITY.md](SECURITY.md).

## Vue d'ensemble

Un agent paie seul ses services (HTTP 402 / x402), mais il ne peut pas dépasser le budget fixé par son
propriétaire : la limite est imposée par un covenant, donc le réseau refuse un dépassement même si les clés
et le logiciel de l'agent sont compromis.

Comment l'argent circule (cœur v0.9.2 et sas v0.2.1) :

```mermaid
flowchart LR
    T["Trésorerie du propriétaire"] -->|"création : k pièces (1 à 4), une lignée KIP-20"| V["Coffre<br/>coeur.sil"]
    A["Clé de l'agent"] -.->|signe| V
    V -->|"paiement : au plus C par dépense,<br/>attente ceil(s × R / C) blocs"| P["Vendeur"]
    D["N'importe qui<br/>(service d'achat par carte, conservateur, portefeuille)"] -->|dépôt| S["Sas de dépôt<br/>sas.sil"]
    S -->|"versement sans clé, uniquement dans la lignée du coffre"| V
    V -->|"propriétaire : gel ou retrait partiel"| R["Adresse de retour<br/>(choisie à la création)"]
    S -->|"propriétaire : renvoi d'un dépôt"| R
```

Pire cas sur toute fenêtre de `D` blocs : `k × (C + C·D/R)`, plus au plus `C` par pièce, une fois, si une
pièce est gelée, même si la clé de l'agent et celle du propriétaire sont toutes deux volées.

Le dépôt contient le contrat du coffre, des modes de paiement et un outil de démonstration :

- [`contracts/coeur.sil`](contracts/coeur.sil) (cœur v0.11, 682 octets : le cœur v0.9.2 plus le destinataire imposé facultatif, pour les coffres à destinataire ; les coffres sans destinataire utilisent le [cœur v0.9.2](contracts/archive/coeur-v0.9.2.sil), archivé à l'identique) : pour dépenser `s`, une pièce
  du coffre doit avoir au moins `ceil(s × R / C)` unités DAA d'ancienneté, ce que le réseau vérifie lui-même
  (verrou relatif). Pas de compteur, pas d'heure fournie par l'agent. Le coffre est une **lignée KIP-20** de
  `k` pièces (1 à 4) fixée à la création : **le coffre s'identifie par son adresse et sa lignée, jamais par
  l'adresse seule** (d'autres pièces peuvent se trouver à la même adresse sans en faire partie). Paramètres :
  propriétaire, agent, capacité `C` (plafond par achat), période `R`, adresse de retour. Agent : un
  bénéficiaire par dépense, une seule entrée. Propriétaire : recharge, retrait partiel (frais au rythme du
  contrat) ou gel, uniquement vers le coffre ou l'adresse de retour (gel : au plus `C` par pièce, une fois,
  peut partir ailleurs, [F4](spec/red-team/coeur-v0.9.2-2026-11-28.md)). Borne de perte : `k × (C + C·D/R)`
  sur toute fenêtre `D` ([preuve](spec/borne-de-perte-v0.9.md)).
- [`contracts/sas.sil`](contracts/sas.sil) (sas de dépôt v0.2.1, 264 octets) : une adresse de dépôt sans clé
  qui ne peut verser que dans la lignée de son coffre ou revenir à l'adresse de retour
  ([vérification](spec/verification-sas.md)).
- [`contracts/README.md`](contracts/README.md) : quel contrat sert à quoi. [`contracts/archive/`](contracts/archive/) : versions précédentes, gardées pour référence.
- [`contracts/agent_budget.sil`](contracts/agent_budget.sil) (AgentBudget v0.5.1, ancien cœur) : gardé pour
  pouvoir geler les coffres existants.
- [`contracts/delivery_escrow.sil`](contracts/delivery_escrow.sil) (DeliveryEscrow v0.3) : paiement à la
  livraison. Le vendeur réclame avec la signature Schnorr d'un vérificateur sur
  `blake2b(requestHash ‖ resultHash ‖ outpoint du séquestre)`, donc une preuve paie un seul séquestre ; sans
  elle, n'importe qui peut rembourser le propriétaire après un délai relatif.
- [`cli/`](cli/) : déployer, payer, séquestre et un vendeur x402 de démonstration sur testnet-10.

Le profil de paiement x402 utilisé par le vendeur est spécifié dans
[`spec/kaspa-covenant-budget-v0.md`](spec/kaspa-covenant-budget-v0.md) (brouillon).

## Compiler et tester

La chaîne d'outils est figée dans `cli/rust-toolchain.toml`.

```bash
cd cli
cargo test --release --locked
```

Cela lance les tests de l'outil, dont des tests de propriétés avec état (proptest) qui exécutent chaque
transaction avec `kaspa-txscript` et comparent le résultat à un modèle de référence. Pour une campagne plus longue :

```bash
FUZZ_CASES=5000 cargo test --release --locked coeur::
```

Les tests des contrats tournent avec le compilateur SilverScript figé :

```bash
git clone https://github.com/kaspanet/silverscript /tmp/silverscript
git -C /tmp/silverscript checkout 7eb04634bfbae5350c1808efc7e34c4efa7f93af
cp tests/*.rs contracts/*.sil /tmp/silverscript/silverscript-lang/tests/
cd /tmp/silverscript
cargo test --release -p silverscript-lang --test coeur_tests --test agent_budget_tests --test delivery_escrow_tests --test ardoise_tests
```

## Bytecode reproductible

```bash
cd cli
cargo build --release --locked
./target/release/vault-cli empreintes | diff - ../contracts/EMPREINTES.txt
```

La CI fait cette vérification à chaque envoi.

## Testnet-10

Les commandes sont lancées par GitHub Actions depuis [`testnet/commande.txt`](testnet/commande.txt) et
consignées dans [`testnet/journal.md`](https://github.com/lamaz-dev/plafond/blob/testnet-journal/testnet/journal.md). On y trouve notamment :

- des paiements au-delà du plafond par paiement ([L83](https://github.com/lamaz-dev/plafond/blob/testnet-journal/testnet/journal.md#L83)) et au-delà du budget restant
  ([L104](https://github.com/lamaz-dev/plafond/blob/testnet-journal/testnet/journal.md#L104)), refusés par la vérification du script ;
- une fausse preuve de livraison refusée ([L292](https://github.com/lamaz-dev/plafond/blob/testnet-journal/testnet/journal.md#L292)), un remboursement anticipé refusé par le
  verrou de séquence ([L312](https://github.com/lamaz-dev/plafond/blob/testnet-journal/testnet/journal.md#L312)) puis accepté après le délai ;
- un paiement de 0,01 TKAS refusé avec une masse de stockage de 1 000 055 grammes, l'unité de masse de Kaspa ([L337](https://github.com/lamaz-dev/plafond/blob/testnet-journal/testnet/journal.md#L337)),
  la valeur calculée par `cli/src/masse.rs`. Le plus petit paiement depuis un coffre est d'environ 0,02 KAS.

L'outil affiche ses messages en français.

## Documentation

- [spec/README.md](spec/README.md) : index des spécifications actuelles (commencer ici) ; [spec/synthese-audit.md](spec/synthese-audit.md) : synthèse de sécurité d'une page.
- [spec/descriptor-v0.9.2.md](spec/descriptor-v0.9.2.md) : pour les portefeuilles, explorateurs et indexeurs (reconnaître un coffre, construire chaque dépense ; en anglais).
- [INCIDENT-RESPONSE.md](INCIDENT-RESPONSE.md), [THIRD-PARTY.md](THIRD-PARTY.md) : plan de réponse à incident, composants tiers.
- [spec/threat-model.md](spec/threat-model.md) : risques, parades et tests qui les couvrent.
- [spec/invariants.md](spec/invariants.md) : invariants et tests de propriétés.
- [contracts/ardoise.sil](contracts/ardoise.sil) : l'ardoise (prototype) : micropaiements répétés à un même vendeur, signés hors chaîne par l'agent et réglés en une seule transaction ; contrat et tests faits ; commandes `ardoise-ouvrir`, `ardoise-bon`, `ardoise-clore`, `ardoise-rembourser` (testnet).
- [spec/moteur-de-risque.md](spec/moteur-de-risque.md) : le moteur de risque : perte maximale maintenant, sur 24 h, par agent et par vendeur, et ce que le réseau ne couvre pas.
- [spec/pre-audit.md](spec/pre-audit.md) : périmètre, formes de transaction, hypothèses de consensus, questions ouvertes.
- [MCP.md](MCP.md) : serveur MCP pour agents IA (`vault-cli agent-mcp`) et kit Python (`sdk/python/plafond_agent`) : un agent consulte son coffre et paie ; les limites restent imposées par le réseau (en anglais).
- [BUG-BOUNTY.md](BUG-BOUNTY.md) : règles de la prime aux bugs prévue.

## Travaux voisins

Plusieurs projets Kaspa travaillent sur le même problème : laisser un logiciel payer seul sans lui
confier toutes les clés. Plafond a commencé le 18 nov. 2026, après la plupart d'entre eux ; il
s'appuie sur leurs idées et ne prétend pas être le premier.

- **PolicyVault** (kenshido) : coffre à règles pour agents, sur le réseau principal depuis août 2026.
- **SompiVault** (elldeeone) : coffre à covenant ; Plafond reprend son principe de recharge comptée
  depuis le score DAA d'inscription du coffre (`OpTxInputDaaScore`, menace R34).
- **Kaspa x402** (elldeeone) : le profil de paiement x402 pour Kaspa. Le profil de Plafond l'étend
  et réutilise ses vecteurs de test sous licence MIT (voir [PROVENANCE.md](cli/vecteurs/kaspa-x402/PROVENANCE.md)).
- **k402 / kx402** (Kali123411) : paiements de style x402 sur Kaspa.
- **Warda** : contrôle des dépenses d'agents.

Ce sur quoi Plafond se concentre : un pire cas fixé à la création du coffre et imposé par le covenant
lui-même (agent compromis et vendeur malhonnête réunis ne peuvent pas le dépasser), avec une preuve écrite
([spec/borne-de-perte-v0.9.md](spec/borne-de-perte-v0.9.md)), une partie vérifiée par la machine
([spec/preuve-machine-v0.9.2.md](spec/preuve-machine-v0.9.2.md)), des tests contre le vrai moteur de script,
et toutes les sources, tests et empreintes publics. Corrections bienvenues dans une issue.

## Licence

ISC, voir [LICENSE](LICENSE).
