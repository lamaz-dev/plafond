# Cœur v0.9.2 : la borne de perte vérifiée par un solveur

*Revue interne, 29 novembre 2026. Contrats inchangés.*

Objet : remplacer, là où c'est possible, la démonstration écrite de `spec/borne-de-perte-v0.9.md`
par une démonstration vérifiée par une machine (le solveur SMT Z3), par récurrence, pour **toutes**
les valeurs entières de 64 bits, et dire sans détour ce qui reste écrit à la main.

**Résultat en cinq lignes.**
- **Aucun contre-exemple réel.** Z3 n'a trouvé aucune suite d'opérations qui dépasse la borne, ni
  aucune valeur pour laquelle le calcul compilé accepte une dépense que la règle refuse.
- **Arithmétique (prouvé, 64 bits)** : le délai compilé est exact, tient dans [0, 2^32), et la règle
  du script équivaut exactement à celle de l'outil, pour `pay` comme pour le retrait partiel. Une
  réserve connue (R59), maintenant précise : avec les seules gardes du contrat, la somme
  `spent × period + capacity` **peut** déborder ; le moteur refuse alors la dépense (§3.2).
- **Un emplacement (prouvé, par récurrence)** : sur toute fenêtre de `D` unités, la fuite vaut au plus
  `min(C, C·g/R) + C·D/R ≤ C + C·D/R`. Le gel ajoute au plus `C`, une fois.
- **`k` emplacements (non prouvé par la machine)** : le passage à `k × (C + C·D/R)` repose sur
  l'invariant de lignée (lemmes N et H), qui reste un lemme écrit. Seule la somme est vérifiée.
- **Trois précisions** sorties des essais, sans effet sur les fonds (§5).

## 1. Relancer

```
pip install --break-system-packages z3-solver        # version utilisée : 5.4.1.0, Python 3.13
python3 tools/z3/arithmetique.py                     # environ 40 s
python3 tools/z3/induction.py                        # moins d'une seconde
python3 tools/z3/induction.py --reels                # les mêmes obligations sur les réels
python3 tools/z3/arithmetique.py --eclate64          # en plus : tentative par éclatement en bits (10 min)
```

Chaque script affiche une ligne par énoncé et rend le code 0 si tout est conforme.
- `PROUVÉ (UNSAT)` : la négation de l'énoncé n'a aucune solution ; l'énoncé vaut pour toutes les valeurs.
- `TÉMOIN (SAT)` : un exemple était attendu (la borne est atteinte, une règle retirée casse la
  borne, un réglage aberrant déborde) ; il est affiché.
- `CONTRE-EXEMPLE` : l'énoncé est faux ; les valeurs sont affichées. Il n'y en a aucun.

## 2. Ce qui est prouvé, ce qui ne l'est pas

| Affirmation | Statut | Où |
|---|---|---|
| `spent × period` ne déborde pas sous les gardes du contrat | prouvé | `arithmetique.py`, A1 |
| `spent × period + capacity − 1` ne déborde pas sous les gardes du contrat | **faux tel quel** : la somme peut déborder, le moteur refuse ; prouvé sous la garde de l'outil `C × (R + 1) ≤ 2^63 − 1` | A2 (témoin), A3, A4 |
| le délai compilé est dans [0, 2^32) dès que les gardes passent | prouvé (et `délai ≤ period`) | B1 |
| le verrou relatif revient à `délai ≤ âge` | prouvé, aussi en vecteurs de 64 bits | B2, B3 |
| dépense acceptée ⇒ `C > 0`, `R > 0`, `spent ≤ C`, `spent ≤ floor(C·âge/R)` | prouvé, sans autre hypothèse que « sorties ≤ entrées » | C1, C2 |
| `âge ≥ ceil(spent·R/C)` compilé ⇔ `spent ≤ floor(C·âge/R)` | prouvé quand le calcul ne déborde pas ; prouvé sans réserve sous la garde de l'outil | C3, C5 ; écart : C4 |
| `C ≤ 0` ou `R ≤ 0` : aucun paiement | prouvé, mais pour `C < 0` c'est le réseau qui refuse, pas le script | D1 à D4 |
| les mêmes énoncés pour les frais du retrait partiel | prouvé | bloc `retrait` |
| gel : perte `≤ C` ; `absorb` : `C > 0` et sortie `≥ valeur + C` | prouvé, aussi en vecteurs de 64 bits | G1, G2 |
| un emplacement : l'invariant tient au départ, chaque transition le conserve, il donne la borne | prouvé | `induction.py`, (i) à (iii) |
| la borne est atteinte ; chaque règle retirée la casse | témoins | (vi), (vii) |
| `k` emplacements : somme des bornes | prouvé (un pas de récurrence sur `k`) | (iv) |
| le coffre n'a jamais plus de `k` emplacements, indépendants | **lemme écrit** (N, H, invariant de lignée) | `borne-de-perte-v0.9.md`, §2 à §4 |
| le bytecode fait ce que dit le modèle | **lecture** opcode par opcode, pas une preuve | `coeur-bytecode-v0.9.2.md` |

## 3. `tools/z3/arithmetique.py`

### 3.1 Le modèle

Ce qui est modélisé, opération par opération, dans l'ordre du bytecode (octets 51–83, 116–159,
337–415 de `spec/coeur-bytecode-v0.9.2.md`) :

```
garde   : period < 2^32  &&  capacity <= (2^63 − 1) / period       (les deux côtés toujours calculés)
dépense : spent = entrée − sortie 1                  (pay)
          frais = entrée − sortie 0 − sortie 1       (retrait partiel, branche prise si sortie 0 < entrée)
plafond : dépense <= capacity
délai   : ((dépense × period + capacity) − 1) / capacity
ajout du compilateur : 0 <= délai < 2^32
verrou  : OpCheckSequenceVerify, puis le verrou relatif du réseau
```

Le moteur (`kaspa-txscript` 2.2.0, `opcodes/mod.rs`, relu pour cette revue) calcule en entiers
signés de 64 bits avec `checked_add`, `checked_sub`, `checked_mul`, `checked_div` : **un
dépassement ou une division par zéro est une erreur, donc un refus, jamais un enroulement**. La
division tronque vers zéro. Le modèle fait de même : chaque opération rend son résultat et la
condition « pas d'erreur ». Rien n'est supposé sur l'absence de dépassement : soit elle est
prouvée, soit le dépassement est compté comme un refus.

Hypothèses prises au réseau (non prouvées ici) : les montants sont des entiers positifs que le moteur
lit sans erreur ; avec une seule entrée, la somme des sorties ne dépasse pas l'entrée ; le verrou
relatif est `séquence & 0xffffffff ≤ âge` et l'opcode refuse une séquence dont le bit 63 est levé
(`spec/borne-de-perte-v0.6.md`, §2).

### 3.2 Résultats

Trente-huit énoncés (dix-huit pour `pay`, les dix-huit mêmes pour le retrait partiel, deux pour le
gel et `absorb`), tous conformes à 64 bits.

**Débordements.**
- A0 : le réseau donne `spent ≥ 0` (et `frais ≥ 0`), et leur calcul ne déborde pas.
- A1 : sous les gardes du contrat, `spent × period ≤ C × R ≤ 2^63 − 1`. Prouvé.
- A2 : sous les gardes du contrat **seules**, `spent × period + capacity` peut dépasser `2^63 − 1`.
  Témoin : `C = 2^63 − 1`, `R = 1`, `spent = 1` (la somme vaut `2^63`). Le moteur refuse la dépense.
  C'est la limite R59, déjà connue de l'outil (`Coeur::verifier`) ; elle n'est pas nouvelle, mais
  le commentaire du contrat (« capacity × period ne déborde pas, le calcul du délai reste exact »)
  ne couvre que le produit, pas la somme.
- A3 : avec la garde de l'outil `C × (R + 1) ≤ 2^63 − 1`, aucune erreur de calcul n'est possible.
- A4 : sans elle, la somme est le **seul** endroit où le calcul peut déborder.

**Délai.** B1 : dès que les gardes passent et que le calcul va au bout, `0 ≤ délai ≤ period < 2^32`.
Le contrôle [0, 2^32) ajouté par le compilateur ne refuse donc rien de plus dans une transaction
valide. B2 et B3 : pour un délai de cet intervalle, il existe une séquence acceptée par l'opcode et
par le réseau si et seulement si `délai ≤ âge`.

**Équivalence avec l'outil.**
- C1 (sûreté, sans réserve) : toute dépense acceptée vérifie `C > 0`, `R > 0`, `spent ≤ C` et
  `spent ≤ floor(C × âge / R)`, la formule de `Coeur::immediate` (calcul sur 128 bits). C2 : et
  donc `spent × R ≤ C × âge`, l'inégalité dont part la récurrence du §4.
- C3 (équivalence exacte) : pour `C > 0`, `R > 0`, quand le calcul ne déborde pas,
  `âge ≥ délai compilé` ⇔ `spent ≤ floor(C × âge / R)`. Au sompi et à l'unité DAA près, dans les
  deux sens.
- C4 (l'écart) : dans la zone de débordement d'A2, la formule de l'outil dit « permis » et le
  moteur refuse. L'écart ne va que dans ce sens : l'outil peut annoncer plus que le script, jamais
  moins. Il ne concerne que des réglages que l'outil refuse à la création.
- C5 : sous la garde de l'outil, l'équivalence est complète, sans réserve.

**Réglages aberrants.**
- D1 : `C ≤ 0` ou `R ≤ 0` : aucune dépense n'est acceptée, pourvu que `spent ≥ 0`.
- D2 : `R ≤ 0` avec `C > 0` : le script refuse seul.
- D4 : `C = 0` : le script refuse seul (division par zéro).
- D3, D3′ : `C < 0` : **le script seul accepterait** une dépense négative (témoin : `C = −1`,
  `R = 1`, pièce de 0, sortie 1 de 1, délai 3 ; autre témoin avec `R = −2`). C'est la règle du
  réseau « sorties ≤ entrées » qui l'interdit. Voir §5.
- G1 : un gel accepté perd au plus `C`. G2 : `absorb` exige `C > 0` et rend au moins `valeur + C`.

### 3.3 Comment c'est prouvé, et ce que cela vaut

Chaque énoncé est écrit une seule fois, pour une largeur `W` et deux écritures du moteur.

| Écriture | Largeur | Énoncés | Verdict | Temps de solveur |
|---|---|---|---|---|
| entiers tenus dans [−2^63, 2^63 − 1], erreur hors de l'intervalle | 64 bits | 38 | tous conformes | 0,5 s |
| vecteurs de bits éclatés en bits | 64 bits | 10 (sans produit ni quotient d'inconnues) | tous conformes | 1,1 s |
| vecteurs de bits éclatés en bits | 8 bits, 10 bits | 38 | mêmes verdicts | 3,6 s ; 32 s |
| entiers tenus dans l'intervalle | 8 bits, 10 bits | 38 | mêmes verdicts | 0,3 s ; 0,5 s |

**Écart avec la consigne, à dire clairement.** La preuve à 64 bits des énoncés qui contiennent un
produit ou un quotient de deux inconnues n'est **pas** faite en vecteurs de bits. Par éclatement
en bits, Z3 ne conclut pas : essai du 29 novembre, 30 s par énoncé, 18 énoncés sur 38 sans
réponse (A1, A3, A4, B1, C1, C2, C3, C5 et D1 des deux blocs) ; les 20 autres concluent, avec les
mêmes verdicts. La traduction automatique des vecteurs de bits en entiers par Z3 a aussi été
essayée : résultats instables d'un énoncé à l'autre, abandonnée. La preuve retenue écrit donc
chaque valeur comme un entier mathématique borné, avec l'erreur hors bornes. Pour une arithmétique
qui **refuse** le dépassement au lieu d'enrouler, c'est la même chose : `checked_mul(a, b)` rend le
produit exact s'il tient sur 64 bits, une erreur sinon. La confiance dans cette écriture vient de
trois recoupements : les 10 énoncés prouvés aussi en vrais vecteurs de 64 bits ; les 38 énoncés
prouvés par les deux écritures à 8 et 10 bits, avec deux procédures de décision différentes ; et
les témoins rejoués par un moteur de référence en Python pur, sans Z3.

Ce que ce script ne prouve pas : que le bytecode calcule bien ces expressions (c'est la lecture de
`spec/coeur-bytecode-v0.9.2.md`, §6), ni que le moteur réel se comporte comme `opcodes/mod.rs` a été
lu (ce sont les tests du dépôt contre le vrai moteur). Le modèle du verrou ne vaut que pour un
délai dans [0, 2^32) : hors de cet intervalle, l'opcode lit les octets bruts du nombre, et le
codage des négatifs n'est pas celui du modèle. Le contrôle du compilateur précède toujours
l'opcode, et B1 montre que le délai y est de toute façon.

## 4. `tools/z3/induction.py`

### 4.1 Le modèle : un emplacement comme machine à états

Un emplacement est la suite des pièces qui descendent d'une pièce de la genèse : zéro ou une pièce
à tout instant.

| Variable | Sens |
|---|---|
| `viv` | la pièce existe (faux après un gel) |
| `t`, `c` | score DAA courant ; score de création de la pièce (âge = `t − c`) |
| `v` | valeur de la pièce |
| `L` | fuite cumulée : paiements, leurs frais, frais des retraits (variable témoin) |
| `G` | perte cumulée au gel : ce qui ne revient pas à l'adresse de retour (variable témoin) |
| `a`, `La`, `Ga`, `Ba` | fenêtre ouverte à un moment quelconque : score, fuite, perte au gel et crédit à l'ouverture |

| Transition | Conditions | Effet |
|---|---|---|
| temps | `dt ≥ 0` | `t += dt` |
| `pay` | `0 ≤ s ≤ C`, `s·R ≤ C·(t − c)`, `s ≤ v` | `L += s`, `v −= s`, pièce recréée au score `t` |
| retrait partiel | reste `r < v`, part reprise `p ≥ 0`, `f = v − r − p ≥ 0`, `f ≤ C`, `f·R ≤ C·(t − c)` | `L += f`, `v = r`, pièce recréée au score `t` |
| rechargement | `v′ ≥ v` | pièce recréée au score `t` |
| `absorb` | `v′ ≥ v + C` | pièce recréée au score `t` |
| versement du sas | `v′ ≥ v + d − F`, et la règle propre de la pièce | pièce recréée au score `t` |
| gel | sortie `o ≥ v − C`, `o ≥ 0` | `viv` devient faux, `G += v − o` |

Les conditions de `pay` et du retrait sont celles que `arithmetique.py` prouve du calcul compilé
(C1, C2, A0). Les réglages sont quelconques avec `C > 0` et `R > 0` ; pour `C ≤ 0` ou `R ≤ 0`, D1
montre qu'il n'y a ni paiement ni retrait, donc aucune fuite. Toutes les variables sont des
entiers mathématiques sans limite de taille : la récurrence vaut a fortiori pour 64 bits.

### 4.2 L'invariant

Le « crédit » de la preuve écrite (§5 et §9.3 : intervalles disjoints, somme qui télescope) devient
un potentiel. On note `K = min(C·R, C·(t − c))` si la pièce existe, `0` sinon : c'est `R` fois ce
que l'emplacement peut fuir tout de suite.

```
Inv0 : t ≥ c,  v ≥ 0,  (viv ⇒ G = 0)
Inv1 : t ≥ a,  0 ≤ Ba ≤ C·R,
       R·(L − La) + K  ≤  Ba + C·(t − a),
       G − Ga ≤ C,  (viv ⇒ G = Ga)
```

Lecture : chaque fuite est payée par le crédit, qui retombe à zéro (la pièce repart d'un âge nul) ;
le temps le recharge d'au plus `C` par unité, sans dépasser `C·R`. À l'ouverture de la fenêtre,
`Ba = K`.

### 4.3 Obligations prouvées

| | Obligation | Verdict |
|---|---|---|
| (i) | la création donne `Inv0` ; ouvrir une fenêtre dans un état quelconque vérifiant `Inv0` donne `Inv1` | prouvé (2) |
| (ii) | chacune des 7 transitions conserve `Inv0`, puis `Inv1` | prouvé (14) |
| (iii) | `Inv1` ⇒ `R·(L − La) ≤ C·R + C·D`, soit `L − La ≤ C + C·D/R` | prouvé |
| (iii) | borne fine : `R·(L − La) ≤ min(C·R, C·g) + C·D` | prouvé |
| (iii) | en sompi entiers : `L − La ≤ floor((min(C·R, C·g) + C·D) / R)`, la formule `Coeur::fenetre` de l'outil | prouvé |
| (iii) | un emplacement gelé ne fuit plus et ne revit pas | prouvé (7) |
| (iii) | gel : `G − Ga ≤ C` ; fuite et gel ensemble : au plus `2C + C·D/R` | prouvé (2) |
| (iv) | `S ≤ j·B` et `x ≤ B` ⇒ `S + x ≤ (j + 1)·B` | prouvé |

Quarante-quatre requêtes, 0,2 s de solveur sur les entiers, 0,4 s sur les réels (43 requêtes, celle
du plancher entier n'y a pas de sens). La fenêtre s'ouvre dans n'importe quel état atteignable et
se lit dans n'importe quel état ultérieur : c'est bien **toute** fenêtre glissante, et la borne
depuis la création en est le cas particulier où la fenêtre s'ouvre à la genèse.

### 4.4 Témoins : le modèle n'est ni vide ni complaisant

- Chaque transition est possible depuis un état sain (7 témoins).
- **La borne est atteinte.** `C` = 200 000 000, `R` = 864 000 : pièce d'âge 864 001, paiement de
  `C`, attente de `R`, paiement de `C`. Fuite `2C = C + C·D/R` avec `D = R`. La borne n'a pas de marge.
- **Fuite et gel : `2C` sur une fenêtre de durée nulle.** Paiement de `C`, puis gel qui perd `C`. C'est
  le cas du §9.4 du document de preuve (clé du propriétaire volée) ; voir §5.
- **Sabotages.** Cinq règles retirées une à une ; chaque fois Z3 trouve en deux transitions une
  fuite au-dessus de `C + C·D/R` : plafond de `pay`, attente de `pay`, plafond des frais du retrait,
  attente du retrait, remise à zéro de l'âge. Avec toutes les règles, aucun chemin de trois
  transitions ne dépasse (redondant avec la récurrence, gardé comme contrôle).

### 4.5 Les `k` emplacements : ce qui reste écrit

La machine vérifie un emplacement et la somme. Elle ne vérifie **pas** :
- que le coffre n'a jamais plus de `k` emplacements (invariant de lignée, `borne-de-perte-v0.9.md`,
  §4), qui repose sur le lemme N (règles KIP-20 du réseau, résistance de blake2b) et le lemme H (au
  plus une héritière, lue dans le script) ;
- que les emplacements sont indépendants : `pay` et le retrait partiel exigent une seule entrée ;
  pour les autres gestes, l'entrée `i` ne contrôle que la sortie `i` ;
- que la liste des transitions est complète : toute dépense d'une pièce passe par l'une des trois
  entrées du script, et un versement du sas par `recharger` (théorème du dépôt, §5 du même document).

Ces trois points sont des propriétés de la forme des transactions et du réseau, pas de
l'arithmétique. Ils sont couverts par la preuve écrite et par les tests contre le vrai moteur
(`lignee::tests`), non par ce travail.

## 5. Contre-exemples et précisions

**Aucun contre-exemple réel.** Trois précisions, par ordre d'importance.

1. **La borne `C + C·D/R` ne compte pas le gel.** Fuite et perte au gel ensemble atteignent
   `2C + C·D/R` par emplacement, et ce maximum est atteint (témoin du §4.4). Ce n'est pas une
   découverte : le document de preuve le dit (§9.4, correctif F4 : « au plus `C` par pièce, une
   seule fois ») et `spec/README.md` aussi. Le théorème est exact tel qu'il est énoncé, puisque
   « fuite » exclut le gel. La machine confirme les deux chiffres et montre qu'ils s'additionnent :
   avec les deux clés volées, la perte totale d'un coffre de `k` pièces peut atteindre
   `k × (2C + C·D/R)`, le second `C` ne pouvant être pris qu'une fois par pièce dans toute la vie
   du coffre. Toute phrase qui cite `k × (C + C·D/R)` seul pour ce cas doit mentionner le gel à côté.
2. **Capacité négative : le script ne refuse pas seul.** Le commentaire du contrat dit « capacité
   ou période nulle ou négative : aucun paiement possible ». C'est vrai (D1), mais pour `C < 0` le
   refus vient du réseau (une dépense négative voudrait une sortie plus grosse que l'entrée), pas
   du script (D3, D3′). Pour `R ≤ 0` avec `C > 0`, et pour `C = 0`, le script refuse seul (D2, D4).
   Sans conséquence : la règle du réseau est une règle de consensus, et l'outil refuse ces réglages
   à la création.
3. **Débordement de la somme (R59).** Voir A2 et C4. Un coffre créé hors de l'outil avec
   `C × (R + 1) > 2^63 − 1` refuserait les dépenses `s` telles que `s × R + C > 2^63 − 1`. Le
   propriétaire garde la main (rechargement, gel) ; rien ne sort au-delà de la borne.

## 6. L'écart entre le modèle et le script réel

- **Le modèle est écrit à la main** à partir du source et de la lecture du bytecode. Rien ne le lie
  mécaniquement aux 550 octets : une erreur de transcription dans `regle()` ou dans `transitions()`
  passerait inaperçue du solveur. Les garde-fous sont indirects : témoins rejoués en Python,
  sabotages, et les tests du dépôt qui exécutent le vrai bytecode.
- **Ce qui est pris au consensus sans preuve** : sorties ≤ entrées ; verrou relatif et score inscrit
  sur les pièces créées (v0.6, §2) ; scores croissants le long de la chaîne retenue ; règles KIP-20.
  Les réorganisations de chaîne ne sont pas modélisées : la récurrence porte sur une histoire.
- **Ce qui n'est pas modélisé du tout** : signatures, sélecteurs, scripts de destination, lignée,
  nombre d'entrées et de sorties, masse et frais minimaux, le sas au-delà de son inégalité de valeur.
- **L'écriture entière** tient lieu de vecteurs de bits pour les énoncés à produit (§3.3).
- **Z3 lui-même** est tenu pour correct. Les énoncés sont petits et deux procédures de décision
  concordent aux petites largeurs ; cela réduit le risque sans l'annuler.

## 7. Temps de solveur

Mesurés le 29 novembre 2026, une seule machine, un seul fil.

| Commande | Requêtes | Solveur | Durée totale |
|---|---|---|---|
| `arithmetique.py --rapide` (64 bits seulement) | 48 | 1,6 s | environ 2 s |
| `arithmetique.py` (avec le recoupement à 8 et 10 bits) | 200 | environ 38 s | environ 40 s |
| `arithmetique.py --eclate64` | 238 | environ 9 min 50 s, dont 18 énoncés arrêtés à 30 s | 9 min 56 s |
| `induction.py` | 44 | 0,2 s | moins d'une seconde |
| `induction.py --reels` | 43 | 0,4 s | moins d'une seconde |
