# Cœur v0.11 (frais bornés, pièce ordinaire au destinataire imposé) : note Red Team du 3 décembre 2026

> **Mise à jour du 4 décembre 2026.** La règle des frais a été révisée (`frais * 4 <= sortie 0` au lieu
> de `frais <= 3000000`). Les sections 1 à 4 ci-dessous portent sur la première rédaction ; la relecture
> de la révision est la section 5, « Révision du 4 déc. ».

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

## 5. Révision du 4 déc. : `frais * 4 <= tx.outputs[0].value`

Objet : la règle (1) révisée (commit `14f539b`), seule différence avec la première rédaction ; bloc
compilé de 22 octets à l'octet 213, `b9be51c29400c29476549500c2a16900d55279876975`. Même méthode :
relecture hostile, sans se fier aux tests existants ; vrai moteur (`kaspa-txscript` 2.2.0), calculateur
de masse du consensus, compilateur figé. Aucun envoi réseau, aucun commit, contrat non modifié.
Lecture du bytecode mise à jour : `spec/coeur-v0.11-bytecode.md`.

### Verdict

**Le contrat révisé tient.** Je n'ai trouvé aucune transaction que la v0.11 révisée accepte et que la
v0.10 refuse, aucun paiement à destinataire imposé où le destinataire reçoit moins de 80 % de la dépense,
et donc aucune suite de paiements qui laisse plus de 20 % aux mineurs : la règle est exacte au sompi
(`4 × frais ≤ v_0` ⟺ `v_0 ≥ 0,8 × dépense`, tout est entier). Le pire cas mesuré est de **20,0 %** de
frais (paiement standard minimal de 2 000 449 sompi pour 500 112 de frais), soit 19 % du plafond par
période ; la première rédaction permettait ~60 %. Le débordement de `4 × frais` existe mais ne peut
que refuser, et seulement là où la règle exacte refuse aussi. Les limites R1 et R2 de la première
rédaction sont fermées **dans le contrat** (R2 : l'agent d'un coffre à 0,5 TKAS par achat peut offrir
jusqu'à ~368 sompi/g au lieu de ~125).

**Mais les tests voyaient moins qu'annoncé, et l'outil ne profite pas de la révision.** (B5) Le
balayage exhaustif des mutants d'un octet du bloc montre 13 survivants non équivalents, dont 7
dangereux, qu'aucun test ne tuait ; (B6) le fuzzing du coffre entier ne vérifiait plus le rythme des
petites triches à destinataire imposé, la règle des frais refusant avant lui ; (B7) l'achat x402 refusait
à tort les petits paiements permis. Les trois sont corrigés, test d'abord. (B8) Enfin, l'outil plafonne
toujours ses frais à `FEE` = 1 500 000 : c'est lui, pas le contrat, qui bloque l'agent sous congestion,
dès ~64 sompi/g pour le plus gros paiement (point à décider).

| Réf. | Sujet | Gravité | Statut |
|---|---|---|---|
| B1 | Bloc révisé : pile dans les deux branches, ordre des `OpSub`, `OP_4`, `OpMul`, `OpLessThanOrEqual`, lignée, `OpDrop` ; aucun opcode désactivé dans la branche sautée | — | **tient** |
| B2 | `4 × frais` déborde au-delà de 2,3 × 10^18 sompi de frais : le moteur échoue (refus), là où la règle exacte refuse aussi. Commentaire du source inexact (« frais ≤ capacity » n'est vérifié qu'après ; `period < 4`) | information | tient ; commentaire non corrigé (contrat) |
| B3 | Transaction acceptée par la v0.11 révisée et refusée par la v0.10 | — | **aucune** (par construction ; différentiel ; balayage) |
| B4 | Destinataire < 80 % d'une dépense ; cumul > 20 % de frais | — | **aucun** ; pire cas mesuré 20,0 % |
| B5 | Balayage des 5 610 mutants d'un octet du bloc : 29 survivants, dont 7 dangereux (`OpSub`→`OpMod` ; indice de sortie lu dans le temps de verrouillage, le gaz ou la charge utile) et 6 plus stricts ; le banc ne dépensait jamais plus de la moitié d'une pièce et laissait ces champs à zéro | faible (lacune de test) | **corrigé** : 16 survivants, tous équivalents |
| B6 | Fuzzing du coffre entier à destinataire imposé : les triches de moins de 1 750 000 sompi (5 × FR) étaient refusées par la règle des frais, jamais par le rythme | faible (lacune de test) | **corrigé** (témoin et frais d'essai) |
| B7 | x402 : achat d'un coffre à destinataire imposé à moins de 6 000 000 sompi refusé par l'outil (frais fixes `FEE`), alors que le contrat le permet | faible | **corrigé** |
| B8 | Frais de l'outil plafonnés à `FEE` : agent bloqué par l'outil dès ~64 sompi/g (0,485 TKAS), ~29 (0,2 TKAS), ~14 (0,1 TKAS) ; le contrat permettrait jusqu'à ~368 | faible (disponibilité ; outil, sans nouveau script) | **ouvert**, à décider |
| B9 | Minimum de relais et quart du paiement : l'outil paie toujours entre les deux ; aucun trou (4 × 297 300 = 1 189 200 < 1 999 997) | — | **tient** ; un trou s'ouvrirait au-delà de 168 sompi/g de relais |
| B10 | Plus petits paiements sous congestion : un paiement standard minimal ne peut offrir que ~1 sompi/g de masse tarifée | information | inhérent (proportion × KIP-9) |
| B11 | Campagne (chemin forcé) : frais fixes `FEE` ; pour un coffre imposé de capacité < 7,5 M (au-delà du maximum) ou < 15 M sompi (trop tôt), la règle des frais refuse avant la règle visée | information | non corrigé |
| B12 | Console : délai affiché et contrôle de capacité du versement calculés avec `FEE` (pessimistes pour un petit paiement à destinataire imposé) | information | non corrigé |
| B13 | Textes périmés : doc du module `v011` (« D1 réduite… R1 »), doc de `v011_outil_frais_au_dela_refuses` (« FRAIS_MAX_PAIEMENT »), code mort dans `v011_d1_frais_cumules` | faible | **corrigé** |

### 5.1 Le contrat

**B1. Lecture du bloc** (`spec/coeur-v0.11-bytecode.md`, §3). Pile d'arrivée `[agentSig, moi, libre]` ;
`OpTxInputIndex OpTxInputAmount 1 OpTxOutputAmount OpSub 0 OpTxOutputAmount OpSub` laisse
`frais = v_e − v_1 − v_0` ; `OpDup 4 OpMul 0 OpTxOutputAmount OpLessThanOrEqual OpVerify` vérifie
`4·frais ≤ v_0` (`OpLessThanOrEqual` dépile `b = v_0` puis `a = 4·frais`) ; la règle de lignée et
l'`OpDrop` sont ceux de la première rédaction. Pile de sortie identique ; coffre libre : octets 175–234
sautés, aucun n'est un opcode désactivé (`OpMul` = 0x95 ne l'est pas ; seul `Op2Mul` = 0x8d l'est).
Bytecodes recalculés : `98a88dd7…` (imposé), `f4db70fa…` (libre), ceux de `contracts/EMPREINTES.txt`.
Coût : 102 055 unités de script sur 129 999 (`CB_PAY` = 12).

**B2. Débordement.** `OpMul` utilise `checked_mul` et échoue (`NumberTooBig`) : une erreur du moteur est
un refus. `frais` n'est borné, au moment de l'`OpMul`, que par la valeur de la pièce (≤ MAX_SOMPI ≈
2,9 × 10^18) : la règle `spent <= capacity` vient après dans le script, et `capacity ≤ i64::MAX / period`
ne borne pas `4 × capacity` si `period < 4`. Le débordement est donc atteignable (frais > i64::MAX / 4 ≈
2,3 × 10^18), mais alors `4 × frais > MAX_SOMPI ≥ v_0` : la règle exacte refusait aussi. Vérifié sur le
moteur (`v011_debordement_de_frais_x4`, nouveau) : pièce de MAX_SOMPI, frais = i64::MAX/4 + 1 →
`NumberTooBig("Product exceeds 64-bit signed integer range")` ; frais = i64::MAX/4 → `VerifyError` (la
comparaison) ; paiement honnête sur la même pièce → accepté. Le commentaire du source (« frais ≤ spent ≤
capacity ≤ i64::MAX / period (garde ci-dessus) ») justifie mal une conclusion juste.

**Frais négatifs, sorties nulles.** Le script laisserait passer des frais négatifs (`4·frais < 0 ≤ v_0`) :
il compte sur la règle de consensus « sorties ≤ entrées », comme la v0.10 pour `spent`. Sortie 0 nulle :
seule une dépense nulle passe le script ; le consensus refuse toute sortie nulle (`TxOutZero`,
kaspa-consensus 2.1.0, `tx_validation_in_isolation.rs`).

**B3, B4. Rien de plus permissif, rien sous 80 %.** Par construction (le bloc ne fait que vérifier), par
le différentiel existant, et par le balayage (B5) dont l'oracle compare chaque mutant à la règle exacte.
Une clé d'agent volée ne dispose que de `pay` (une entrée, deux sorties) ; `absorb` n'enlève rien au
coffre ; `ownerControl` exige la clé du propriétaire. Chaque dépense donne `v_0 ≥ 0,8 × dépense`, donc
toute somme de dépenses aussi. Pire cas réel : le plus petit paiement standard (masse de stockage ≤
500 000 g) avec des frais au quart, 2 000 449 + 500 112 sompi (pièce de 3 TKAS), 1 999 997 + 499 999
(pièce de 1 000 TKAS) : 20,0 %. Un mineur complice ne récupère donc plus que 20 % de ce que l'agent
dépense, au lieu de ~60 %.

**B5. Sabotages indépendants : balayage exhaustif.** Au-delà des 15 mutants choisis de
`v011_mutants_du_bytecode` (tous vus), `v011_balayage_des_mutants_du_bloc` (nouveau, ~10 s) remplace
chaque octet du bloc compilé par chacune des 255 autres valeurs. Avec les oracles existants, **29
survivants** :
- 16 équivalents (indice d'entrée 0 ↔ `OpTxInputIndex` ; `1`/`2` ↔ nombre d'entrées / de sorties ;
  `1` ↔ `OpTxVersion`, la version valant 1 par consensus dès qu'une sortie porte une lignée ;
  `OpVerify` → `OpDiv`/`OpMod` par le booléen ; `OpDrop` final → `OpNip`, `OpToAltStack`, `OpCat`,
  `OpEqual`, `OpBlake2bWithKey`) ;
- 6 plus stricts (l'indice de l'entrée ou de la lignée lu dans un champ libre : ne peut que refuser) ;
- **7 dangereux** : `OpSub` → `OpMod` à l'octet 4 (`v_e mod v_1 = v_e − v_1` tant que le reste dépasse
  la moitié de la pièce, ce que faisaient tous les essais ; sur une petite pièce, plus de règle des frais)
  et, aux octets 5 et 11, `0` → `OpTxLockTime`, `OpTxGas` ou `OpTxPayloadLen` (avec un temps de
  verrouillage de 1, la comparaison porte sur le reste au coffre : la miette passe).
Ces mutants supposent une erreur du compilateur à cet octet précis — le bytecode réel est juste — mais
le banc ne l'aurait pas vue. Correction (tests seulement) : l'oracle `premier_ecart` (32 transactions)
ajoute des paiements sur une petite pièce (reste de 1 sompi) et des paiements dont le temps de
verrouillage, la charge utile ou le gaz (voie d'utilisateur KIP-21) ne sont pas nuls ; il est aussi
branché sur l'oracle complet `ecarts_v011`. Après correction : 5 594 tués, 16 survivants, tous
équivalents, liste figée dans le test (le test échouait avant : « survivants inattendus », 29 au lieu
de 16). Sabotages du source (`v011_sabotages`) : inchangés, vus.

### 5.2 Disponibilité (testnet, mesurée sur les transactions de l'outil)

**Plus petit paiement.** 2 000 449 sompi depuis une pièce de 3 TKAS, 1 999 997 depuis une pièce de
1 000 TKAS (limite KIP-9 : masse de stockage ~10^12 / montant ≤ 500 000 g) ; frais de l'outil 500 112,
au-dessus du minimum de relais (297 300 = 2 973 g × 100 sompi/g) et au quart exact.

**Prix au gramme qui bloque l'agent, selon le montant** (blocs pleins : le réseau classe par frais /
masse tarifée, surtout la masse de stockage ; coffre à 0,5 TKAS par achat, pièce de 3 TKAS,
`v011_outil_relais_et_quart`) :

| Montant (sompi) | Masse tarifée (g) | Prix max. permis par le contrat (sompi/g) | Prix offert par l'outil (sompi/g) |
|---|---|---|---|
| 2 000 449 | 500 000 | 1 | 1 |
| 4 000 000 | 250 227 | 3 | 3 |
| 6 000 000 | 167 009 | 8 | 8 |
| 10 000 000 | 100 532 | 24 | 14 |
| 20 000 000 | 51 030 | 97 | 29 |
| 40 000 000 | 27 141 | 368 | 55 |
| 48 500 000 | 23 286 | 64 (capacité) | 64 |

Côté contrat, le prix permis croît comme le carré du montant (`(a/4) / (10^12/a)`) jusqu'à la capacité :
au-delà d'environ 362 sompi/g plus aucun paiement de ce coffre ne passe (`v011_disponibilite_selon_le_prix_du_gramme`) ;
un coffre à plus grande capacité tient plus haut (~0,16 × C² / 10^12). **Côté outil (B8)**, les frais sont
`min(FEE, montant / 4)` : au-delà de 6 000 000 sompi, ils restent à 1 500 000 et le prix offert plafonne
à ~64 sompi/g. Sous congestion, c'est donc l'outil qui arrête l'agent ; il ne surenchérit jamais (pas
d'estimation de frais du nœud). Ce n'est pas écrit dans le script : corrigeable sans nouveau coffre.

**Relais et quart (B9).** `v011_outil_relais_et_quart` (nouveau) vérifie, sur une grille de tous les
montants standard de chaque pièce (pas de 2 %, plus les bords autour de 4 × FEE et de la capacité), que
les frais de l'outil sont ≥ au minimum de relais, ≤ au quart, que le script accepte et que la garde de
diffusion passe. **Aucun trou** entre le plus petit paiement standard et 4 × le minimum de relais
(1 189 200 < 1 999 997) ; il s'en ouvrirait un si le prix de relais du testnet dépassait ~168 sompi/g.

**B10.** Corollaire de la table : les plus petits paiements sont les premiers bloqués, dès ~1 à 3 sompi/g
de congestion. Le propriétaire garde toujours la main (`ownerControl` borne ses frais par la capacité).

### 5.3 L'outil

- `lignee::build_pay` refuse `!frais_permis_v011(montant, frais)` (calcul en u128, mêmes termes que le
  script : `montant` est la sortie 0, `frais` = entrée − sortie 1 − sortie 0) : l'outil ne construit
  aucun paiement que la règle refuse. `frais_de_paiement` = `min(FEE, montant / 4)` vérifie toujours
  `4 × ⌊montant/4⌋ ≤ montant`. `coffre::payer` utilise les mêmes frais pour `spent`, le choix de la pièce,
  le délai et la transaction, y compris en mode forcé (`build_pay_sans_controle` avec ces frais : la
  démonstration du refus échoue sur la règle visée, pas sur celle des frais). Attestation et `etat` :
  « au plus le quart » : exacts.
- **B7, corrigé.** `x402::agent_buy` payait `FEE` fixe : pour un coffre à destinataire imposé, un achat
  à moins de 6 000 000 sompi échouait dans `build_pay` (« frais au-delà du quart »), puis dans le chemin
  de l'agent tricheur, alors que le contrat le permet. Test d'abord
  (`achat_x402_d_un_coffre_a_destinataire_impose`, qui échouait : « frais 1500000 au-delà du quart du
  paiement 4000000 ») ; correction : `tx_achat` et `frais_achat` (= `frais_de_paiement`), `spent` calculé
  avec les mêmes frais. Coffre libre : inchangé (`FEE`).
- **B6, corrigé : le fuzzing du coffre entier.** `coffre_entier_v011_sous_la_borne` construisait les
  triches (`Geste::Tricher`) avec des frais `FR` = 350 000 : à destinataire imposé, une triche de moins
  de 1 750 000 sompi (âge < ~1 260 unités DAA, fréquent juste après un paiement) était refusée par la
  règle des frais, et le rythme n'était plus vérifié pour elle. Témoin ajouté (`Monde::passerait_plus_tard`) :
  dans la capacité, la même triche doit passer une fois l'âge atteint, donc n'être refusée que par le
  rythme ; il échouait aussitôt (« triche refusée par une autre règle que le rythme : dépense 350001 à
  l'âge 252 »). Correction : `frais_d_essai` (FR, au plus dépense / 5 à destinataire imposé) pour les
  paiements, les triches et les paiements dans une autre lignée. Passe à 1 500 cas.
- **B11** (campagne, `campagne.rs`) : `build_pay_sans_controle(…, crate::FEE, …)` ; avec les réglages du
  mandat d'endurance (0,5 TKAS), les montants des genres « au-delà du maximum » et « trop tôt » dépassent
  4 × FEE et la règle visée est bien celle qui refuse. Pour une capacité < 7,5 M ou < 15 M sompi, la
  règle des frais refuserait la première (compté « refusé par le contrat » ou « autre issue », jamais
  « acceptée ») : sans danger, mais l'attribution serait fausse.
- **B12** (console) : `delai_s` et le contrôle `m + FEE > capacité` du versement au coffre principal
  utilisent `FEE` ; pour un petit paiement à destinataire imposé, délai surestimé ou refus prudent.
- Hors v0.11, rappel : le chemin « agent tricheur » de x402 construit, pour un coffre à lignée, la
  transaction avec un cœur à capacité gonflée, donc un autre script (le défaut corrigé dans
  `coffre::payer` par `build_pay_sans_controle`) ; le réseau refuse pour un mauvais script, pas pour la
  règle visée. Non corrigé (mode de test).

### 5.4 Points à décider

1. **B8, frais de l'outil sous congestion.** Garder `min(FEE, montant / 4)` et écrire que l'agent s'arrête
   vers ~14 à 64 sompi/g selon le montant ; ou lire l'estimation de frais du nœud et offrir jusqu'à
   `min(montant / 4, capacité − montant)`. Sans nouveau script.
2. **B2, commentaire du source.** Le corriger à la prochaine modification de `coeur.sil` (« le moteur
   échoue si frais × 4 déborde, ce qui n'arrive que si 4 × frais > MAX_SOMPI ≥ sortie 0 »). Changer un
   commentaire change l'empreinte du source, pas le bytecode.
3. **B10, petits paiements.** Dire dans la fiche et l'attestation que les plus petits paiements à
   destinataire imposé sont les premiers bloqués sous congestion (proportion × KIP-9), et que le rapport 4
   est définitif pour chaque coffre créé.
4. **B11, B12.** Faire passer la campagne et la console par `frais_de_paiement`, ou le dire.

### 5.5 Fichiers et tests (révision)

Modifiés : `cli/src/lignee_v011_tests.rs` (3 tests nouveaux : `v011_debordement_de_frais_x4`,
`v011_balayage_des_mutants_du_bloc`, `v011_outil_relais_et_quart` ; l'oracle `premier_ecart`, branché
sur `ecarts_v011` ; textes B13), `cli/src/lignee.rs` (témoin du rythme et `frais_d_essai`, B6 ; texte
B13), `cli/src/x402.rs` (B7 et son test), `spec/coeur-v0.11-bytecode.md` (révision), cette note. Contrat
non modifié. Tests qui échouaient avant correction : balayage (B5), coffre entier (B6), achat x402 (B7).

```
cd cli && RUSTUP_TOOLCHAIN=stable cargo test --release --locked lignee::tests::v011 -- --nocapture
FUZZ_CASES=1500 RUSTUP_TOOLCHAIN=stable cargo test --release --locked coffre_entier_v011
```

Suite complète après corrections : 329 tests réussis, 5 ignorés, 0 échec (325 + 4 nouveaux).
