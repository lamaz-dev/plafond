# Cœur v0.9.2 et sas v0.2.1 : le bytecode compilé, opcode par opcode

*Revue interne, 29 novembre 2026. Contrats inchangés (empreintes de contracts/EMPREINTES.txt).*

Objet : montrer à un auditeur que le compilateur n'a pas trahi le source. Pour chaque entrée des
deux contrats, ce document donne les octets, les opcodes, leur sens et la ligne du source ; puis il
liste ce que le compilateur ajoute de lui-même, ce qui manquerait, et ce qui surprend.

**Résultat en trois lignes.**
- Les 26 `require` de `contracts/coeur.sil` et les 10 de `contracts/sas.sil` ont chacun leurs
  opcodes, terminés par un `OpVerify` (ou `OpCheckSequenceVerify`). **Aucun ne manque.**
- Le compilateur ajoute deux sortes de contrôles, et seulement celles-là : la taille de la signature
  (65 octets, 3 fois) et l'intervalle [0, 2^32) avant `OpCheckSequenceVerify` (2 fois).
- Aucun octet du bytecode n'est sans contrepartie : tout est soit une ligne du source, soit
  l'aiguillage des entrées, soit un des contrôles ci-dessus, soit le nettoyage de la pile.

Ce document complète `spec/coeur-bytecode.md` (lecture de la v0.6 et écarts de version), sans le
remplacer.

## 1. Ce qui a été lu, et comment le reproduire

| | Cœur v0.9.2 | Sas v0.2.1 |
|---|---|---|
| Source | `contracts/coeur.sil`, empreinte `67d122e0…` | `contracts/sas.sil`, empreinte `cbe9d498…` |
| Bytecode | 550 octets, empreinte `78375a86…` | 264 octets, empreinte `8c8b877e…` |
| Paramètres | propriétaire et agent : clés de test 1 et 2 ; C = 200 000 000 sompi ; R = 864 000 ; retour = empreinte de l'adresse de la clé 1 (`758e05f7…`) | coffre de référence (`762d3f83…`) ; lignée du vecteur KIP-20 (`c86366ce…`) ; même retour ; clé 1 ; frais max 1 000 000 sompi |

Les empreintes du source ont été recalculées (`b2sum -l 256`) et celles des deux bytecodes aussi :
elles sont celles de `contracts/EMPREINTES.txt`. Compilateur SilverScript figé à `7eb04634`.

Cœur :

```
cd cli && PLAFOND_EXPORT_BYTECODE_V092=/tmp/c.hex RUSTUP_TOOLCHAIN=stable \
  cargo test --release --locked lignee::tests::transactions_de_l_outil
python3 ../tools/desassembler.py /tmp/c.hex
git checkout -- console-journal.jsonl   # si le test l'a touché
```

Sas : le dépôt n'a pas de variable d'export pour lui. Pour cette revue, une ligne provisoire (non
conservée) a été ajoutée au même test pour écrire le bytecode du sas qu'il compile ; ce sas-là a
d'autres constantes (coffre et lignée du test). Les trois constantes de 32 octets (octets 22–53,
59–90, 175–206) ont ensuite été remplacées par celles de référence : le résultat a bien l'empreinte
`8c8b877e…` de `EMPREINTES.txt`. Les 168 autres octets sont donc ceux du sas de référence, et c'est
lui qui est lu ci-dessous. Une variable d'export dédiée rendrait cette étape inutile (suggestion).

Vérification mécanique : chaque chemin (les cinq du cœur, les deux du sas, et l'entrée inconnue) a
été rejoué par une exécution symbolique du bytecode, qui résout chaque `OpPick`/`OpOver` et affiche
l'expression vérifiée par chaque `OpVerify`. Les expressions obtenues sont celles du source, à
l'identique (§6). Outil jetable, non versé au dépôt.

Sens des opcodes : table `tools/opcodes-kaspa-txscript-2.1.0.txt` pour les noms, source du moteur
`kaspa-txscript` 2.2.0 (celui que compile le dépôt) pour le comportement des opcodes sensibles
(`0xb1`, `0xa5`, `0xcb`, `0xcc`, `0xcf`, `0xd5`, `0xac`, `0x87`).

## 2. Conventions de lecture

- Les octets sont comptés à partir de 0, bornes comprises.
- « L 86 » désigne la ligne 86 du fichier source concerné.
- La pile est écrite du fond vers le sommet : `[sig, i, moi]` a `moi` au sommet.
- `n OpPick` copie au sommet l'élément situé à la profondeur `n` (0 = le sommet) ; `OpOver` = `1 OpPick`.
- Les paramètres du contrat ne sont pas sur la pile : le compilateur les inscrit en constantes à
  chaque usage. C apparaît 11 fois dans le cœur, R 6 fois, l'empreinte de retour 2 fois.
- `a && b` devient `a b OpBoolAnd` : **les deux côtés sont toujours calculés** (pas d'évaluation
  paresseuse). Voir §7 (c).
- Une comparaison d'octets (scripts, empreintes, identifiants de lignée, sélecteur) est un
  `OpEqual` ; une comparaison de nombres est un `OpNumEqual`, `OpLessThan`, etc.

## 3. Cœur : l'aiguillage des entrées

Le script de dépense pousse les arguments, puis un sélecteur de 4 octets, au sommet.

| Octets | Opcodes | Sens | Source |
|---|---|---|---|
| 0–7 | `OpDup <6d66d856> OpEqual OpIf` | sélecteur = `pay` ? | L 78 |
| 8 | `OpDrop` | retire le sélecteur | (aiguillage) |
| 9–163 | corps de `pay` | §4.1 | L 79–108 |
| 164–172 | `OpElse OpDup <c9cea155> OpEqual OpIf` | sinon, sélecteur = `ownerControl` ? | L 117 |
| 173 | `OpDrop` | retire le sélecteur | (aiguillage) |
| 174–489 | corps de `ownerControl` | §4.2 | L 118–159 |
| 490–498 | `OpElse OpDup <e9bc8920> OpEqual OpIf` | sinon, sélecteur = `absorb` ? | L 170 |
| 499 | `OpDrop` | retire le sélecteur | (aiguillage) |
| 500–544 | corps de `absorb` | §4.3 | L 171–177 |
| 545–546 | `OpElse OpReturn` | tout autre sélecteur : échec | (aiguillage) |
| 547–549 | `OpEndIf OpEndIf OpEndIf` | ferme les trois niveaux | (aiguillage) |

Trois sélecteurs distincts, comparés octet pour octet. Il n'y a pas de chemin par défaut : dans le
moteur, `OpReturn` est une erreur (`EarlyReturn`). Les trois entrées sont exclusives : le bytecode
est une cascade `si / sinon si / sinon si / sinon échec`.

## 4. Cœur : les trois entrées

### 4.1 `pay` (octets 8–163)

Pile à l'arrivée, sélecteur retiré : `[agentSig]`.

| Octets | Opcodes | Sens | Source |
|---|---|---|---|
| 9–14 | `OpDup OpSize <65> OpNumEqualVerify OpDrop` | la signature fait exactement 65 octets | **ajout du compilateur** (type `sig`) |
| 15–50 | `OpDup <clé agent, 32 o.> OpCheckSig OpVerify` | `checkSig(agentSig, agentKey)` | L 79 |
| 51–61 | `<864000> <2^32> OpLessThan` | `period < 4294967296` | L 86 |
| 62–81 | `<C> <2^63−1> <864000> OpDiv OpLessThanOrEqual` | `capacity <= MAX / period` | L 86 |
| 82–83 | `OpBoolAnd OpVerify` | les deux à la fois | L 86 |
| 84–91 | `OpTxInputCount 1 OpNumEqual OpTxOutputCount 2 OpNumEqual OpBoolAnd OpVerify` | une entrée, deux sorties | L 91 |
| 92–93 | `OpTxInputIndex OpTxInputSpk` | `moi` = script de la pièce dépensée ; pile `[agentSig, moi]` | L 93 |
| 94–98 | `1 OpTxOutputSpk OpOver OpEqual OpVerify` | sortie 1 = `moi` | L 94 |
| 99–104 | `0 OpTxOutputSpk OpOver OpEqual OpNot OpVerify` | sortie 0 ≠ `moi` | L 97 |
| 105–108 | `OpTxInputIndex OpAuthOutputCount 1 OpNumEqual` | la pièce a exactement une héritière | L 102 |
| 109–113 | `OpTxInputIndex 0 OpAuthOutputIdx 1 OpNumEqual` | cette héritière est la sortie 1 | L 102 |
| 114–115 | `OpBoolAnd OpVerify` | les deux à la fois | L 102 |
| 116–120 | `OpTxInputIndex OpTxInputAmount 1 OpTxOutputAmount OpSub` | `spent` = entrée − sortie 1 ; pile `[agentSig, moi, spent]` | L 104 |
| 121–128 | `OpDup <C> OpLessThanOrEqual OpVerify` | `spent <= capacity` | L 105 |
| 129–148 | `OpDup <864000> OpMul <C> OpAdd 1 OpSub <C> OpDiv` | délai = `(spent × R + C − 1) / C` ; pile `[agentSig, moi, spent, délai]` | L 108 |
| **149–158** | **`OpDup 0 <2^32> OpWithin OpVerify`** | délai dans [0, 2^32) | **ajout du compilateur** |
| 159 | `OpCheckSequenceVerify` | `this.ageDaa >= délai` (retire le délai de la pile) | L 108 |
| 160–162 | `OpDrop OpDrop OpDrop` | retire `spent`, `moi`, `agentSig` | (nettoyage) |
| 163 | `1` | succès | (nettoyage) |

Recoupement avec la lecture v0.6 (`spec/coeur-bytecode.md`) : les octets 0–104 y sont décrits à
l'identique ; la règle de lignée s'insère en 105–115 (11 octets) ; la suite (116–163) est celle de
la v0.6 (105–152) décalée de 11.

### 4.2 `ownerControl` (octets 173–489)

Pile à l'arrivée, sélecteur retiré : `[ownerSig]`.

**Tronc commun.**

| Octets | Opcodes | Sens | Source |
|---|---|---|---|
| 174–179 | `OpDup OpSize <65> OpNumEqualVerify OpDrop` | la signature fait exactement 65 octets | **ajout du compilateur** |
| 180–215 | `OpDup <clé propriétaire, 32 o.> OpCheckSig OpVerify` | `checkSig(ownerSig, ownerKey)` | L 118 |
| 216 | `OpTxInputIndex` | `i` ; pile `[ownerSig, i]` | L 120 |
| 217–220 | `OpDup OpTxOutputCount OpLessThan OpVerify` | `i < tx.outputs.length` | L 121 |
| 221–222 | `OpDup OpTxInputSpk` | `moi` ; pile `[ownerSig, i, moi]` | L 122 |
| 223–224 | `OpOver OpTxInputAmount` | `valeur` (ici `OpOver` relit `i`) ; pile `[ownerSig, i, moi, valeur]` | L 123 |
| 225–257 | `<32 octets nuls>` | `aucune` ; pile `[ownerSig, i, moi, valeur, aucune]` | L 125 |

À partir d'ici et jusqu'à l'octet 483, la pile de base ne change plus :

| Profondeur | 4 | 3 | 2 | 1 | 0 |
|---|---|---|---|---|---|
| Contenu | `ownerSig` | `i` | `moi` | `valeur` | `aucune` |

Chaque lecture d'une variable est un `OpPick` dont la profondeur dépend de ce qui a été empilé
entre-temps. La colonne « lit » dit ce que chaque `OpPick`/`OpOver` va chercher (résolu par
l'exécution symbolique, et recalculé à la main).

**Premier embranchement : la sortie `i` revient-elle au coffre ?**

| Octets | Opcodes | Lit | Sens | Source |
|---|---|---|---|---|
| 258–260 | `3 OpPick OpTxOutputSpk` | `i` | script de la sortie `i` | L 126 |
| 261–263 | `3 OpPick OpEqual` | `moi` (un élément de plus sur la pile) | égal à `moi` ? | L 126 |
| 264 | `OpIf` | | branche « au coffre » si oui | L 126 |

**Branche « au coffre » (265–417) : règle d'héritière, puis second embranchement.**

| Octets | Opcodes | Lit | Sens | Source |
|---|---|---|---|---|
| 265–269 | `3 OpPick OpAuthOutputCount 1 OpNumEqual` | `i` | exactement une héritière | L 129 |
| 270–276 | `4 OpPick 0 OpAuthOutputIdx 5 OpPick OpNumEqual` | `i`, puis `i` | cette héritière est la sortie `i` | L 129 |
| 277–278 | `OpBoolAnd OpVerify` | | les deux à la fois | L 129 |
| 279–281 | `3 OpPick OpTxOutputAmount` | `i` | valeur de la sortie `i` | L 130 |
| 282–284 | `2 OpPick OpLessThan` | `valeur` | plus petite que `valeur` ? | L 130 |
| 285 | `OpIf` | | branche « retrait partiel » si oui | L 130 |

**Branche « retrait partiel » (286–416).**

| Octets | Opcodes | Lit | Sens | Source |
|---|---|---|---|---|
| 286–293 | `OpTxInputCount 1 OpNumEqual OpTxOutputCount 2 OpNumEqual OpBoolAnd OpVerify` | | une entrée, deux sorties | L 140 |
| 294–331 | `1 OpTxOutputSpk OpBlake2b <retour, 32 o.> OpEqual OpVerify` | | sortie 1 = adresse de retour | L 141 |
| 332–336 | `1 OpOutputCovenantId OpOver OpEqual OpVerify` | `aucune` | la sortie 1 ne déclare aucune lignée | L 142 |
| 337–343 | `OpOver 0 OpTxOutputAmount OpSub 1 OpTxOutputAmount OpSub` | `valeur` | `frais` = valeur − sortie 0 − sortie 1 ; pile de base + `[frais]` | L 143 |
| 344–351 | `OpDup <C> OpLessThanOrEqual OpVerify` | | `frais <= capacity` | L 144 |
| 352–384 | `<864000> <2^32> OpLessThan <C> <2^63−1> <864000> OpDiv OpLessThanOrEqual OpBoolAnd OpVerify` | | mêmes gardes que `pay` (octets identiques à 51–83) | L 146 |
| 385–404 | `OpDup <864000> OpMul <C> OpAdd 1 OpSub <C> OpDiv` | | délai = `(frais × R + C − 1) / C` (octets identiques à 129–148) | L 147 |
| **405–414** | **`OpDup 0 <2^32> OpWithin OpVerify`** | | délai dans [0, 2^32) | **ajout du compilateur** |
| 415 | `OpCheckSequenceVerify` | | `this.ageDaa >= délai` | L 147 |
| 416 | `OpDrop` | | retire `frais` (fin du bloc) | (nettoyage) |
| 417 | `OpEndIf` | | fin du `if` de la L 130 | L 148 |

Il n'y a pas de `OpElse` entre 285 et 417 : si la sortie `i` vaut au moins `valeur`
(**rechargement**), rien de plus n'est exigé que le tronc commun et la règle d'héritière, comme
dans le source (L 149).

**Branche « gel » (418–483).**

| Octets | Opcodes | Lit | Sens | Source |
|---|---|---|---|---|
| 418 | `OpElse` | | la sortie `i` n'est pas au coffre | L 150 |
| 419–457 | `3 OpPick OpTxOutputSpk OpBlake2b <retour, 32 o.> OpEqual OpVerify` | `i` | sortie `i` = adresse de retour | L 152 |
| 458–460 | `3 OpPick OpTxOutputAmount` | `i` | valeur de la sortie `i` | L 153 |
| 461–470 | `2 OpPick <C> OpSub OpGreaterThanOrEqual OpVerify` | `valeur` | `>= valeur − capacity` | L 153 |
| 471–476 | `3 OpPick OpAuthOutputCount 0 OpNumEqual OpVerify` | `i` | aucune héritière | L 156 |
| 477–482 | `3 OpPick OpOutputCovenantId OpOver OpEqual OpVerify` | `i`, puis `aucune` | la sortie `i` ne déclare aucune lignée | L 158 |
| 483 | `OpEndIf` | | fin du `if` de la L 126 | L 159 |

**Sortie.**

| Octets | Opcodes | Sens | Source |
|---|---|---|---|
| 484–488 | `OpDrop ×5` | retire `aucune`, `valeur`, `moi`, `i`, `ownerSig` | (nettoyage) |
| 489 | `1` | succès | (nettoyage) |

**L'imbrication, d'un coup d'œil.**

```
173–257  tronc : signature, i < sorties, moi, valeur, aucune
258–264  SI sortie i == moi
265–278      héritière unique = sortie i
279–285      SI sortie i < valeur            -> retrait partiel
286–416          8 contrôles (dont celui du compilateur), verrou relatif
417          FIN SI                          (pas de SINON : rechargement)
418      SINON                               -> gel
419–482      4 contrôles
483      FIN SI
484–489  nettoyage, succès
```

Les trois chemins laissent la même pile avant l'octet 484 (les cinq éléments de base), ce qui est
nécessaire pour que les cinq `OpDrop` tombent juste : le retrait partiel a retiré son délai
(consommé par `OpCheckSequenceVerify`) et ses `frais` (octet 416).

**`OpOutputCovenantId` et les 32 octets nuls.** Dans le moteur 2.2.0, l'opcode `0xd5` pousse
l'identifiant de lignée déclaré par la sortie, ou 32 octets nuls si elle n'en déclare aucun
(`output.covenant.map(...).unwrap_or(ZERO_HASH)`). Le bytecode compare ce résultat par `OpEqual`
(octets, pas nombres) à la constante de 32 octets nuls poussée une seule fois en 225–257 et relue
par `OpOver` en 334 et 480. Les deux sites sont bien présents, un par branche qui envoie vers
l'adresse de retour ; l'indice de sortie est `1` dans le retrait partiel (L 142) et `i` dans le gel
(L 158), comme dans le source. Une sortie qui ouvre une lignée neuve (genèse) porte un identifiant
non nul : elle est refusée par cette comparaison, alors que `OpAuthOutputCount == 0` ne la verrait
pas (le moteur ne compte parmi les héritières que les sorties qui continuent la lignée de l'entrée).

### 4.3 `absorb` (octets 499–544)

Pile à l'arrivée, sélecteur retiré : `[]` (aucun argument, aucune signature).

| Octets | Opcodes | Lit | Sens | Source |
|---|---|---|---|---|
| 500 | `OpTxInputIndex` | | `i` ; pile `[i]` | L 171 |
| 501–504 | `OpDup OpTxOutputCount OpLessThan OpVerify` | | `i < tx.outputs.length` | L 172 |
| 505–512 | `<C> 0 OpGreaterThan OpVerify` | | `capacity > 0` | L 173 |
| 513–518 | `OpDup OpTxOutputSpk OpOver OpTxInputSpk OpEqual OpVerify` | `i`, `i` | script de la sortie `i` = script de l'entrée `i` | L 174 |
| 519–530 | `OpDup OpTxOutputAmount OpOver OpTxInputAmount <C> OpAdd OpGreaterThanOrEqual OpVerify` | `i`, `i` | sortie `i` >= entrée `i` + capacity | L 175 |
| 531–534 | `OpDup OpAuthOutputCount 1 OpNumEqual` | `i` | exactement une héritière | L 177 |
| 535–540 | `OpOver 0 OpAuthOutputIdx 2 OpPick OpNumEqual` | `i`, puis `i` | cette héritière est la sortie `i` | L 177 |
| 541–542 | `OpBoolAnd OpVerify` | | les deux à la fois | L 177 |
| 543 | `OpDrop` | | retire `i` | (nettoyage) |
| 544 | `1` | | succès | (nettoyage) |

Aucun `OpCheckSig` entre 499 et 544 : l'entrée est bien sans clé, comme le source.

## 5. Sas v0.2.1 (264 octets)

### 5.1 Aiguillage

| Octets | Opcodes | Sens | Source |
|---|---|---|---|
| 0–7 | `OpDup <ecc2562d> OpEqual OpIf` | sélecteur = `recharger` ? | L 38 |
| 8 | `OpDrop` | retire le sélecteur | (aiguillage) |
| 9–113 | corps de `recharger` | §5.2 | L 39–44 |
| 114–122 | `OpElse OpDup <21092c31> OpEqual OpIf` | sinon, sélecteur = `retour` ? | L 49 |
| 123 | `OpDrop` | retire le sélecteur | (aiguillage) |
| 124–259 | corps de `retour` | §5.3 | L 50–56 |
| 260–263 | `OpElse OpReturn OpEndIf OpEndIf` | tout autre sélecteur : échec | (aiguillage) |

### 5.2 `recharger` (octets 8–113), sans clé

| Octets | Opcodes | Sens | Source |
|---|---|---|---|
| 9–16 | `OpTxInputCount 2 OpNumEqual OpTxOutputCount 1 OpNumEqual OpBoolAnd OpVerify` | deux entrées, une sortie | L 39 |
| 17–18 | `0 OpTxInputSpk` | `coffre` = script de l'entrée 0 ; pile `[coffre]` | L 40 |
| 19–55 | `OpDup OpBlake2b <empreinte du coffre, 32 o.> OpEqual OpVerify` | l'entrée 0 a le script du coffre | L 41 |
| 56–92 | `0 OpInputCovenantId <lignée, 32 o.> OpEqual OpVerify` | l'entrée 0 est dans la lignée du coffre | L 42 |
| 93–97 | `0 OpTxOutputSpk OpOver OpEqual OpVerify` | sortie 0 = `coffre` | L 43 |
| 98–104 | `0 OpTxOutputAmount 0 OpTxInputAmount 1 OpTxInputAmount OpAdd` | sortie 0 ; entrée 0 + entrée 1 | L 44 |
| 105–111 | `<1000000> OpSub OpGreaterThanOrEqual OpVerify` | sortie 0 >= somme − maxFrais | L 44 |
| 112 | `OpDrop` | retire `coffre` | (nettoyage) |
| 113 | `1` | succès | (nettoyage) |

Aucun `OpCheckSig` entre 8 et 113.

### 5.3 `retour` (octets 123–259), clé du propriétaire

| Octets | Opcodes | Sens | Source |
|---|---|---|---|
| 124–129 | `OpDup OpSize <65> OpNumEqualVerify OpDrop` | la signature fait exactement 65 octets | **ajout du compilateur** |
| 130–165 | `OpDup <clé propriétaire, 32 o.> OpCheckSig OpVerify` | `checkSig(ownerSig, ownerKey)` | L 50 |
| 166 | `OpTxInputIndex` | `i` ; pile `[ownerSig, i]` | L 51 |
| 167–170 | `OpDup OpTxOutputCount OpLessThan OpVerify` | `i < tx.outputs.length` | L 52 |
| 171–208 | `OpDup OpTxOutputSpk OpBlake2b <retour, 32 o.> OpEqual OpVerify` | sortie `i` = adresse de retour | L 53 |
| 209–219 | `OpDup OpTxOutputAmount OpOver OpTxInputAmount <1000000> OpSub OpGreaterThanOrEqual OpVerify` | sortie `i` >= entrée `i` − maxFrais | L 54 |
| 220–256 | `OpDup OpOutputCovenantId <32 octets nuls> OpEqual OpVerify` | la sortie `i` ne déclare aucune lignée | L 56 |
| 257–258 | `OpDrop OpDrop` | retire `i`, `ownerSig` | (nettoyage) |
| 259 | `1` | succès | (nettoyage) |

Ici la constante nulle est écrite sur place (pas de variable locale dans le source), d'où
l'absence de `OpOver`.

## 6. Correspondance complète `require` → `OpVerify`

Expression vérifiée à chaque `OpVerify`, telle que la rend l'exécution symbolique (`idx` =
`OpTxInputIndex`, `nin`/`nout` = nombre d'entrées/sorties). La colonne « octet » donne la position
du `OpVerify` (ou assimilé).

**Cœur.**

| Source | Octet | Expression dans le bytecode |
|---|---|---|
| pay L 79 | 50 | `checkSig(sig, <clé agent>)` |
| pay L 86 | 83 | `(R < 2^32) && (C <= (2^63−1) / R)` |
| pay L 91 | 91 | `(nin == 1) && (nout == 2)` |
| pay L 94 | 98 | `outSpk(1) == inSpk(idx)` |
| pay L 97 | 104 | `!(outSpk(0) == inSpk(idx))` |
| pay L 102 | 115 | `(authCount(idx) == 1) && (authIdx(idx, 0) == 1)` |
| pay L 105 | 128 | `inAmt(idx) − outAmt(1) <= C` |
| pay L 108 | 159 | verrou relatif sur `((inAmt(idx) − outAmt(1)) × R + C − 1) / C` |
| ownerControl L 118 | 215 | `checkSig(sig, <clé propriétaire>)` |
| ownerControl L 121 | 220 | `idx < nout` |
| ownerControl L 129 | 278 | `(authCount(idx) == 1) && (authIdx(idx, 0) == idx)` |
| ownerControl L 140 | 293 | `(nin == 1) && (nout == 2)` |
| ownerControl L 141 | 331 | `blake2b(outSpk(1)) == <retour>` |
| ownerControl L 142 | 336 | `outCov(1) == <32 octets nuls>` |
| ownerControl L 144 | 351 | `inAmt(idx) − outAmt(0) − outAmt(1) <= C` |
| ownerControl L 146 | 384 | `(R < 2^32) && (C <= (2^63−1) / R)` |
| ownerControl L 147 | 415 | verrou relatif sur `((inAmt(idx) − outAmt(0) − outAmt(1)) × R + C − 1) / C` |
| ownerControl L 152 | 457 | `blake2b(outSpk(idx)) == <retour>` |
| ownerControl L 153 | 470 | `outAmt(idx) >= inAmt(idx) − C` |
| ownerControl L 156 | 476 | `authCount(idx) == 0` |
| ownerControl L 158 | 482 | `outCov(idx) == <32 octets nuls>` |
| absorb L 172 | 504 | `idx < nout` |
| absorb L 173 | 512 | `C > 0` |
| absorb L 174 | 518 | `outSpk(idx) == inSpk(idx)` |
| absorb L 175 | 530 | `outAmt(idx) >= inAmt(idx) + C` |
| absorb L 177 | 542 | `(authCount(idx) == 1) && (authIdx(idx, 0) == idx)` |

Conditions des `if` : octet 264, `outSpk(idx) == inSpk(idx)` (L 126) ; octet 285,
`outAmt(idx) < inAmt(idx)` (L 130).

**Sas.**

| Source | Octet | Expression dans le bytecode |
|---|---|---|
| recharger L 39 | 16 | `(nin == 2) && (nout == 1)` |
| recharger L 41 | 55 | `blake2b(inSpk(0)) == <coffre>` |
| recharger L 42 | 92 | `inCov(0) == <lignée>` |
| recharger L 43 | 97 | `outSpk(0) == inSpk(0)` |
| recharger L 44 | 111 | `outAmt(0) >= inAmt(0) + inAmt(1) − maxFrais` |
| retour L 50 | 165 | `checkSig(sig, <clé propriétaire>)` |
| retour L 52 | 170 | `idx < nout` |
| retour L 53 | 208 | `blake2b(outSpk(idx)) == <retour>` |
| retour L 54 | 219 | `outAmt(idx) >= inAmt(idx) − maxFrais` |
| retour L 56 | 256 | `outCov(idx) == <32 octets nuls>` |

Décompte mécanique des opcodes de vérification (hors données) :

| | `OpVerify` | `OpCheckSequenceVerify` | `OpNumEqualVerify` | Total | Dont source | Dont compilateur |
|---|---|---|---|---|---|---|
| Cœur | 26 | 2 | 2 | 30 | 26 (24 `OpVerify` + 2 verrous) | 4 (2 tailles + 2 intervalles) |
| Sas | 10 | 0 | 1 | 11 | 10 | 1 (taille) |

Autres comptes : `OpCheckSig` 2 dans le cœur (`pay`, `ownerControl`) et 1 dans le sas (`retour`) ;
`OpOutputCovenantId` 2 dans le cœur et 1 dans le sas ; `OpReturn` 1 dans chacun ; `OpIf` 5 dans le
cœur (3 d'aiguillage, 2 du source) et 2 dans le sas (aiguillage). Détail des ajouts au §7 (a).

## 7. Constats

### (a) Contrôles présents dans le bytecode et absents du source

Tous viennent du compilateur, et il n'y en a que de deux sortes.

| Contrat | Octets | Contrôle | Origine dans le compilateur |
|---|---|---|---|
| cœur, `pay` | 9–14 | `agentSig` fait 65 octets | `compile_param_size_validations` (paramètre de type `sig`) |
| cœur, `ownerControl` | 174–179 | `ownerSig` fait 65 octets | idem |
| sas, `retour` | 124–129 | `ownerSig` fait 65 octets | idem |
| cœur, `pay` | 149–158 | délai dans [0, 2^32) | `compile_require_age_daa_statement` |
| cœur, retrait partiel | 405–414 | délai dans [0, 2^32) | idem |

- **Le contrôle [0, 2^32) est bien là, aux deux endroits, juste avant chaque
  `OpCheckSequenceVerify`** (158→159 et 414→415), et nulle part ailleurs un `OpCheckSequenceVerify`
  n'apparaît (recherche de l'octet `b1` hors données : deux occurrences). Sa portée, lue dans le
  moteur 2.2.0 : `OpCheckSequenceVerify` ne compare que les 32 bits bas (`SEQUENCE_LOCK_TIME_MASK`)
  et devient sans effet si le bit 63 est levé. Avec un délai garanti dans [0, 2^32), ni l'un ni
  l'autre de ces cas ne peut se produire : pas de troncature, pas de neutralisation, pas de délai
  négatif. Le constat 1 de `spec/coeur-bytecode.md` vaut donc aussi pour le retrait partiel.
- Le contrôle de taille ne change pas ce qui est accepté : dans le moteur, une signature d'une autre
  taille fait de toute façon échouer `OpCheckSig`. Il rend l'échec plus précoce.
- S'y ajoutent, sans être des contrôles : l'aiguillage (dont `OpReturn` pour un sélecteur inconnu)
  et le nettoyage de la pile.

### (b) `require` du source introuvables dans le bytecode

**Aucun.** Les 26 `require` du cœur (8 dans `pay`, 13 dans `ownerControl`, 5 dans `absorb`) et les
10 du sas (5 et 5) ont chacun leurs opcodes, dans l'ordre du source, avec les mêmes opérandes, les
mêmes indices de sortie et le même sens de comparaison (§6). Les deux `if` de `ownerControl` portent
la bonne condition et la bonne branche. Aucun `require` ne porte sur une constante qui aurait été
« simplifiée » : même ceux qui ne dépendent que des paramètres (`period < 2^32 && …`, `capacity > 0`)
sont calculés à l'exécution.

### (c) Ce qui surprend, sans être un défaut

1. **Pas d'évaluation paresseuse de `&&`.** Les deux côtés sont calculés avant `OpBoolAnd`. Exemple :
   dans `pay`, si la pièce n'a aucune héritière, `OpAuthOutputIdx(idx, 0)` est quand même exécuté et
   le moteur lève une erreur d'indice au lieu d'un simple « faux ». Autre exemple : avec `period = 0`,
   la division `MAX / period` est une erreur du moteur. Dans tous les cas le résultat est le même
   (refus) ; seul le motif du refus diffère. Aucun cas où cela ferait accepter quelque chose.
2. **Les gardes sur les paramètres sont recalculées à chaque dépense** (33 octets en 51–83, les
   mêmes en 352–384 ; 8 octets en 505–512). Rien n'est plié à la compilation. C'est du poids, pas un
   risque, et c'est plutôt rassurant pour la question posée ici : le compilateur ne retire rien.
3. **`aucune` est poussée même quand elle ne sert pas** (rechargement) : 33 octets empilés puis
   retirés. Sans effet.
4. **Le type de hachage de la signature n'est pas contraint**, ni par le source ni par le
   bytecode : `OpCheckSig` lit le dernier octet de la signature et accepte tout type valide. Ce
   n'est pas un écart du compilateur. L'outil signe avec « tout » (`SIG_HASH_ALL`, `cli/src/main.rs`,
   fonction `sign`). Les règles du contrat sur les sorties s'appliquent quel que soit le type ; ce
   qu'un type plus faible changerait relève de celui qui signe. Hors du périmètre de cette lecture,
   signalé pour mémoire.
5. **Sas : une lignée nulle serait un piège.** `OpInputCovenantId` rend 32 octets nuls pour une pièce
   sans lignée ; un sas compilé avec `lignee` = 32 octets nuls accepterait donc une pièce hors
   lignée. Le bytecode fait ce que dit le source ; c'est l'outil qui refuse ce réglage
   (`Sas::pour`, test « lignée nulle refusée » dans `lignee::tests::transactions_de_l_outil`). Un
   tiers qui vérifie une adresse de dépôt doit refuser une fiche dont la lignée est nulle.
6. **Arguments en trop.** Un script de dépense qui pousserait un élément de plus laisserait deux
   éléments sur la pile en fin d'exécution : le moteur refuse (`CleanStack`). Le nombre de `OpDrop`
   de chaque chemin est exactement celui qu'il faut pour finir avec le seul `1`.

## 8. Limites de cette lecture

- **Sélecteurs.** Leur dérivation (4 premiers octets du blake3 de la signature de l'entrée, par
  exemple `pay(sig)`, lue dans le compilateur) n'a pas été recalculée de façon indépendante. Sans
  portée pour la sécurité : il suffit qu'ils soient distincts (ils le sont) et que l'outil envoie les
  mêmes, ce que montrent les tests qui dépensent par chaque entrée.
- **Sas de référence.** Obtenu par substitution de trois constantes dans un sas compilé par le
  test, puis confirmé par son empreinte (§1). La compilation directe avec les paramètres de
  référence n'a pas été exportée telle quelle.
- **Paramètres de référence seulement.** Avec d'autres valeurs, la taille des constantes change
  (donc les positions), pas la suite d'opcodes. Cela n'a pas été vérifié sur d'autres jeux de
  paramètres dans cette revue.
- **Ce document vérifie la traduction, pas la conception.** Que les règles du source suffisent à
  borner la perte est l'objet de `spec/borne-de-perte-v0.9.md`. Le comportement des opcodes de
  lignée (ce que le réseau compte comme héritière, la validation d'une genèse) a été lu dans le
  source du moteur 2.2.0, pas éprouvé ici.
- **Le compilateur n'a pas été relu en entier.** Seules les fonctions qui émettent l'aiguillage, le
  contrôle de taille et le verrou relatif l'ont été. La garantie vient de la lecture du résultat,
  octet par octet, pas de la confiance dans le compilateur.
