# Cœur v0.11 : le bytecode compilé, comparé octet par octet à celui de la v0.10

*Relecture Red Team indépendante, 3 décembre 2026. Source : `contracts/coeur.sil` (empreinte
`b0ce7da3…`). Référence : `contracts/archive/coeur-v0.10.sil` (empreinte `8bc0e57a…`), lue dans
`spec/coeur-v0.10-bytecode.md`. Note associée : `spec/red-team/coeur-v0.11-2026-12-03.md`.*

Objet : montrer que le seul changement de la v0.11 (deux règles de plus dans `pay`, à destinataire
imposé seulement) est, une fois compilé, **un bloc de 22 octets inséré dans la branche « destinataire
imposé » de `pay`, et rien d'autre**, puis lire ce bloc opcode par opcode, avec l'état de la pile.
Ce document ne relit pas les 660 octets hérités : il prouve qu'ils sont inchangés.

**Résultat en cinq lignes.**
- `pay`(v0.11) = `pay`(v0.10) + un bloc de 22 octets (octets 213–234), placé juste avant l'`OpEndIf`
  du destinataire imposé : il n'est exécuté que si l'empreinte du destinataire n'est pas nulle.
- `ownerControl` et `absorb` sont ceux de la v0.10 (donc de la v0.9.2), **octet pour octet**, décalés de 22.
- Le bloc ne fait que **vérifier** (deux `OpVerify`) et rend la pile telle qu'il l'a trouvée : la v0.11
  n'accepte, par construction, aucune transaction que la v0.10 refuse.
- Les soustractions sont dans le bon ordre, vérifiées contre le débordement par le moteur, et ne
  peuvent pas devenir négatives sous les règles de consensus ; le seuil 3 000 000 est un nombre positif.
- L'`OpPick 2` relit bien la constante « libre » (32 octets nuls), et l'`OpDrop` final retire bien `frais`.

Ces lignes sont vérifiées à chaque exécution de la suite : `v011_bytecode_v010_plus_un_bloc` (position
et contenu du bloc, reste identique), `v011_mutants_du_bytecode` (chaque opcode du bloc altéré dans le
script compilé est vu par le banc, sauf un mutant équivalent, §4), `v011_differentiel_avec_la_v010`.

## 1. Ce qui a été lu, et comment le reproduire

| | Cœur v0.10 imposé | Cœur v0.11 libre | Cœur v0.11 à destinataire imposé |
|---|---|---|---|
| Source | `archive/coeur-v0.10.sil`, `8bc0e57a…` | `coeur.sil`, `b0ce7da3…` | `coeur.sil`, `b0ce7da3…` |
| Bytecode | 660 octets, `e2f28bc0…` | 682 octets, `2c8582c9…` | 682 octets, `13e5ac6b…` |
| `destinataireSpkHash` | `edb9a9ae…9e1d2b` (clé de test 3) | 32 octets nuls | `edb9a9ae…9e1d2b` |

Paramètres de référence de `contracts/EMPREINTES.txt` (propriétaire et agent : clés de test 1 et 2 ;
C = 200 000 000 ; R = 864 000 ; retour = adresse de la clé 1). Les trois empreintes de bytecode
recalculées ici (blake2b-256) sont celles de ce fichier. Compilateur SilverScript figé à `7eb04634`,
moteur `kaspa-txscript` 2.2.0.

```
mkdir -p /tmp/v011
cd cli && PLAFOND_EXPORT_V011=/tmp/v011 RUSTUP_TOOLCHAIN=stable \
  cargo test --release --locked v011_mutants_du_bytecode
for f in coeur-v0.10-impose coeur-v0.11-libre coeur-v0.11-impose; do
  python3 ../tools/desassembler.py /tmp/v011/$f.hex > /tmp/v011/$f.txt
done
diff <(sed 's/^ *[0-9]* *//' /tmp/v011/coeur-v0.10-impose.txt) <(sed 's/^ *[0-9]* *//' /tmp/v011/coeur-v0.11-impose.txt)
```

Le `diff` rend un seul bloc : 19 lignes ajoutées après la ligne 57 (le bloc v0.11 ; 19 opcodes, 22
octets avec les 3 octets de donnée du seuil). Aucune ligne retirée ni modifiée. 292 lignes pour la
v0.10, 311 pour la v0.11. Entre v0.11 libre et v0.11 imposé, seules les deux copies de l'empreinte
diffèrent (lignes 47 et 55), comme en v0.10.

Conventions de `spec/coeur-bytecode-v0.9.2.md`, §2 : octets comptés depuis 0, bornes comprises ;
pile écrite du fond vers le sommet ; « L 136 » = ligne 136 de `contracts/coeur.sil`.

## 2. La correspondance, octet par octet

| Octets v0.11 | Octets v0.10 | Contenu | Identique ? |
|---|---|---|---|
| 0–212 | 0–212 | aiguillage `pay` ; signature, gardes, une entrée deux sorties, `moi`, sortie 1 = `moi`, sortie 0 ≠ `moi` ; `libre`, test du destinataire, `OpIf`, `blake2b(sortie 0) == destinataire` | oui |
| **213–234** | (rien) | **le bloc v0.11, 22 octets** (§3) | **ajouté** |
| 235 | 213 | `OpEndIf` du destinataire imposé | oui |
| 236–290 | 214–268 | lignée, `spent`, `spent <= capacity`, délai, [0, 2^32), `OpCheckSequenceVerify` | oui |
| 291 | 269 | `OpDrop` : retire `libre` | oui |
| 292–295 | 270–273 | `OpDrop OpDrop OpDrop 1` : fin de `pay` | oui |
| 296–305 | 274–283 | aiguillage `ownerControl` (`c9cea155`) | oui |
| 306–621 | 284–599 | corps de `ownerControl` | oui |
| 622–631 | 600–609 | aiguillage `absorb` (`e9bc8920`) | oui |
| 632–676 | 610–654 | corps de `absorb` | oui |
| 677–681 | 655–659 | `OpElse OpReturn OpEndIf OpEndIf OpEndIf` | oui |

Total : 213 + 22 + 447 = 682 octets. Les sélecteurs, l'absence de chemin par défaut et les profondeurs
de `OpPick` de `ownerControl` et `absorb` sont inchangés : ils ne voient ni `libre` ni `frais`, qui
n'existent que dans la branche `pay`.

## 3. Le bloc ajouté (octets 213–234)

Pile à l'arrivée, à l'intérieur de la branche « destinataire imposé » (après l'`OpVerify` de
l'octet 212) : `[agentSig, moi, libre]`. On note `v_e` la valeur de l'entrée active, `v_0` et `v_1`
celles des sorties 0 et 1.

| Octets | Opcodes | Sens | Pile après | Source |
|---|---|---|---|---|
| 213 | `OpTxInputIndex` | indice de l'entrée active (`this.activeInputIndex`) | `[…, libre, i]` | L 136 |
| 214 | `OpTxInputAmount` | `tx.inputs[i].value` | `[…, libre, v_e]` | L 136 |
| 215–216 | `1 OpTxOutputAmount` | `tx.outputs[1].value` | `[…, libre, v_e, v_1]` | L 136 |
| 217 | `OpSub` | `v_e − v_1` (= `spent`) | `[…, libre, v_e − v_1]` | L 136 |
| 218–219 | `0 OpTxOutputAmount` | `tx.outputs[0].value` | `[…, libre, v_e − v_1, v_0]` | L 136 |
| 220 | `OpSub` | `frais = v_e − v_1 − v_0` | `[…, libre, frais]` | L 136 |
| 221 | `OpDup` | copie de la variable locale `frais` | `[…, libre, frais, frais]` | L 137 |
| 222–225 | `push 3 : c0c62d` | 3 000 000 (petit-boutiste, bit de signe nul) | `[…, frais, frais, 3000000]` | L 137 |
| 226 | `OpLessThanOrEqual` | `frais ≤ 3 000 000` | `[…, libre, frais, booléen]` | L 137 |
| 227 | `OpVerify` | sinon échec | `[…, libre, frais]` | L 137 |
| 228–229 | `0 OpOutputCovenantId` | identifiant de lignée de la sortie 0 (32 octets nuls si aucune) | `[…, libre, frais, cov₀]` | L 139 |
| 230–231 | `2 OpPick` | relit l'élément de profondeur 2 : `libre` | `[…, libre, frais, cov₀, libre]` | L 139 |
| 232 | `OpEqual` | égalité d'octets | `[…, libre, frais, booléen]` | L 139 |
| 233 | `OpVerify` | sinon échec | `[…, libre, frais]` | L 139 |
| 234 | `OpDrop` | retire `frais` (fin de portée) | `[agentSig, moi, libre]` | L 140 |
| 235 | `OpEndIf` | (hérité) | `[agentSig, moi, libre]` | L 140 |

Ce qu'on y vérifie, point par point :

1. **L'ordre des soustractions.** `OpSub` dépile `b` (sommet) puis `a` et pousse `a − b`
   (`kaspa-txscript`, `opcodes/mod.rs`, `OpSub`). Octet 217 : `v_e − v_1` ; octet 220 :
   `(v_e − v_1) − v_0`. C'est le source ligne 136. L'ordre inverse des deux soustractions
   (`v_e − v_0 − v_1`) donnerait le même nombre : c'est le seul mutant équivalent du bloc (§4).
2. **Débordement et signe.** `OpTxInputAmount` et `OpTxOutputAmount` convertissent le montant (u64)
   en i64 et échouent au-delà de 2^63 − 1 ; `OpSub` utilise `checked_sub` et échoue en cas de
   débordement. Les montants sont tous ≤ MAX_SOMPI (2,9 × 10^18 < 2^63) : aucun débordement possible,
   vérifié sur le moteur avec une pièce de MAX_SOMPI (`v011_bords_et_lignees_sur_la_sortie_0`).
   `frais` serait négatif seulement si les sorties dépassaient l'entrée, ce que le consensus refuse ;
   le script, comme pour `spent` (octets 247–251), s'appuie sur cette règle et ne la répète pas.
3. **Le seuil.** `03 c0 c6 2d` pousse trois octets petit-boutistes : 0x2dc6c0 = 3 000 000 ; l'octet de
   poids fort (0x2d) a son bit 7 nul, donc le nombre est positif, et l'encodage est minimal. Le test
   vérifie que ces octets sont `3_000_000u32.to_le_bytes()[..3]`. Altérer le bit de signe (0xad)
   ou le dernier chiffre (3 000 001 ou 2 999 999) est vu par le banc (§4).
4. **La comparaison.** `OpLessThanOrEqual` dépile `b = 3 000 000` puis `a = frais` et pousse
   `a <= b` : bornes comprises, comme le source. `OpLessThan` à la place est vu (frais = seuil refusé).
5. **`OpOutputCovenantId`.** Il dépile l'indice (opcode `0`, constante du script, pas une donnée
   fournie par le dépensier) et pousse `output.covenant.map(|c| c.covenant_id).unwrap_or(ZERO_HASH)` :
   32 octets nuls pour une sortie sans lignée, sinon l'identifiant. Une lignée d'identifiant nul
   n'existe pas (préimage blake2b de zéro). La constante comparée est la même que la règle W10 de
   `ownerControl` (`aucune`), ici `libre`, poussée à l'octet 105 par un `push 32`.
6. **L'`OpPick`.** Au moment de l'octet 230, la pile est `[agentSig, moi, libre, frais, cov₀]` ;
   `2 OpPick` copie l'élément situé deux places sous le sommet, donc `libre`. Altéré en `1 OpPick`
   (`frais`) le script refuse tout paiement imposé ; en `0 OpPick` (`cov₀` lui-même) la règle devient
   vide et la pièce marquée repasse : les deux sont vus (§4).
7. **L'`OpDrop`.** L'octet 234 retire `frais`, la variable locale du bloc. Sans lui (`OpNop`), un
   élément de trop resterait sur la pile jusqu'à la fin, et le moteur refuse toute pile finale de plus
   d'un élément (`CleanStack`) : le mutant est vu (tous les paiements imposés refusés).
8. **Les deux branches.** Coffre libre : `libre == destinataireSpkHash`, `OpIf` faux, le moteur saute
   les octets 175–234 (60 octets, tous des opcodes valides ou des données de `push`) jusqu'à l'`OpEndIf`
   de l'octet 235 ; rien n'y est exécuté, la pile reste `[agentSig, moi, libre]`. Coffre imposé : le bloc
   s'exécute après la vérification du destinataire et laisse la même pile. Dans les deux cas, la suite
   de `pay` (octets 236–295) voit exactement la pile de la v0.10.
9. **v0.11 ⊆ v0.10.** Le bloc ne contient ni saut, ni opcode qui modifie autre chose que la pile, ni
   `OpCheckSequenceVerify` ; son effet net sur la pile est nul et il ne peut que faire échouer
   (`OpVerify`, ou erreur du moteur). Une transaction acceptée par la v0.11 suit donc dans le script
   v0.10 exactement le même chemin, avec la même pile, et y est acceptée. Seule différence observable
   hors du script : la longueur (682 octets), donc l'adresse, la masse et le calcul (§5).

## 4. Sabotages du bytecode (indépendants du source)

`v011_mutants_du_bytecode` altère le bloc **dans le script compilé** (le sas est recompilé pour le
script altéré) et rejoue : les 21 transactions légitimes, les 105 attaques de la v0.9.2, les
contournements et détournements de la v0.10, et 8 paiements imposés aux bornes (miette ; frais = seuil
et seuil + 1, pour une grande et une petite dépense ; frais nuls ; pièce marquée ; paiement ordinaire).

| Mutant | Vu par |
|---|---|
| `OpLessThanOrEqual` → `OpLessThan` | frais = seuil refusé à tort |
| `OpSub` (217 ou 220) → `OpAdd` | paiements légitimes refusés |
| `1` → `0` à l'octet 215 (`v_e − 2·v_0`) | paiements légitimes refusés |
| `0` → `1` à l'octet 218 (`v_e − 2·v_1`) | miette acceptée (frais négatifs) |
| seuil 3 000 001 / 2 999 999 | borne exacte franchie / refusée à tort |
| seuil négatif (bit de signe) | paiements légitimes refusés |
| `OpVerify` (227) → `OpDrop` | miette acceptée |
| lignée lue sur la sortie 1 | paiements légitimes refusés (la sortie 1 porte la lignée du coffre) |
| `2 OpPick` → `1 OpPick` / `0 OpPick` | paiements refusés / pièce marquée acceptée |
| `OpVerify` (233) → `OpDrop` | pièce marquée acceptée |
| `OpDrop` (234) → `OpNop` | paiements refusés (`CleanStack`) |
| **ordre des soustractions inversé** | **aucun : mutant équivalent** (même nombre, pas de débordement possible) |

## 5. Coût

| | v0.10 | v0.11 |
|---|---|---|
| Taille du script | 660 octets | 682 octets |
| `pay` imposé, unités de script (même paiement du banc) | 101 916 | 102 048 (+132), limite 129 999 pour `CB_PAY` = 12 |
| Masse d'un paiement de l'outil (calcul / transitoire / stockage) | 2 951 / 4 084 / 23 286 | 2 973 / 4 172 / 23 286 |
| Frais minimaux de relais (testnet, 100 sompi/g) | 295 100 | 297 300 (l'outil paie 1 500 000) |

Mesuré par `v011_disponibilite_selon_le_prix_du_gramme` et `v011_transactions_de_l_outil`.

## 6. Limites de cette lecture

- Paramètres de référence seulement (les constantes C et R changent de longueur ailleurs) ; le banc
  (autres paramètres) vérifie le comportement, et le test de mutants retrouve le bloc par son contenu.
- Le sens des opcodes est celui de `kaspa-txscript` 2.2.0 (`Cargo.lock`) ; la table de désassemblage
  de `tools/` est celle de la 2.1.0, identique pour les opcodes de ce bloc.
- Ce qui n'est pas dans le script (zéro en sortie, masse de stockage, frais minimaux, ordre des
  transactions quand les blocs sont pleins) est traité dans la note Red Team, pas ici.
