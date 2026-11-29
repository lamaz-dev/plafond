# Rapport hostile sur Plafond (lu : README.md uniquement)

## 1. L'Hérétique : « Plafond est fondamentalement une mauvaise idée »

### Raison 1 : la promesse « worst case garanti » vend une certitude que le réel ne livre pas
- Le slogan dit « combien vos agents peuvent perdre au maximum ». Or la perte réelle d'un agent n'est pas la sortie de KAS : c'est le dommage causé. Un agent piraté qui dépense 0,02 KAS par appel peut exfiltrer des données, acheter la mauvaise API, signer un engagement, empoisonner un service. Le plafond borne un flux monétaire, pas un préjudice.
- La ligne « Not covered : what the guarantee does not reach, said plainly » est l'aveu : le chiffre qui rassure est le plus petit des deux. Le vrai worst case est dans la colonne qu'on ne lit pas.
- Un chiffre « garanti » faux par omission est pire que pas de chiffre : il autorise des délégations qu'on n'aurait pas faites.

### Raison 2 : le problème est mal posé, l'exposition d'un agent se règle par l'architecture, pas par la chaîne
- Qui a vraiment besoin de laisser un agent dépenser des sommes que son propriétaire ne veut pas perdre ? Personne ne met sa trésorerie dans un agent : on y met l'équivalent d'un budget de carte prépayée. À ce niveau, la perte maximale est triviale (le solde), sans covenant.
- Les montants réels (le minimum est d'environ 0,02 KAS par paiement) sont si petits que le coût de mise en place, de compréhension et de maintenance dépasse la perte évitée.
- Le marché des agents qui paient seuls en x402 est hypothétique ; la sécurité est construite avant la demande, sur une chaîne unique (Kaspa) et un seul actif.

### Raison 3 : la garantie repose sur un édifice de confiance fragile, présenté comme une preuve
- Le produit est « non audité, non revu indépendamment, pas de mainnet, ne pas utiliser de vrais fonds », mais le slogan dit « garanti ». Ces deux phrases ne tiennent pas ensemble : aujourd'hui, la garantie est une conjecture de l'auteur.
- La garantie dépend de : un compilateur (SilverScript) épinglé à un commit, un moteur de script, des covenants Kaspa récents, des hypothèses de consensus (« open questions » dans le pre-audit), des KIP en mouvement (KIP-20, KIP-9), et de la discipline du propriétaire (clé, adresse de retour).
- Le contrat a changé de cœur au moins 6 fois en 11 jours (v0.4, 0.5, 0.5.1, 0.6, 0.7, 0.8, 0.9, 0.9.1, 0.9.2) avec des failles trouvées en route (v0.4 contournable, relecture v0.5). Un tel rythme prouve que la borne « prouvée » est régulièrement fausse avant d'être corrigée. Les utilisateurs qui ont des coffres d'anciennes versions doivent les « geler » : la dette est déjà là.
- Un seul auteur, un seul regard : la « preuve sur papier » et les tests sont du même cerveau que le contrat.

## 2. Le Concurrent : « Mon plan pour rendre Plafond inutile en 6 mois »

Dépôt demain matin. Plan :
1. **Mois 1** : je fournis 10 portefeuilles jetables par agent avec un solde fixe, créés par un script de 80 lignes. Perte max = somme des soldes, lisible par un enfant. Zéro covenant, zéro compilateur à épingler.
2. **Mois 2** : tableau de bord « exposition » (somme des soldes + limites par fournisseur) : c'est l'écran « Maximum loss now » de Plafond, sans la chaîne.
3. **Mois 3** : recharge automatique par règle (top-up quand le solde passe sous X, borné par jour), côté serveur de l'entreprise, avec arrêt d'urgence. C'est la « gateway » de Plafond, plus simple.
4. **Mois 4** : compatibilité multi-chaînes et stablecoins, car personne ne veut payer ses APIs en KAS volatil. Plafond reste mono-chaîne.
5. **Mois 5** : audit externe payé et publié. Plafond n'en a pas.
6. **Mois 6** : intégrations natives chez les fournisseurs x402. Plafond n'a que son vendeur de démo.

**La question qui tue : qu'est-ce que Plafond résout que 10 petits portefeuilles séparés (un par agent) ne résolvent pas ?**
Réponses honnêtes du README, et leur limite :
- Un portefeuille jetable borne la perte au solde, mais une fois rempli il ne borne pas le **débit** : il peut être vidé en une seconde. Plafond borne le débit (courbe `C × t / R`). Limite : pour de petits soldes, vider en une seconde ou en 24 h revient au même pour 99 % des usages.
- Plafond permet une grosse réserve unique, avec un plafond de fuite par unité de temps, donc moins de recharges. Limite : le README ne démontre pas que la recharge manuelle de petits portefeuilles coûte plus cher que la complexité du contrat.
- « Même si l'agent est piraté » : vrai aussi pour un petit portefeuille, la clé ne peut perdre que ce qu'elle contient.
- Ce que Plafond a et pas eux : la preuve publique, vérifiable par un tiers, d'une borne de perte dans le temps (un argument d'assurance ou de conformité). Mais ce public n'est pas décrit dans le README.

Verdict du concurrent : la valeur est réelle seulement si on a un gros capital en jeu et une exigence de preuve, deux conditions que le README ne démontre pas.

## 3. L'Utilisateur paresseux : 10 erreurs naturelles

| # | Erreur | Conséquence probable |
|---|---|---|
| 1 | Lit « Plafond tells you how much your agents can lose at most » et déploie sur mainnet avec de vrais fonds | Fonds perdus ou bloqués : « no mainnet deployment, do not use with real funds » est en bas de la liste d'état |
| 2 | Prend « Maximum loss » pour la perte totale de l'entreprise, ignore « Not covered » | Fausse assurance, exposition réelle non mesurée (frais, données, engagements) |
| 3 | Confond le plafond **par achat** (`C`) et le plafond **par période** | Paramètre mal réglé : agent trop bridé (abandon) ou trop libre (perte plus grande qu'attendue) |
| 4 | Envoie des KAS directement à l'adresse du coffre au lieu du « sas » (airlock) | Pièce « poussière » ou fonds non créditables : argent coincé ou mal rattaché |
| 5 | Paye 0,01 KAS ou un petit montant : la masse de stockage dépasse la limite | Transaction rejetée, confusion (« ça ne marche pas »), abandon |
| 6 | Mélange versions : crée un coffre v0.5.1 / v0.7 / v0.9.2 alors que l'outil crée la v0.9.2 | Coffre ancien à geler, garanties différentes, argent immobilisé le temps de migrer |
| 7 | Perd la clé propriétaire ou choisit une mauvaise adresse de retour (« par défaut la trésorerie ») | Argent irrécupérable ou renvoyé à une adresse non contrôlée |
| 8 | Attend de l'agent qu'il dépense tout de suite : « un nouveau mandat démarre à zéro et se remplit avec le temps » | L'agent est refusé au premier paiement, le dev croit à un bug, abandon |
| 9 | Lit les messages de la CLI : elle est en français, le README en anglais, des specs en français | Mauvaise lecture d'une erreur, mauvais retry, doute sur la fiabilité |
| 10 | Utilise la gateway d'entreprise en pensant « sans clé propriétaire = sans risque » ; stocke mal les clés API ou oublie l'arrêt d'urgence persistant | Un agent compromis agit via la passerelle : le plafond on-chain ne protège pas contre la compromission du service lui-même |

Bonus : cloner SilverScript sans le commit exact, ou ne pas épingler la chaîne d'outils : les tests passent ou échouent sans raison claire.

## Ce qu'un nouveau venu retient après 1 minute

> « Plafond est un outil qui garantit sur la blockchain Kaspa que mes agents IA ne peuvent pas perdre plus qu'un certain montant, même piratés. »

**Correspond-il au produit ?** Partiellement, et c'est le problème.
- Oui pour l'intention affichée (slogan, tagline).
- Non pour l'état réel : testnet seulement, non audité, « ne pas utiliser avec de vrais fonds ». Le nouveau venu retient « garanti », pas « expérimental ».
- Non pour le périmètre : la garantie porte sur la sortie de KAS du coffre, pas sur tout ce qu'un agent piraté peut faire (la colonne « Not covered » est noyée dans un tableau puis dans un mur de liens en ligne 35).
- La ligne 35 (un seul paragraphe de statut avec une dizaine de versions et de liens) est illisible : l'utilisateur pressé conclut « ça marche » ou « c'est trop compliqué », jamais « voici ce que je dois faire ».
