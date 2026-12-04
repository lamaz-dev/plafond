# Cœur v0.11 : le bytecode compilé, comparé octet par octet à celui de la v0.10

*Relecture Red Team indépendante, 3 décembre 2026 ; **mise à jour le 4 décembre 2026 pour la révision
de la règle des frais** (`frais * 4 <= tx.outputs[0].value` au lieu de `frais <= 3000000`). Source :
`contracts/coeur.sil` (empreinte `4bcb9490…`). Référence : `contracts/archive/coeur-v0.10.sil`
(empreinte `8bc0e57a…`), lue dans `spec/coeur-v0.10-bytecode.md`. Note associée :
`spec/red-team/coeur-v0.11-2026-12-03.md` (section « Révision du 4 déc. »).*

Objet : montrer que le seul changement de la v0.11 (deux règles de plus dans `pay`, à destinataire
imposé seulement) est, une fois compilé, **un bloc de 22 octets inséré dans la branche « destinataire
imposé » de `pay`, et rien d'autre**, puis lire ce bloc opcode par opcode, avec l'état de la pile.
Ce document ne relit pas les 660 octets hérités : il prouve qu'ils sont inchangés.

**Résultat en six lignes.**
- `pay`(v0.11) = `pay`(v0.10) + un bloc de 22 octets (octets 213–234), placé juste avant l'`OpEndIf`
  du destinataire imposé : il n'est exécuté que si l'empreinte du destinataire n'est pas nulle.
- `ownerControl` et `absorb` sont ceux de la v0.10 (donc de la v0.9.2), **octet pour octet**, décalés de 22.
- Le bloc ne fait que **vérifier** (deux `OpVerify`) et rend la pile telle qu'il l'a trouvée : la v0.11
  n'accepte, par construction, aucune transaction que la v0.10 refuse.
- Les soustractions sont dans le bon ordre et ne peuvent pas devenir négatives sous le consensus ; le
  rapport est la constante `OP_4` ; la comparaison est `4 × frais ≤ sortie 0`, bornes comprises.
- `4 × frais` **peut déborder** (pièce de plus de 2,3 × 10^18 sompi) : le moteur échoue alors
  (`checked_mul`), ce qui est un refus, et la règle exacte refusait de toute façon.
- Balayage des 5 610 mutants d'un octet du bloc : 5 594 tués, 16 survivants, **tous équivalents**
  (§4 bis). Avant la revue du 4 déc., 13 autres survivaient, dont des mutants dangereux (§4 bis).

Ces lignes sont vérifiées à chaque exécution de la suite : `v011_bytecode_v010_plus_un_bloc` (position
et contenu du bloc, reste identique), `v011_mutants_du_bytecode` (mutants choisis),
`v011_balayage_des_mutants_du_bloc` (tous les mutants d'un octet), `v011_debordement_de_frais_x4`,
`v011_differentiel_avec_la_v010`.

## 1. Ce qui a été lu, et comment le reproduire

| | Cœur v0.10 imposé | Cœur v0.11 libre | Cœur v0.11 à destinataire imposé |
|---|---|---|---|
| Source | `archive/coeur-v0.10.sil`, `8bc0e57a…` | `coeur.sil`, `4bcb9490…` | `coeur.sil`, `4bcb9490…` |
| Bytecode | 660 octets, `e2f28bc0…` | 682 octets, `f4db70fa…` | 682 octets, `98a88dd7…` |
| `destinataireSpkHash` | `edb9a9ae…9e1d2b` (clé de test 3) | 32 octets nuls | `edb9a9ae…9e1d2b` |

Paramètres de référence de `contracts/EMPREINTES.txt` (propriétaire et agent : clés de test 1 et 2 ;
C = 200 000 000 ; R = 864 000 ; retour = adresse de la clé 1). Les empreintes (blake2b-256) recalculées
le 4 déc. sont celles de ce fichier. Compilateur SilverScript figé à `7eb04634`, moteur
`kaspa-txscript` 2.2.0.

```
mkdir -p /tmp/v011
cd cli && PLAFOND_EXPORT_V011=/tmp/v011 RUSTUP_TOOLCHAIN=stable \
  cargo test --release --locked v011_mutants_du_bytecode
for f in coeur-v0.10-impose coeur-v0.11-libre coeur-v0.11-impose; do
  python3 ../tools/desassembler.py /tmp/v011/$f.hex > /tmp/v011/$f.txt
done
diff <(sed 's/^ *[0-9]* *//' /tmp/v011/coeur-v0.10-impose.txt) <(sed 's/^ *[0-9]* *//' /tmp/v011/coeur-v0.11-impose.txt)
```

Le `diff` rend un seul bloc : 22 lignes ajoutées après la ligne 57 (le bloc v0.11 : 22 opcodes d'un
octet, sans donnée poussée). Aucune ligne retirée ni modifiée. 292 lignes pour la v0.10, 314 pour la
v0.11. Entre v0.11 libre et v0.11 imposé, seules les deux copies de l'empreinte diffèrent, comme en v0.10.

Conventions de `spec/coeur-bytecode-v0.9.2.md`, §2 : octets comptés depuis 0, bornes comprises ;
pile écrite du fond vers le sommet ; « L 140 » = ligne 140 de `contracts/coeur.sil`.

## 2. La correspondance, octet par octet

| Octets v0.11 | Octets v0.10 | Contenu | Identique ? |
|---|---|---|---|
| 0–212 | 0–212 | aiguillage `pay` ; signature, gardes, une entrée deux sorties, `moi`, sortie 1 = `moi`, sortie 0 ≠ `moi` ; `libre`, test du destinataire, `OpIf`, `blake2b(sortie 0) == destinataire` | oui |
| **213–234** | (rien) | **le bloc v0.11, 22 octets** (§3) | **ajouté** |
| 235 | 213 | `OpEndIf` du destinataire imposé | oui |
| 236–290 | 214–268 | lignée, `spent`, `spent <= capacity`, délai, [0, 2^32), `OpCheckSequenceVerify` | oui |
| 291 | 269 | `OpDrop` : retire `libre` | oui |
| 292–295 | 270–273 | `OpDrop OpDrop OpDrop 1` : fin de `pay` | oui |
| 296–681 | 274–659 | `ownerControl`, `absorb`, `OpElse OpReturn OpEndIf OpEndIf OpEndIf` | oui |

Total : 213 + 22 + 447 = 682 octets. Les sélecteurs, l'absence de chemin par défaut et les profondeurs
de `OpPick` de `ownerControl` et `absorb` sont inchangés : ils ne voient ni `libre` ni `frais`, qui
n'existent que dans la branche `pay`.

## 3. Le bloc ajouté (octets 213–234)

`b9 be 51 c2 94 00 c2 94 76 54 95 00 c2 a1 69 00 d5 52 79 87 69 75`

Pile à l'arrivée, à l'intérieur de la branche « destinataire imposé » (après l'`OpVerify` de
l'octet 212) : `[agentSig, moi, libre]`. On note `v_e` la valeur de l'entrée active, `v_0` et `v_1`
celles des sorties 0 et 1.

| Octet | Opcode | Sens | Pile après | Source |
|---|---|---|---|---|
| 213 | `OpTxInputIndex` | indice de l'entrée active (toujours 0 : une seule entrée) | `[…, libre, 0]` | L 139 |
| 214 | `OpTxInputAmount` | `tx.inputs[0].value` | `[…, libre, v_e]` | L 139 |
| 215–216 | `1 OpTxOutputAmount` | `tx.outputs[1].value` | `[…, libre, v_e, v_1]` | L 139 |
| 217 | `OpSub` | `v_e − v_1` (= `spent`) | `[…, libre, v_e − v_1]` | L 139 |
| 218–219 | `0 OpTxOutputAmount` | `tx.outputs[0].value` | `[…, libre, v_e − v_1, v_0]` | L 139 |
| 220 | `OpSub` | `frais = v_e − v_1 − v_0` | `[…, libre, frais]` | L 139 |
| 221 | `OpDup` | copie de la variable locale `frais` | `[…, libre, frais, frais]` | L 140 |
| 222 | `4` (`OP_4`) | le rapport | `[…, frais, frais, 4]` | L 140 |
| 223 | `OpMul` | `4 × frais` (`checked_mul` : échec si débordement) | `[…, libre, frais, 4·frais]` | L 140 |
| 224–225 | `0 OpTxOutputAmount` | `tx.outputs[0].value` | `[…, frais, 4·frais, v_0]` | L 140 |
| 226 | `OpLessThanOrEqual` | `4·frais ≤ v_0` | `[…, libre, frais, booléen]` | L 140 |
| 227 | `OpVerify` | sinon échec | `[…, libre, frais]` | L 140 |
| 228–229 | `0 OpOutputCovenantId` | identifiant de lignée de la sortie 0 (32 octets nuls si aucune) | `[…, libre, frais, cov₀]` | L 142 |
| 230–231 | `2 OpPick` | relit l'élément de profondeur 2 : `libre` | `[…, libre, frais, cov₀, libre]` | L 142 |
| 232 | `OpEqual` | égalité d'octets | `[…, libre, frais, booléen]` | L 142 |
| 233 | `OpVerify` | sinon échec | `[…, libre, frais]` | L 142 |
| 234 | `OpDrop` | retire `frais` (fin de portée) | `[agentSig, moi, libre]` | L 143 |
| 235 | `OpEndIf` | (hérité) | `[agentSig, moi, libre]` | L 143 |

Ce qu'on y vérifie, point par point (sémantique lue dans `kaspa-txscript` 2.2.0, `opcodes/mod.rs`) :

1. **L'ordre des soustractions.** `OpSub` dépile `b` (sommet) puis `a` et pousse `a − b`
   (`checked_sub`). Octet 217 : `v_e − v_1` ; octet 220 : `(v_e − v_1) − v_0`. C'est le source. L'ordre
   inverse (`v_e − v_0 − v_1`) donne le même nombre : mutant équivalent à deux octets (§4).
2. **L'`OpMul` et son débordement.** `OpMul` dépile deux nombres (i64, 8 octets au plus) et pousse
   `a.checked_mul(b)`, ou échoue avec `NumberTooBig` ; une erreur du moteur est un **refus** de la
   transaction, jamais une acceptation. Au moment de l'`OpMul`, `frais` n'est borné que par
   `v_e ≤ MAX_SOMPI ≈ 2,9 × 10^18` : la règle `spent <= capacity` est vérifiée **après** (octets
   236 et suivants), et `capacity ≤ i64::MAX / period` ne borne pas `4 × capacity` quand `period < 4`.
   Le commentaire du source (« frais ≤ spent ≤ capacity ≤ i64::MAX / period (garde ci-dessus) ») est donc
   inexact sur ce point ; sa conclusion est juste : `4 × frais` déborde ssi `frais > i64::MAX / 4 ≈
   2,3 × 10^18`, et alors `4 × frais > MAX_SOMPI ≥ v_0`, donc la règle exacte refusait aussi. Le
   débordement ne change aucun verdict. Vérifié sur le moteur avec une pièce de MAX_SOMPI
   (`v011_debordement_de_frais_x4`) : `frais = i64::MAX/4 + 1` → `NumberTooBig("Product exceeds…")` ;
   `frais = i64::MAX/4` → pas de débordement, refus par l'`OpVerify` (`VerifyError`).
3. **Le signe.** `frais` serait négatif seulement si les sorties dépassaient l'entrée, ce que le consensus
   refuse ; le script, comme pour `spent`, s'appuie sur cette règle et ne la répète pas. Si elle
   manquait, `4 × frais < 0 ≤ v_0` passerait : le contrat en dépend (comme la v0.10 pour `spent`).
   `v_0 = 0` : seule une dépense nulle passe le script (`4 × 0 ≤ 0`) ; le consensus refuse toute sortie
   nulle (`TxOutZero`, `tx_validation_in_isolation.rs`, kaspa-consensus 2.1.0).
4. **La comparaison.** `OpLessThanOrEqual` dépile `b = v_0` puis `a = 4·frais` et pousse `a <= b` :
   bornes comprises, comme le source. `frais × 4 ≤ v_0` ⟺ `v_0 ≥ 0,8 × (v_0 + frais)` : au moins 80 % de
   la dépense au destinataire, au sompi près (pas d'arrondi : tout est entier).
5. **`OpOutputCovenantId`.** Il dépile l'indice (opcode `0`, constante du script) et pousse
   `output.covenant.map(|c| c.covenant_id).unwrap_or(ZERO_HASH)`.
6. **L'`OpPick`.** Au moment de l'octet 230, la pile est `[agentSig, moi, libre, frais, cov₀]` ;
   `2 OpPick` copie `libre`.
7. **L'`OpDrop`.** L'octet 234 retire `frais`. Sans lui, le moteur refuse toute pile finale de plus d'un
   élément (`CleanStack`).
8. **Les deux branches.** Coffre libre : `OpIf` faux, le moteur saute les octets 175–234 jusqu'à
   l'`OpEndIf` de l'octet 235 ; aucun des opcodes sautés n'est « désactivé » (seuls `OpLeft`, `OpRight`,
   `Op2Mul`, `Op2Div`, `OpLShift`, `OpRShift` échouent même sautés ; `OpMul` = 0x95 n'en est pas), et
   aucun n'est `OpVerIf`/`OpVerNotIf`. Coffre imposé : le bloc laisse la même pile. Dans les deux cas, la
   suite de `pay` voit exactement la pile de la v0.10.
9. **v0.11 ⊆ v0.10.** Le bloc ne contient ni saut, ni opcode qui modifie autre chose que la pile ; son
   effet net sur la pile est nul et il ne peut que faire échouer. Une transaction acceptée par la v0.11
   suit donc dans le script v0.10 exactement le même chemin, avec la même pile, et y est acceptée.

## 4. Sabotages choisis du bytecode (`v011_mutants_du_bytecode`)

Le bloc est altéré **dans le script compilé** (le sas est recompilé pour le script altéré) et rejoué
contre les 21 transactions légitimes, les attaques des v0.9.2 et v0.10, 8 paiements aux bornes et, depuis
le 4 déc., l'oracle `premier_ecart` (32 transactions : bords des deux règles, petite pièce, champs libres
de la transaction, pièce géante, gel et regonflage).

| Mutant (octet du bloc) | Vu par |
|---|---|
| `OpLessThanOrEqual` → `OpLessThan` (13) | frais = quart refusé à tort |
| `OpSub` → `OpAdd` (4 ou 7) | paiements légitimes refusés |
| `1` → `0` (2) ; `0` → `1` (5) | légitimes refusés ; miette acceptée |
| rapport `4` → `3` / `5` (9) | quart + 1 accepté / quart refusé |
| `OpMul` → `OpAdd` (10) | quart + 1 accepté |
| comparaison à la sortie 1 (11) | miette acceptée |
| `OpVerify` → `OpDrop` (14 ou 20) | miette / pièce marquée acceptée |
| lignée lue sur la sortie 1 (15) | légitimes refusés |
| `2 OpPick` → `1` / `0` (17) | légitimes refusés / pièce marquée acceptée |
| `OpDrop` → `OpNop` (21) | légitimes refusés (`CleanStack`) |
| ordre des soustractions inversé (2 et 5) | aucun : **équivalent** |

## 4 bis. Balayage de tous les mutants d'un octet (revue du 4 déc.)

`v011_balayage_des_mutants_du_bloc` remplace chacun des 22 octets du bloc par chacune des 255 autres
valeurs (5 610 mutants), en environ 10 s. Un mutant est tué s'il s'écarte de l'oracle rapide
`premier_ecart`, sinon de l'oracle complet `ecarts_v011`.

**Avant la revue** (oracle sans les cas « petite pièce » et « champs libres ») : 29 survivants. Parmi eux,
des mutants **dangereux**, qu'aucun test ne voyait :
- `OpSub` → `OpMod` (octet 4) : `v_e mod v_1` vaut `v_e − v_1` tant que le reste au coffre dépasse la
  moitié de la pièce, ce que tous les essais faisaient ; sur une petite pièce, la règle des frais
  disparaissait.
- `0` → `OpTxLockTime` (0xb5), `OpTxGas` (0xb7) ou `OpTxPayloadLen` (0xc4) aux octets 5 et 11 :
  l'indice de sortie devenait un champ que le dépensier choisit (temps de verrouillage, gaz, longueur
  de la charge utile) ; tous les essais les laissaient à zéro. Avec un temps de verrouillage de 1, la
  comparaison portait sur la sortie 1 (le reste au coffre) : miette acceptée.
Ces mutants supposent une erreur du compilateur précisément à cet octet : le bytecode réel est juste.
Mais le banc n'aurait pas vu une telle erreur. L'oracle les tue désormais (cas (a) et (b) de
`premier_ecart`).

**Après la revue** : 5 594 tués, **16 survivants, tous équivalents** :

| Octet du bloc | Mutant | Pourquoi équivalent |
|---|---|---|
| 0 ; 5, 11, 15 | `OpTxInputIndex` ↔ `0` | une seule entrée (`tx.inputs.length == 1`, vérifié avant) : l'entrée active est l'entrée 0 |
| 2 | `1` → `OpTxInputCount` | une seule entrée |
| 17 | `2` → `OpTxOutputCount` | deux sorties exactement |
| 2 | `1` → `OpTxVersion` | la sortie 1 porte une lignée : interdit en version 0 (`CovenantBindingInV0`) ; version > 1 inconnue (`UnknownTxVersion`) : la version vaut 1 |
| 14, 20 | `OpVerify` → `OpDiv` | `x / booléen` échoue si le booléen est nul, laisse `x` sinon |
| 14, 20 | `OpVerify` → `OpMod` | `x mod booléen` échoue si nul, laisse 0 à la place de `frais`, que plus rien ne lit |
| 21 | `OpDrop` → `OpToAltStack`, `OpNip`, `OpCat`, `OpEqual`, `OpBlake2bWithKey` | retirent `frais`, ou remplacent `libre` et `frais` par un seul élément ; ni `libre` ni `frais` ne sont relus, l'`OpDrop` final de `pay` retire ce qui reste |

La liste exacte est vérifiée par le test (`SURVIVANTS_ATTENDUS`) : un nouveau survivant le fait échouer.

## 5. Coût

| | v0.10 | v0.11 |
|---|---|---|
| Taille du script | 660 octets | 682 octets |
| `pay` imposé, unités de script (même paiement du banc) | 101 916 | 102 055 (+139), limite 129 999 pour `CB_PAY` = 12 |
| Masse d'un paiement de l'outil (calcul / transitoire / stockage) | 2 951 / 4 084 / 23 286 | 2 973 / 4 172 / 23 286 |
| Frais minimaux de relais (testnet, 100 sompi/g) | 295 100 | 297 300 (l'outil paie min(1 500 000, montant / 4)) |

Mesuré par `v011_disponibilite_selon_le_prix_du_gramme` et `v011_outil_relais_et_quart`.

## 6. Limites de cette lecture

- Paramètres de référence seulement ; le banc (autres paramètres) vérifie le comportement, et les tests
  de mutants retrouvent le bloc par son contenu.
- Le sens des opcodes est celui de `kaspa-txscript` 2.2.0 (`Cargo.lock`) ; la table de désassemblage
  de `tools/` est celle de la 2.1.0, identique pour les opcodes de ce bloc.
- Le balayage ne couvre que les mutants d'UN octet du bloc ; le code hérité est couvert par les lectures
  des versions précédentes.
- Ce qui n'est pas dans le script (zéro en sortie, masse de stockage, frais minimaux, ordre des
  transactions quand les blocs sont pleins) est traité dans la note Red Team, pas ici.
