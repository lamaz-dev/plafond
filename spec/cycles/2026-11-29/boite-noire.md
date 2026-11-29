# Revue boîte noire : `coeur.sil` + `sas.sil`

Périmètre : lecture de ces deux fichiers uniquement. Rien n'a été compilé ni exécuté : tout ce qui suit est du raisonnement sur le code source. Les points où le comportement d'un opcode n'est pas certain sont marqués **[INCERTAIN]**.

**Verdict : aucun vol direct trouvé.** Ni l'agent, ni un tiers, ni même un voleur de `ownerKey` ne peut envoyer les fonds ailleurs que (a) le coffre, (b) l'adresse `retour`, (c) le débit plafonné de l'agent. Les risques réels sont : le débit garanti est plus lâche qu'il n'y paraît (F1, F2, F3), deux comportements d'opcodes à prouver sur testnet (F4, F5), et la confiance dans la fabrication de l'adresse de dépôt (F6).

## 1. Ce que font les contrats

**Coeur (le coffre).** Un UTXO unique, suivi par une lignée de covenant.
- `pay` (clé agent) : 1 entrée, 2 sorties. La sortie 1 est le coffre reconduit, la sortie 0 est libre. `spent` = valeur entrée − valeur reconduite (frais compris), avec `spent <= capacity` et un âge de l'UTXO d'au moins `ceil(spent * period / capacity)`. C'est un seau à jetons : débit moyen `capacity / period`, rafale maximale `capacity`.
- `ownerControl` (clé owner), trois cas : (A) reconduire le coffre à valeur égale ou supérieure, sans autre contrainte ; (B) retrait partiel, uniquement vers `retourSpkHash`, frais plafonnés et soumis à l'âge ; (C) vidage total, uniquement vers `retourSpkHash`, frais `<= capacity`, lignée terminée.
- `absorb` (sans signature) : n'importe qui peut reconduire le coffre s'il y ajoute au moins `capacity`.

**Sas (adresse de dépôt).** Un UTXO ordinaire que n'importe qui peut fusionner dans le coffre.
- `recharger` (sans signature) : entrée 0 = le vrai coffre (hash du script + identifiant de lignée), sortie unique = coffre, valeur `>= coffre + dépôt − maxFrais`.
- `retour` (clé owner) : renvoie le dépôt vers `retourSpkHash`.

**Garanties visées.** L'agent ne dépasse pas `capacity` par `period`. La clé owner est un bouton d'arrêt qui ne peut envoyer les fonds que vers une adresse froide fixée d'avance. Un tiers peut alimenter le coffre sans clé et sans pouvoir détourner.

## 2. Hypothèses implicites

1. **Débit du réseau.** `period` est en DAA ; l'auteur suppose environ 10 DAA par seconde pour toujours (voir F2).
2. **Genèse.** La lignée `lignee` ne contient qu'un seul UTXO, créé avec le script Coeur. Rien dans le code ne le vérifie (voir F3).
3. **Paramètres.** `capacity > 0`, `period > 0`, `capacity * period` loin de 2^63, `maxFrais >= 0` et supérieur aux frais réels d'une transaction covenant, `capacity` supérieur aux frais minimaux. `agentKey != ownerKey`.
4. **Adresse retour.** `retourSpkHash` est le hash d'un script réellement dépensable par le propriétaire, calculé sur les mêmes octets que ceux rendus par `tx.outputs[i].scriptPubKey` **[INCERTAIN : préfixe de version inclus ou non]**.
5. **Cohérence Sas / Coeur.** Le Sas reprend le même `ownerKey` et le même `retourSpkHash` que le Coeur. Rien ne l'impose (voir F6).
6. **Calcul de l'adresse Sas.** Celui qui la calcule est honnête, ou le déposant la recalcule lui-même.
7. **Signatures.** Les portefeuilles signent en SIGHASH_ALL. Une signature owner en NONE ou ANYONECANPAY serait rejouable.
8. **Dépôts directs.** Personne n'envoie de KAS directement à l'adresse du coffre, hors lignée (voir F5).
9. **Mempool.** Les conflits entre `pay`, `absorb` et `recharger`, qui dépensent tous le même UTXO, sont tolérés par l'agent, qui sait reconstruire sa transaction.
10. **Seuil de dépôt.** Un dépôt vaut au moins `capacity` + frais, sinon `absorb` échoue (voir F8).
11. **Masse de stockage.** Les règles de type KIP-9 n'empêchent pas la sortie de reconduction quand le coffre devient très petit.
12. **Timelock.** `this.ageDaa >= x` se compile en verrou relatif consensuel, mesuré depuis la confirmation de l'UTXO **[INCERTAIN]**.

## 3. Attaques tentées

### F1. Deux fois `capacity` dans une fenêtre glissante : MOYEN (conception)
```
23  require(spent <= capacity);
25  require(this.ageDaa >= (spent * period + capacity - 1) / capacity);
```
L'âge s'accumule sans limite, seule la rafale est bornée.
- Tx1, à l'instant T (coffre âgé d'au moins `period`) : `pay`, clé agent, entrée coffre V, sorties [agent : `capacity` − frais ; coffre : V − `capacity`].
- Tx2, à T + `period` − 1 : `pay`, `spent = capacity * (period − 1) / period`.

Total : presque `2 * capacity` en moins d'une période. Si la promesse faite à l'utilisateur est « jamais plus de X par jour », elle est fausse. La promesse vraie est « au plus 2X sur toute fenêtre de 24 h, X par jour en moyenne ».

### F2. Le plafond est exprimé en DAA, pas en secondes : MOYEN
Même ligne 25. Si le réseau augmente son nombre de blocs par seconde lors d'un hard fork, et si le score DAA continue d'avancer d'une unité par bloc **[INCERTAIN]**, `period` raccourcit en temps réel et le débit de l'agent est multiplié d'autant. Aucune transaction spéciale n'est nécessaire, l'agent paie simplement plus souvent. Les paramètres étant figés dans le script, la seule parade est un vidage par l'owner puis un redéploiement.

### F3. Lignée non singleton à la genèse : MOYEN si la genèse n'est pas faite ou vérifiée par le propriétaire
```
sas 12  require(blake2b(coffre) == coffreSpkHash);
sas 13  require(OpInputCovenantId(0) == lignee);
```
Le Sas fait confiance à tout UTXO portant le script Coeur dans `lignee`. Toutes les entrées de Coeur conservent exactement un successeur (lignes 20, 37, 61), mais la transaction de genèse échappe à ces règles.
- Genèse malveillante avec N sorties Coeur sous le même identifiant : l'agent dispose de N seaux, donc de N fois le débit, et `recharger` peut alimenter n'importe lequel.
- Genèse avec une sortie Coeur et une sortie à script libre dans la même lignée : cette dernière peut frapper de nouveaux Coeur plus tard **[INCERTAIN : sémantique exacte de l'identifiant de covenant à la genèse]**.

Pas de vol, les fonds restent sous le script Coeur, mais le plafond est contourné. À vérifier hors chaîne : la genèse a une seule sortie autorisée.

### F4. `OpOutputCovenantId(i) == 32 octets nuls` : INCERTAIN, critique si faux
```
coeur 41  require(OpOutputCovenantId(1) == aucune);
coeur 51  require(OpOutputCovenantId(i) == aucune);
sas   24  require(OpOutputCovenantId(i) == byte[32](0x00…00));
```
Je ne sais pas si l'opcode rend 32 zéros, un tableau vide, ou échoue pour une sortie sans covenant. Dans les deux derniers cas, toutes les sorties owner (cas B, cas C, `Sas.retour`) échouent toujours : le propriétaire ne peut plus rien retirer et seul l'agent sort des fonds. À prouver par un test sur testnet de chacun des trois chemins.

### F5. Dépôt direct à l'adresse du coffre, hors lignée : INCERTAIN (perte possible)
Quelqu'un envoie des KAS à l'adresse P2SH du coffre sans passer par le Sas. L'UTXO n'a pas d'identifiant de covenant. `pay`, `absorb` et le cas A exigent `OpAuthOutputCount(i) == 1` et échouent donc. Seul le cas C peut le récupérer :
```
50  require(OpAuthOutputCount(i) == 0);
```
Si l'opcode rend 0 pour une entrée sans covenant, l'owner récupère vers `retour`. S'il échoue, les fonds sont bloqués pour toujours. Dans tous les cas l'agent ne peut pas les utiliser. L'interface ne doit jamais afficher l'adresse du coffre comme adresse de dépôt.

### F6. Sas fabriqué avec d'autres `ownerKey` / `retourSpkHash` : MOYEN (confiance, pas un bug de script)
Les cinq paramètres du Sas sont indépendants de ceux du Coeur. Un service qui calcule l'adresse de dépôt peut y placer sa propre clé et sa propre adresse retour, puis exécuter avant tout `recharger` :
- `retour`, clé du service, entrée Sas D, sortie [adresse du service : D − frais].

Parade : le déposant recalcule l'adresse Sas à partir des paramètres du coffre.

### F7. Frais brûlés par un détenteur de `ownerKey` : FAIBLE
```
49  require(tx.outputs[i].value >= valeur - capacity);
```
Le cas C n'a pas de contrainte d'âge, contrairement au cas B (ligne 45). Un voleur de `ownerKey` complice d'un mineur brûle `capacity` en frais, une seule fois, et le reste part à `retour`. Idem `maxFrais` par dépôt via `Sas.retour` (ligne 23). Le voleur peut aussi geler l'agent : vidage total, ou cas A répété qui remet l'âge à zéro. La perte est bornée et il n'y a pas de vol du principal.

### F8. Dépôt inférieur à `capacity` impossible à fusionner sans l'owner : FAIBLE à MOYEN (fonctionnel)
```
coeur 60  require(tx.outputs[i].value >= tx.inputs[i].value + capacity);
sas   10  require(tx.inputs.length == 2 && tx.outputs.length == 1);
```
`recharger` impose 2 entrées, donc on ne peut ni grouper plusieurs petits dépôts ni ajouter une entrée pour les frais. Un dépôt D < `capacity` + frais reste dans le Sas jusqu'à ce que l'owner signe : soit `retour`, soit `ownerControl` cas A sur le coffre dans la même transaction que `recharger`. Si `ownerKey` est perdue, ces dépôts sont perdus.

### F9. Remise à zéro de l'âge par un tiers : FAIBLE
`absorb` et `recharger` sont sans signature et recréent l'UTXO, donc l'âge repart de 0.
- Avec ses propres fonds : l'attaquant doit donner `capacity` au coffre à chaque fois. Coûteux, et le propriétaire s'enrichit.
- Gratuitement : l'attaquant choisit le moment où il exécute `recharger` sur un dépôt légitime en attente, juste avant un gros paiement de l'agent, et prélève jusqu'à `maxFrais` s'il est mineur (ligne 15).

Conséquence normale à documenter : toute recharge fait perdre à l'agent son crédit de temps accumulé.

### F10. Dépassement d'entier à la ligne 25 : FAIBLE
La ligne 12 garantit `capacity * period <= 2^63 − 1`, mais `spent * period + capacity − 1` peut dépasser cette borne quand `spent` vaut `capacity`. Le script échoue alors, sans vol **[INCERTAIN : je suppose qu'un dépassement fait échouer le script plutôt que de boucler]**. Sans effet avec des paramètres réalistes.

### F11. Paramètres dégénérés : FAIBLE (déploiement)
- `capacity = 0` ou `period = 0` : division par zéro, `pay` et le cas B sont morts. Le cas C reste possible en ajoutant une entrée pour les frais.
- `capacity` inférieur aux frais minimaux : l'agent est bloqué.
- `maxFrais` trop bas ou négatif : `recharger` est impossible, `retour` reste possible avec une entrée supplémentaire.
- `retourSpkHash` erroné : plus aucun retrait owner. Si la clé agent est aussi perdue, blocage définitif.

### Tentatives sans résultat : PAS UN BUG
- **Vol par l'agent via `pay`.** `tx.inputs.length == 1`, la reconduction est obligatoire en sortie 1, une seule sortie autorisée (ligne 20). Pas de scission ni de fusion possible.
- **Détournement d'un dépôt via `recharger`.** L'entrée 0 doit être le vrai Coeur. Parmi ses entrées, seules `absorb` et le cas A sont compatibles avec 2 entrées et 1 sortie, et toutes deux imposent la continuité de lignée sur la sortie 0. Le Sas ne vérifie pas lui-même `OpOutputCovenantId(0) == lignee` : la sécurité repose sur cette composition. Elle tient aujourd'hui, mais toute nouvelle entrée ajoutée à Coeur doit être revue sous cet angle.
- **Sas placé à l'index 0.** Il faudrait que le hash de son propre script égale `coffreSpkHash`.
- **Faux coffre, même script, autre lignée.** Rejeté par la ligne 13 du Sas.
- **Neutralisation du timelock.** `period < 2^32` borne l'opérande, donc pas de bit de désactivation atteignable **[INCERTAIN sur l'encodage exact]**.
- **`spent` négatif.** Impossible avec une seule entrée.
- **`pay` avec `spent = 0`.** Autorisé à âge 0 mais sans effet, et il faudrait des frais nuls.

## 4. Synthèse

| # | Constat | Gravité |
|---|---|---|
| F4 | Sémantique de `OpOutputCovenantId` sur une sortie sans covenant | Incertain (critique si faux) |
| F5 | Dépôt direct hors lignée, dépend de `OpAuthOutputCount` | Incertain (perte possible) |
| F1 | Rafale de 2 × `capacity` sur une fenêtre glissante | Moyen |
| F2 | Plafond en DAA, sensible à un changement de débit du réseau | Moyen |
| F3 | Unicité de la lignée non garantie à la genèse | Moyen |
| F6 | Paramètres du Sas non liés à ceux du Coeur | Moyen |
| F8 | Dépôts inférieurs à `capacity` dépendants de l'owner | Faible à moyen |
| F7, F9, F10, F11 | Frais brûlés, remise à zéro de l'âge, dépassement, paramètres | Faible |
| — | Vol par l'agent, détournement par un tiers | Pas un bug |

**À tester en priorité sur testnet :**
1. Les trois sorties vers `retour` (F4).
2. La récupération d'un UTXO hors lignée (F5).
3. `recharger` + `absorb` avec les frais réels comparés à `maxFrais`.
4. `pay` exactement à l'âge limite, puis un DAA trop tôt.
5. Une genèse à deux sorties (F3).
