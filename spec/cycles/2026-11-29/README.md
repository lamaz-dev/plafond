# Cycle 1 (29 nov. 2026) : sortir du circuit fermé

Méthode : `claude/methode-developpement-plafond.md` (projet) ; registre : `spec/affirmations.md`.

| Agent | Modèle | Ce qu'il a vu | Rapport |
|---|---|---|---|
| Boîte noire | Fable | les deux `.sil` sans aucun commentaire | `boite-noire.md` |
| Hérétique, concurrent, utilisateur paresseux | Sonnet | le README seul | `heretique.md` |
| Registre des affirmations | Sonnet | le dépôt, lecture seule | `../affirmations.md` |
| Préparation des humains | Sonnet | le script de test existant | `humains.md` |
| Essai économique (cours ×100 / ÷100) | Claude | — | `economie.md` |

## Constats retenus (vérifiés par Claude)
1. Boîte noire : aucun vol trouvé ; elle retrouve seule la borne (≈ 2C par période glissante), le faux sas (S7), le facteur k de la création et la marge C du gel (F4). Nouveau : le rythme est compté en blocs (cadence du réseau, R6) ; récupération des pièces hors lignée jamais essayée sur testnet.
2. La borne est exacte en KAS et en blocs, pas en devise ni en heures.
3. Textes inexacts corrigés : README (F4, borne périmée `C·t/R` et lien v0.6, statut « testnet, non audité » sous le slogan), preuve v0.9 (« aucune transaction diffusée »), console (`g_non3`, « Plafond ne détient jamais vos fonds »).

## Corrections faites
- README et README.fr : F4, borne v0.9 `k × (C + C·D/R)`, « exacte en KAS et en blocs », statut sous le slogan.
- Console : cours du KAS noté à la création de chaque mandat ; la fiche affiche l'écart depuis et alerte à ±20 % ; rythme « compté en blocs » ; `g_non3` et la phrase sur la garde des fonds corrigés (fr, en, ja).
- Essai testnet `tests/essai-hors-lignee.py` (KAS envoyés directement au coffre fermé, rendus par le bouton).

## Pour les humains (prochaine étape)
Script de test, guide d'entretien prospects et premier message : `humains.md`.
