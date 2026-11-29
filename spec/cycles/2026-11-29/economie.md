# Essai économique : la borne en euros quand le cours du KAS bouge (cycle 1, 29 nov. 2026)

Hypothèse de départ : un mandat réglé aujourd'hui pour « 100 requêtes par heure, au plus 5 par achat »,
1 requête = 0,0104 $ (tarif de référence de la console), soit 0,4 KAS au cours du jour.
Le contrat fige tout en KAS : C = 5 requêtes = 2 KAS par achat, rythme 40 KAS/h.

| Cours du KAS | 1 requête de référence (0,0104 $) vaut | Plafond par achat (2 KAS) vaut | Perte max sur 24 h (≈ 960 KAS + C) | Effet |
|---|---|---|---|---|
| ÷ 100 | 40 KAS | 0,0005 $ | ≈ 0,25 $ | **l'agent ne peut plus rien acheter** : chaque achat dépasse C, le réseau refuse tout (blocage, pas de perte) |
| ÷ 2 | 0,8 KAS | 0,0104 $ (2,5 req.) | ≈ 12,5 $ | l'agent est rationné de moitié ; budgets « en requêtes » faux |
| × 1 (aujourd'hui) | 0,4 KAS | 0,05 $ | ≈ 25 $ | comme annoncé |
| × 2 | 0,2 KAS | 0,1 $ | ≈ 50 $ | **la perte maximale en euros double** sans que personne n'ait rien réglé |
| × 100 | 0,004 KAS | 5,2 $ | ≈ 2 500 $ | la borne en euros explose ; elle reste bornée par ce qui est dans le coffre (en KAS, lui aussi ×100) |

Constats :
1. La borne est exacte **en KAS**, pas en euros. Toute promesse en devise (« perte max 25 $/jour ») n'est
   vraie qu'au cours du jour de la création. Écart typique de quelques semaines : ±30 à 50 %.
2. Baisse forte : pas de perte, mais un **blocage fonctionnel** (C trop petit pour payer un vendeur en dollars).
   Hausse forte : la **perte possible en euros grossit**, proportionnellement au capital (le coffre vaut plus).
3. La console convertit au cours actuel : elle affiche donc des requêtes et des euros qui dérivent, sans
   prévenir que le mandat a été réglé à un autre cours.
4. Parade de fond : le coffre en stablecoin (C et R en dollars). En attendant : afficher sur chaque mandat
   « réglé au cours du … ; écart depuis : +x % », alerter au-delà de ±20 %, et proposer « réajuster »
   (fermer et recréer au bon cours).
Affirmation du registre concernée : toute phrase qui promet une perte maximale en devise.
