# Cœur v0.10 : le bytecode compilé, comparé octet par octet à celui de la v0.9.2

*Revue interne, 3 décembre 2026. Source : `contracts/coeur.sil` (empreinte `8bc0e57a…`).
Référence : `contracts/archive/coeur-v0.9.2.sil` (empreinte `67d122e0…`), lue opcode par opcode dans
`spec/coeur-bytecode-v0.9.2.md`.*

Objet : montrer que le seul changement de la v0.10 (le destinataire imposé facultatif de `pay`) est,
une fois compilé, **un bloc inséré dans `pay` et rien d'autre**. Ce document ne relit pas les 550
octets hérités : il prouve qu'ils sont inchangés, puis lit le bloc ajouté.

**Résultat en quatre lignes.**
- `pay`(v0.10) = `pay`(v0.9.2) + un bloc de 109 octets (octets 105–213) + un `OpDrop` (octet 269).
- `ownerControl` et `absorb` sont ceux de la v0.9.2, **octet pour octet**, décalés de 110.
- L'empreinte du destinataire apparaît deux fois, toutes deux dans le bloc ; nulle part ailleurs.
- Le compilateur n'ajoute aucun contrôle de son cru dans le bloc, et n'en retire aucun ailleurs.

Ces quatre lignes ne reposent pas sur la lecture : le test
`lignee::tests::v010::v010_bytecode_v092_plus_un_bloc` les vérifie à chaque exécution de la suite,
pour un coffre libre et pour un coffre à destinataire imposé.

## 1. Ce qui a été lu, et comment le reproduire

| | Cœur v0.9.2 | Cœur v0.10 libre | Cœur v0.10 à destinataire imposé |
|---|---|---|---|
| Source | `archive/coeur-v0.9.2.sil`, `67d122e0…` | `coeur.sil`, `8bc0e57a…` | `coeur.sil`, `8bc0e57a…` |
| Bytecode | 550 octets, `78375a86…` | 660 octets, `fc61dd81…` | 660 octets, `e2f28bc0…` |
| `destinataireSpkHash` | (pas de paramètre) | 32 octets nuls | `edb9a9ae…9e1d2b`, empreinte du script de l'adresse de la clé de test 3 |

Autres paramètres, communs aux trois : propriétaire et agent, clés de test 1 et 2 ; C = 200 000 000
sompi ; R = 864 000 ; retour = empreinte de l'adresse de la clé 1. Ce sont les paramètres de
référence de `contracts/EMPREINTES.txt`, et les trois empreintes de bytecode sont celles de ce
fichier. Compilateur SilverScript figé à `7eb04634`, moteur `kaspa-txscript` 2.2.0 (`Cargo.lock`).

```
mkdir -p /tmp/v010
cd cli && PLAFOND_EXPORT_V010=/tmp/v010 RUSTUP_TOOLCHAIN=stable \
  cargo test --release --locked v010_bytecode_v092_plus_un_bloc
for f in coeur-v0.9.2 coeur-v0.10-libre coeur-v0.10-impose; do
  python3 ../tools/desassembler.py /tmp/v010/$f.hex > /tmp/v010/$f.txt
done
diff <(sed 's/^ *[0-9]* *//' /tmp/v010/coeur-v0.9.2.txt) <(sed 's/^ *[0-9]* *//' /tmp/v010/coeur-v0.10-impose.txt)
```

Le `diff` des deux désassemblages (colonne des positions retirée) rend exactement deux blocs : 13
lignes ajoutées après la ligne 45 (le bloc du destinataire), 1 ligne ajoutée après la ligne 80 (un
`OpDrop`). Aucune ligne retirée, aucune ligne modifiée. Le désassemblage de la v0.9.2 compte 278
lignes, celui de la v0.10 en compte 292.

Conventions : celles de `spec/coeur-bytecode-v0.9.2.md`, §2 (octets comptés à partir de 0, bornes
comprises ; pile écrite du fond vers le sommet ; « L 115 » = ligne 115 de `contracts/coeur.sil`).

## 2. La correspondance, octet par octet

| Octets v0.10 | Octets v0.9.2 | Contenu | Identique ? |
|---|---|---|---|
| 0–8 | 0–8 | aiguillage : sélecteur `pay` (`6d66d856`), `OpIf`, `OpDrop` | oui |
| 9–104 | 9–104 | `pay` : taille de la signature, `checkSig`, gardes de `period` et `capacity`, une entrée et deux sorties, `moi`, sortie 1 = `moi`, sortie 0 ≠ `moi` | oui |
| **105–213** | (rien) | **le bloc du destinataire imposé, 109 octets** (§3) | **ajouté** |
| 214–268 | 105–159 | `pay` : règle de lignée, `spent`, `spent <= capacity`, délai, contrôle [0, 2^32), `OpCheckSequenceVerify` | oui |
| **269** | (rien) | **`OpDrop`** : retire la variable `libre` | **ajouté** |
| 270–273 | 160–163 | `OpDrop OpDrop OpDrop 1` : fin de `pay` | oui |
| 274–283 | 164–173 | aiguillage : `OpElse`, sélecteur `ownerControl` (`c9cea155`), `OpIf`, `OpDrop` | oui |
| 284–599 | 174–489 | corps de `ownerControl` (rechargement, retrait partiel, gel) | oui |
| 600–609 | 490–499 | aiguillage : `OpElse`, sélecteur `absorb` (`e9bc8920`), `OpIf`, `OpDrop` | oui |
| 610–654 | 500–544 | corps de `absorb` | oui |
| 655–659 | 545–549 | `OpElse OpReturn OpEndIf OpEndIf OpEndIf` | oui |

Total : 105 + 109 + 55 + 1 + 390 = 660 octets, dont 550 hérités et 110 ajoutés.

Conséquences directes :

- **Les trois sélecteurs sont inchangés.** Une signature ou un script de dépense valable pour une
  entrée de la v0.9.2 désigne la même entrée en v0.10 ; il n'y a toujours ni quatrième entrée ni
  chemin par défaut (`OpReturn`).
- **`ownerControl` et `absorb` n'ont pas bougé d'un octet.** Leurs `OpPick` gardent leurs
  profondeurs : aucun ne peut atteindre la variable `libre`, qui n'existe que dans la branche `pay`
  de l'aiguillage. La borne de perte (`spec/borne-de-perte-v0.9.md`) ne dépend que de règles dont
  les octets sont ceux de la v0.9.2.
- **Les 26 `require` de la v0.9.2 sont tous là**, avec leurs opcodes d'origine ; le source v0.10 en
  compte 27, le vingt-septième est dans le bloc.
- **Les ajouts du compilateur sont ceux de la v0.9.2** : taille de la signature (65 octets, deux
  fois dans le cœur : `pay` et `ownerControl`) et intervalle [0, 2^32) avant chaque
  `OpCheckSequenceVerify`. Il n'en ajoute aucun dans le bloc.

## 3. Le bloc ajouté (octets 105–213)

Pile à l'arrivée : `[agentSig, moi]` (comme à l'octet 105 de la v0.9.2).

| Octets | Opcodes | Sens | Pile après | Source |
|---|---|---|---|---|
| 105–137 | `<32 octets nuls>` | `libre` | `[agentSig, moi, libre]` | L 113 |
| 138–170 | `<destinataireSpkHash, 32 o.>` | le paramètre, inscrit en constante | `[…, libre, dest]` | L 114 |
| 171 | `OpOver` | relit `libre` | `[…, libre, dest, libre]` | L 114 |
| 172–173 | `OpEqual OpNot` | `destinataireSpkHash != libre` | `[…, libre, vrai/faux]` | L 114 |
| 174 | `OpIf` | si le coffre a un destinataire imposé | `[agentSig, moi, libre]` | L 114 |
| 175–176 | `0 OpTxOutputSpk` | script de la sortie 0 (version sur 2 octets, puis le script) | `[…, libre, spk0]` | L 115 |
| 177 | `OpBlake2b` | son empreinte blake2b, 32 octets | `[…, libre, h(spk0)]` | L 115 |
| 178–210 | `<destinataireSpkHash, 32 o.>` | le paramètre, seconde copie | `[…, libre, h(spk0), dest]` | L 115 |
| 211–212 | `OpEqual OpVerify` | `blake2b(sortie 0) == destinataireSpkHash`, sinon échec | `[agentSig, moi, libre]` | L 115 |
| 213 | `OpEndIf` | fin de la condition | `[agentSig, moi, libre]` | L 116 |

Ce qu'on y vérifie, point par point :

1. **La sortie contrôlée est la sortie 0.** L'indice est l'opcode `0` de l'octet 175 (`0x00`), pas
   une valeur de pile : rien de ce que fournit le dépensier ne le choisit. C'est la même sortie que
   celle de la règle « sortie 0 ≠ `moi` » (octets 99–104), et `pay` n'a que deux sorties (octets
   84–91), la seconde étant le coffre.
2. **L'empreinte est celle du script entier, version comprise.** `OpTxOutputSpk` pousse la version
   du script (2 octets, gros-boutiste) suivie du script ; `OpBlake2b` hache le tout. C'est le même
   couple d'opcodes que la règle de l'adresse de retour dans `ownerControl` (octets 404–441 et
   529–567 en v0.10), et le même calcul que `sequestre::spk_hash` dans l'outil. Vérifié sur le
   moteur : un script identique sous une autre version, allongé, tronqué, ou la même clé sous une
   autre forme d'adresse sont refusés (`v010_formes_de_destinataire`, détournements du banc).
3. **La comparaison est une égalité d'octets** (`OpEqual`), pas une comparaison de nombres : pas de
   normalisation, pas de zéros de tête ignorés.
4. **Les deux copies du paramètre sont la même constante.** Octets 139–170 et 179–210 : identiques
   dans les deux bytecodes lus, et le test vérifie que deux coffres v0.10 de mêmes réglages ne
   diffèrent QUE par ces 64 octets. Le compilateur inscrit les paramètres en constantes à chaque
   usage ; il n'y a pas de troisième usage.
5. **La sentinelle « libre » est une constante de 32 octets nuls** (octets 106–137), poussée par un
   `push 32`, et non l'opcode `0` (qui pousserait une chaîne vide, différente de 32 octets nuls).
   Pour un coffre libre, les octets 139–170 sont nuls aussi : `OpEqual` rend vrai, `OpNot` faux, le
   moteur saute de `OpIf` à `OpEndIf`. Les 38 octets sautés (175–212) ne sont que des `push` et des
   opcodes valides : rien n'y est exécuté, rien n'y fait échouer l'analyse du script.
6. **Le bloc ne lit rien d'autre que la sortie 0.** Il ne touche ni `agentSig` ni `moi` (aucun
   `OpPick` plus profond que `OpOver`, qui relit `libre`), et laisse la pile comme il l'a trouvée,
   plus `libre` au sommet.
7. **La suite de `pay` ne voit pas la différence.** Les octets 214–268 n'emploient que `OpDup` et
   des opcodes d'introspection : aucun `OpPick` à profondeur fixe, donc l'élément de plus sous eux
   (`libre`) ne décale rien. C'est pourquoi ces 55 octets sont ceux de la v0.9.2 à l'identique.
   `libre` est retiré par l'`OpDrop` de l'octet 269 ; la pile finale est `[1]`, comme en v0.9.2.

## 4. Ce que le bloc ne fait pas (lu dans le bytecode)

- **Il ne contraint pas la valeur de la sortie 0.** Aucun `OpTxOutputAmount` dans le bloc. La
  dépense (`spent`, octets 225–229) est toujours « entrée − sortie 1 » : ce qui ne va ni au coffre
  ni au destinataire part en frais, dans le plafond et au rythme du contrat. Limite D1 de
  `spec/red-team/coeur-v0.10-2026-12-03.md`.
- **Il n'interdit pas à la sortie 0 de porter une lignée neuve.** Aucun `OpOutputCovenantId` dans
  `pay`, comme en v0.9.2 (limite F2, héritée).
- **Il ne s'applique qu'à `pay`.** `ownerControl` et `absorb` ne contiennent pas l'empreinte du
  destinataire : le propriétaire ne peut toujours envoyer l'argent qu'au coffre ou à l'adresse de
  retour, et `absorb` qu'au coffre. Le destinataire n'est pas une troisième destination pour eux.

## 5. Coût

| | v0.9.2 | v0.10 |
|---|---|---|
| Taille du script | 550 octets | 660 octets |
| `pay`, unités de calcul (budget déclaré par l'outil : 12) | 11 | 11, quelle que soit la forme du destinataire (clé Schnorr, clé ECDSA, adresse script) et jusqu'aux plus grands réglages permis |
| Masse d'un paiement de l'outil (calcul / transitoire / stockage) | voir `masse.rs` | 2951 / 4084 / 23286, standard, frais ordinaires |

Mesuré par `v010_budget_de_calcul_selon_le_destinataire` et `v010_transactions_de_l_outil`.

## 6. Limites de cette lecture

- Elle porte sur les bytecodes des paramètres de référence. Pour d'autres paramètres, les constantes
  changent de longueur (C et R) et décalent les positions ; la structure, elle, est celle du source.
  Le test de comparaison utilise les paramètres de référence ; le banc d'essai (autres paramètres)
  vérifie le comportement, pas les positions.
- Elle s'appuie sur la lecture de la v0.9.2 pour les 550 octets hérités, sans la refaire.
- Le sens des opcodes est celui du moteur `kaspa-txscript` 2.2.0 figé par `Cargo.lock`. Un nœud
  qui exécuterait une autre version du moteur n'est pas couvert par ce document.
- Le sas (`contracts/sas.sil`) n'a pas changé : son bytecode n'est pas relu ici. Un sas contient
  l'empreinte du script de son coffre ; celui d'un coffre v0.10 diffère donc de celui du coffre
  v0.9.2 des mêmes clés par cette seule constante.
