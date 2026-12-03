# Cœur v0.11 (frais bornés, pièce ordinaire au destinataire imposé) : note Red Team du 3 décembre 2026

Objet : `contracts/coeur.sil` (cœur v0.11, 682 octets) et l'outil autour de lui (`cli/src/coeur.rs`,
`lignee.rs`, `coffre.rs`, `coffre092.rs`, `attestation.rs`, `main.rs`). La v0.11 ne diffère de la
v0.10 (`contracts/archive/coeur-v0.10.sil`) que dans `pay`, et seulement à destinataire imposé :
(1) `frais = valeur de l'entrée − sortie 1 − sortie 0 ≤ 3 000 000` ; (2) `OpOutputCovenantId(0)` nul.
Elle vise les limites D1 et F2 de `spec/red-team/coeur-v0.10-2026-12-03.md`.

Méthode : relecture indépendante, objectif hostile, sans se fier aux tests existants. Bytecode lu
opcode par opcode (`spec/coeur-v0.11-bytecode.md`) ; banc local avec le vrai moteur
(`kaspa-txscript` 2.2.0), le calculateur de masse du consensus (`kaspa-consensus-core` 2.1.0) et le
compilateur figé (`7eb04634`). Aucune transaction envoyée sur un réseau, aucun commit, contrat non
modifié. Tests ajoutés dans `cli/src/lignee_v011_tests.rs` (module `lignee::tests::v011`).

## Verdict

**Le contrat fait ce qu'il dit, transaction par transaction.** Le bloc ajouté (22 octets) est juste :
ordre des soustractions, débordements, signe du seuil, `OpOutputCovenantId`, `OpPick 2` et `OpDrop`
vérifiés dans le bytecode et sur le moteur. La v0.11 n'accepte, par construction, aucune transaction
que la v0.10 refuse, et aucune transaction à destinataire imposé où le destinataire reçoit moins que
la dépense moins 3 000 000 n'est acceptée. Les deux règles sont porteuses (sabotages du source et,
indépendamment, de 15 octets du bytecode : 14 vus, 1 mutant équivalent). La borne de perte est
inchangée ; `CB_PAY` suffit.

**Mais « D1 fermée » est trop fort, et le seuil a un coût de disponibilité.** La règle borne les
frais de *chaque* paiement, pas leur part dans la dépense : une clé d'agent volée qui enchaîne des
paiements au plus petit montant que le réseau accepte envoie **environ 60 % de la dépense aux
mineurs** (54 % du plafond par période dans les réglages du mandat d'endurance) ; si elle mine, ces
frais sont à elle (R1). Et parce que le seuil est un montant fixe écrit à vie dans le script, alors
que les blocs pleins se paient au gramme de masse **de stockage**, l'agent d'un coffre à 0,5 TKAS par
achat ne peut plus payer du tout au-delà d'environ **125 sompi/g**, et les petits paiements bien avant
(R2). Le propriétaire garde la main dans tous les cas.

**Outil : un défaut corrigé** (O1, un fichier d'état de coffre v0.10 relu comme un coffre v0.11 :
le coffre paraissait vide et sa fermeture accusait le fichier) et un libellé corrigé (O2). L'outil ne
construit aucun paiement que le contrat refuserait.

| Réf. | Sujet | Gravité | Statut |
|---|---|---|---|
| C1 | Bytecode : bloc de 22 octets, pile, ordre, débordement, signe, `OpPick`, `OpDrop` | — | **tient** |
| C2 | Transaction acceptée par la v0.11 et refusée par la v0.10 | — | **aucune** (par construction et différentiel) |
| C3 | Destinataire recevant moins que dépense − 3 000 000 | — | **aucune** (seuil exact au sompi, jusqu'à MAX_SOMPI) |
| C4 | Lignées sur la sortie 0 (genèse, lignée du coffre, autre lignée) | — | **toutes refusées** |
| C5 | Sabotage de chaque règle (source et bytecode) | — | **vu par le banc** (1 mutant équivalent) |
| C6 | Budget de calcul `CB_PAY` | — | **suffit** : 102 048 unités sur 129 999 |
| R1 | D1 cumulée : ~60 % de la dépense en frais par paiements minimaux | moyenne | **ouvert**, à décider |
| R2 | Seuil fixe vs prix du gramme : agent bloqué sous congestion | moyenne | **ouvert**, à décider |
| R3 | Sortie 0 nulle ou miette acceptées par le script seul | information | consensus et KIP-9 les refusent |
| O1 | État d'un coffre v0.10 relu en v0.11 (coffre « vide », fermeture refusée à tort) | moyenne | **corrigé** |
| O2 | `etat` annonçait « cœur v0.10 » pour un coffre v0.11 | faible | **corrigé** |
| O3 | Fermeture de l'essai v0.10 (`testnet/commande.txt`) exécutée par l'outil v0.11 ? | à vérifier | point à décider |
| O4 | Textes : « D1 FERMÉE », messages « v0.10 » dans les tests v0.11 | faible | non corrigé |
| O5 | Paiement de 0 sompi : division par zéro dans le calcul de masse (hors v0.11) | faible | non corrigé, signalé |

## 1. Le contrat

### C1. Le bytecode (spec/coeur-v0.11-bytecode.md)

Bytecode v0.11 = v0.10 + 22 octets aux octets 213–234, juste avant l'`OpEndIf` du destinataire
imposé ; tout le reste est identique (empreintes recalculées : `13e5ac6b…` imposé, `2c8582c9…` libre,
celles de `contracts/EMPREINTES.txt`). Lu opcode par opcode :
`OpTxInputIndex OpTxInputAmount 1 OpTxOutputAmount OpSub 0 OpTxOutputAmount OpSub` donne
`v_e − v_1 − v_0` (`OpSub` calcule `a − b`, `b` au sommet, `checked_sub`) ; `OpDup <c0c62d>
OpLessThanOrEqual OpVerify` vérifie `frais ≤ 3 000 000` (nombre positif, encodage minimal, bornes
comprises) ; `0 OpOutputCovenantId 2 OpPick OpEqual OpVerify` compare l'identifiant de lignée de la
sortie 0 (32 octets nuls s'il n'y en a pas) à `libre` (profondeur 2 : `[…, libre, frais, cov₀]`) ;
`OpDrop` retire `frais`. Pile d'arrivée et de sortie : `[agentSig, moi, libre]`. Coffre libre : les
octets 175–234 sont sautés.

### C2. Rien de plus permissif que la v0.10

Par construction : le bloc n'a ni saut ni effet hors pile, son effet net sur la pile est nul, et il
ne peut que faire échouer. Vérifié : `v011_differentiel_avec_la_v010` (tirages aléatoires,
« v0.11 accepte ⟺ v0.10 accepte ∧ frais ≤ FM ∧ sortie 0 ordinaire » ; le coffre libre v0.11 rend les
verdicts de la v0.9.2), `v011_tout_le_banc_rejoue`.

### C3, C4. Bords

`v011_bords_et_lignees_sur_la_sortie_0` et `v011_d1_frais_bornes` : seuil exact (FM accepté, FM + 1
refusé) pour une dépense maximale, une petite dépense, et une pièce de MAX_SOMPI (aucun débordement :
tous les montants sont < 2^63) ; sortie 0 portant une lignée neuve (genèse), la lignée du coffre, ou
une autre lignée : refusées (les deux dernières le sont aussi par le réseau ou la règle d'héritière
unique) ; sorties au-delà de l'entrée : refusées par le consensus.

### C5. Sabotages

Source (`v011_sabotages`, existant) : sans la règle des frais, seule la miette repasse ; sans la règle
de la lignée, seule la pièce marquée repasse ; seuil à 3 000 001 : un sompi de trop passe.

Bytecode, indépendamment du source (`v011_mutants_du_bytecode`, nouveau) : 15 altérations d'un octet
du bloc compilé, rejouées contre tout le banc et 8 paiements aux bornes. 14 sont vues (table §4 du
document de bytecode). La quinzième, inverser l'ordre des deux soustractions, est **équivalente** :
même nombre, aucun débordement possible. Aucun test ne peut ni ne doit la voir.

### C6. Coût

`pay` imposé : 102 048 unités de script (+132 par rapport à la v0.10) pour une limite de 129 999 avec
`CB_PAY` = 12 (11 unités de budget). Masse d'un paiement de l'outil : 2 973 / 4 172 / 23 286 (calcul /
transitoire / stockage), standard ; frais minimaux de relais 297 300 sompi, l'outil en paie 1 500 000.

### R1. D1 n'est fermée que paiement par paiement (moyenne, ouvert)

La v0.11 garantit, pour chaque paiement, `reçu ≥ dépense − 3 000 000`. Elle ne garantit rien sur la
part reçue : rien ne limite le nombre de paiements, seulement leur somme (plafond et rythme). Le plus
petit paiement que le réseau accepte est fixé par la masse de stockage (KIP-9, ≤ 500 000 g, sortie de
pluralité 1 : ~10^12 / montant) : **2 000 905 sompi** depuis une pièce de 3 TKAS
(`v011_limite_d1_frais_cumules`, transaction de l'outil, acceptée par le script, standard, frais de
relais couverts). Une clé d'agent volée qui paie 2 000 905 au destinataire avec 3 000 000 de frais,
autant de fois que le rythme le permet, envoie **60,0 % de la dépense en frais** : 9 paiements par
période de 0,5 TKAS, 0,27 TKAS de frais, **54 % du plafond**. La v0.10 permettait ~100 %.

Conséquences : (a) le destinataire est lésé de 60 % au lieu de 100 % ; (b) **si l'attaquant mine**
(ou passe par un mineur complice, ce que Kaspa n'empêche pas), ces frais lui reviennent : la promesse
« une clé volée ne peut rien envoyer ailleurs qu'au destinataire » tient pour les sorties, pas pour la
valeur. Cette borne de 60 % ne vient pas du contrat mais d'un paramètre du réseau (KIP-9) ; le
commentaire de `coeur.sil` (« tout ce que l'agent dépense, sauf au plus FRAIS_MAX_PAIEMENT, arrive au
destinataire ») est exact s'il est lu « à chaque paiement ». La borne de perte n'est pas touchée.

### R2. Seuil fixe et prix du gramme (moyenne, ouvert)

Deux prix différents : le **minimum de relais** ne compte que le calcul et le transitoire
(`masse::frais_relais`, 100 sompi/g mesurés sur testnet-10 : 297 300 sompi pour un paiement de
l'outil, 10 fois sous le seuil) ; mais **quand les blocs sont pleins**, le réseau classe par
frais / masse tarifée, et la masse tarifée est le maximum du stockage, du calcul et du transitoire
ramenés à la même échelle (`calculated_feerate`, `Mass::normalized_max` ; cofacteurs identiques sur
le réseau principal). Pour un paiement, c'est surtout la masse de stockage, ~10^12 / montant. Avec des
frais ≤ 3 000 000, le prix au gramme que l'agent peut offrir baisse donc avec le montant.

Mesuré sur les transactions de l'outil (`v011_disponibilite_selon_le_prix_du_gramme`, pièce de 3 TKAS,
0,5 TKAS par achat, réglages du mandat d'endurance) :

| Prix du gramme exigé | Plus petit paiement possible (frais ≤ 3 000 000, standard) |
|---|---|
| ≤ 1 sompi/g (pas de congestion) | 2 000 905 sompi (0,020 TKAS), limite KIP-9 |
| 10 sompi/g | 3 336 537 sompi (0,033 TKAS) |
| 50 sompi/g | 16 934 515 sompi (0,169 TKAS) |
| 100 sompi/g | 35 679 881 sompi (0,357 TKAS) |
| 125 sompi/g | 46 853 770 sompi (0,469 TKAS) |
| ≥ 126 sompi/g | **aucun** : l'agent ne peut plus payer |

Le paiement ordinaire de l'outil (0,485 TKAS) a une masse tarifée de 23 286 g : 128 sompi/g au plus.
Pour un coffre à gros paiements, le plancher est la masse de calcul (2 973 g) : environ 1 000 sompi/g.

Réponses aux questions posées :
- **Plus petit paiement standard à destinataire imposé avec frais ≤ 3 000 000** : 2 000 905 sompi
  sans congestion (c'est la limite KIP-9, la même qu'en v0.10 : le seuil n'y ajoute rien tant que le
  minimum de relais suffit) ; il monte avec le prix du gramme selon la table.
- **Le seuil peut-il rendre un coffre inutilisable ?** Pour l'agent, oui, sous congestion : au-delà de
  ~125 sompi/g de masse tarifée pour ces réglages, plus aucun paiement, et c'est écrit à vie dans le
  script de chaque coffre déjà créé. Pas pour le propriétaire : `ownerControl` borne ses frais par la
  capacité, pas par 3 000 000 ; il peut toujours geler, reprendre ou fermer. Aucune perte, une panne.
- **Réseau principal.** Le minimum de relais y est bien plus bas (1 sompi/g dans la configuration par
  défaut de rusty-kaspa, non vérifié dans ce dépôt) : sans congestion, le seuil laisse une marge
  énorme. Sous congestion, ce qui compte est le prix du gramme du moment, multiplié par une masse
  surtout de stockage ; le seuil en sompi ne suit ni ce prix ni le cours du KAS. Le dépôt ne contient
  aucune mesure de congestion du réseau principal : non mesuré. À noter que l'outil paie de toute façon
  1 500 000 fixes (aucun coffre ne surenchérit aujourd'hui) ; le seuil plafonne une surenchère future.

### R3. Ce que le script seul accepte (information)

Sortie 0 **nulle** avec une dépense ≤ 3 000 000, ou miette de 1 sompi : acceptées par le script
(frais ≤ seuil), refusées par le réseau (règle de consensus `TxOutZero` ; masse de stockage). Frais
négatifs : impossibles sous la règle « sorties ≤ entrées ». Le contrat compte sur ces règles du
réseau, comme pour `spent` ; ce n'est pas une faille, mais c'est ce qui fait de R1 une borne réseau.

## 2. L'outil

### O1. Un coffre v0.10 relu comme un coffre v0.11 (moyenne, corrigé)

Le fichier d'état d'un coffre v0.10 et celui d'un coffre v0.11 ont le même format (`VERSION_V092`,
`lignee`, `destinataire`). L'outil v0.11 compilait toujours le script v0.11 (`artifact_lignee`), donc
une **autre adresse**. Conséquences, lues dans le code : `etat` affichait le coffre à l'adresse v0.11
avec 0 TKAS et 0 pièce ; `agent-payer` répondait « coffre vide ou gelé » ; `recuperer` (fermeture)
échouait dans `sas_de` sur « fichier d'état modifié ? » ; la console réécrivait `vues` à vide. Pas de
perte (rien n'est signé, la fermeture s'arrête avant d'effacer le fichier), mais un coffre plein
présenté comme vide, et un message qui accuse le fichier. C'est précisément le cas de l'essai du
3 décembre (O3).

Test d'abord (`v011_etat_d_un_coffre_v010_reconnu`), qui échouait : « coffre v0.10 relu comme un
v0.11 : Ok("kaspatest:pphwz9z7…") ». Correction : `coffre092::est_coffre_v010` reconnaît un coffre
dont la lignée enregistrée est celle que la création enregistrée donne au **script v0.10** ;
`coffre::coeur_selon` refuse alors de le relire, avec un message qui nomme la v0.10 et dit que les
pièces sont intactes à leur adresse. Un coffre v0.11 se relit comme avant (témoin dans le test).

### O2. Libellé de `etat` (faible, corrigé)

`etat` écrivait « cœur v0.10, à lignée, destinataire imposé » et « (cœur v0.10) » pour tout coffre à
destinataire imposé, alors que l'outil ne crée et ne relit plus que la v0.11. Corrigé (`main.rs`), avec
le seuil de frais affiché.

### O3. Fermeture de l'essai v0.10 (à vérifier)

`testnet/commande.txt` (commit `37e4531`) ferme le coffre d'essai v0.10 ; le commit suivant
(`9126b74`) passe l'outil en v0.11. Si les deux ont été poussés ensemble, le workflow a exécuté
l'outil v0.11 : avant O1, `recuperer` a échoué sur « fichier d'état modifié ? » et le coffre d'essai
n'est **pas** fermé ; après O1, il échoue en le disant. Le journal local (`testnet-journal`) n'est pas
à jour : non vérifiable ici.

### O4. Textes (faible, non corrigé)

Les tests disent « D1 FERMÉE » (voir R1) ; `v011_transactions_de_l_outil` imprime « cœur v0.10 » et
plusieurs messages d'assertion parlent de v0.10 alors qu'ils mesurent la v0.11 ; le texte de
l'attestation (« frais de chaque paiement au plus 3 000 000 sompi, aux mineurs, dans le plafond ») est
exact mais ne dit pas que leur part cumulée peut dépasser la moitié du plafond.

### O5. Paiement de 0 sompi (faible, hors v0.11, non corrigé)

Lu, non exécuté : `coffre::payer` ne refuse pas un montant nul (`amount.max(0)` dans `main.rs`) ; la
transaction a une sortie nulle et `masse::masses` appelle `calc_storage_mass`, qui divise par le
montant de chaque sortie : panique de l'outil (aucun envoi). Concerne tous les coffres.

### Ce qui tient

- `build_pay` refuse un autre bénéficiaire et des frais > 3 000 000 à destinataire imposé ; la
  transaction qu'il construit a exactement `frais = entrée − sortie 1 − sortie 0` et une sortie 0
  sans lignée ; `payer`, `x402`, la passerelle et la campagne paient `FEE` = 1 500 000 ; l'essai
  (`essai_lignee`) passe par `build_pay`, qui refuserait des frais trop hauts.
- `version_a_creer` donne `coeur-v0.11` avec un destinataire, `coeur-v0.9.2` sans ; la fiche et
  l'attestation exigent `coeur-v0.11` ⟺ destinataire, recalculent l'adresse avec le script v0.11 et
  la lignée avec la création : une fiche « coeur-v0.10 » est inconnue, une fiche v0.10 renommée v0.11
  est refusée (lignée).

## 3. Points à décider

1. **R1, part des frais.** Garder la règle (et écrire « D1 réduite : ≤ 3 000 000 par paiement, ~60 %
   au pire en cumul, borne due à KIP-9 ») ou la rendre proportionnelle, par exemple
   `require(frais * 4 <= tx.outputs[0].value)` (au moins 80 % de chaque dépense au destinataire, quel
   que soit le nombre de paiements). Calcul fait avec la même formule de masse, mêmes réglages : la
   règle proportionnelle relève le blocage complet d'environ 125 à environ 360 sompi/g (calcul hors
banc, non mesuré sur le moteur), mais renchérit
   les petits paiements sous congestion légère (à 10 sompi/g, plus petit paiement 0,063 TKAS au lieu de
   0,033). Une forme mixte (`frais <= 500 000 + montant / 4`) est possible. Toute variante est un
   nouveau script, donc une v0.12.
2. **R2, disponibilité.** Accepter que l'agent d'un coffre à destinataire imposé s'arrête sous
   congestion (le propriétaire reprend la main), et le dire dans la fiche et l'attestation ; ou choisir
   un seuil qui suit la taille du paiement (point 1) ; ou un seuil plus haut. Dans tous les cas, l'écrire
   avant le réseau principal : le seuil d'un coffre créé est définitif.
3. **O3.** Vérifier dans le journal du testnet que le coffre d'essai v0.10 a bien été fermé ; sinon,
   le fermer avec une version de l'outil antérieure à la v0.11 et son fichier d'état.
4. **O4.** Corriger les textes (tests, attestation, README) une fois R1 tranché.

## 4. Fichiers et tests

Modifiés : `cli/src/lignee_v011_tests.rs` (6 tests, 1 échouait avant correction : O1), `cli/src/coffre.rs`
et `cli/src/coffre092.rs` (O1), `cli/src/main.rs` (O2). Ajoutés : `spec/coeur-v0.11-bytecode.md`, cette
note. Contrat non modifié.

```
cd cli && RUSTUP_TOOLCHAIN=stable cargo test --release --locked lignee::tests::v011 -- --nocapture
```

Suite complète après corrections : 325 tests réussis, 5 ignorés, 0 échec.
