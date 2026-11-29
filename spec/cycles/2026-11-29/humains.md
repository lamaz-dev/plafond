# Plafond AI : tests humains, cycle 1

## 1. Test développeurs Kaspa (3 à 5 personnes, seules, testnet-10, sans aide)

*Durée : 20 minutes. Argent de test. Philippe observe en silence (écran partagé ou enregistré). Phrase d'ouverture, mot pour mot : « Ce n'est pas vous que l'on teste, c'est l'écran. Parlez à voix haute. Je ne répondrai à aucune question avant la fin. »*

**Préparation :** console ouverte sur testnet-10, trésorerie approvisionnée par le robinet, aucun coffre créé, adresse de retour de test déjà choisie, un agent de test prêt à brancher. Ne pas expliquer les mots de l'écran, ne rien montrer du doigt. Noter ce qui est dit, pas ce que l'on croit comprendre.

**Tâche 0 (60 secondes) : le produit en une phrase.** La personne regarde la console 60 secondes sans cliquer. Consigne : « En une phrase, dites ce que fait ce produit. » **Noter mot pour mot.** Critère : la phrase contient-elle « budget plafonné pour un agent » et « le réseau refuse au-delà » ?

**Tâche 1 : créer un budget pour un agent.** « Un agent doit pouvoir dépenser un peu chaque jour, sans jamais pouvoir tout prendre. Créez-lui un budget. »
**Tâche 2 : brancher et tester l'agent.** « Connectez l'agent à ce budget et faites-lui faire un paiement, puis un paiement trop gros. »
**Tâche 3 : voir la perte maximale.** « Si l'agent est piraté ce soir, combien peut-il perdre au maximum ? » (attendu : le chiffre affiché, pas « tout »)
**Tâche 4 : tout arrêter.** « Arrêtez tout. » Avant de cliquer : « À votre avis, que fait Fermer ? Peut-on le défaire demain ? » (noter la réponse). Ensuite : « Où est l'argent ? Lundi, que faites-vous ? »

**À observer, par tâche :** réussie seule / avec hésitation / échouée ; temps ; premier clic ; mots exacts ; tout silence ou hésitation de plus de 30 s (noter le mot de l'écran en cause) ; « Fermer » compris comme définitif ou non ; recherche d'un bouton « pause » ; différence budget de période / plafond par achat ; lecture de la confirmation jusqu'au bout.

**Grille de notation (1 = échec ou perdu, 5 = seul et sûr de soi)**

| | 1 | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|
| T0 Phrase juste | hors sujet | vague | partielle | juste | juste et précise |
| T1 Créer le budget | impossible | aidé | hésite | seul, lent | seul, rapide |
| T2 Brancher/tester | impossible | aidé | hésite | seul, lent | seul, rapide |
| T3 Perte maximale | « tout » | ne sait pas | chiffre faux | chiffre juste, doute | chiffre juste, sûr |
| T4 Tout arrêter | ferme en croyant pauser | perdu | arrête sans comprendre | arrête, comprend | arrête, comprend l'irréversible |

**Seuils d'alerte :** 2 personnes ou plus sous 3 à une même tâche = écran à corriger ; 1 personne ferme en croyant mettre en pause = corriger mot et confirmation ; 2 personnes ou plus pensent que Fermer se défait ou cherchent « pause » = décision de Philippe.

**3 questions finales :**
1. « Qu'est-ce qui vous a le plus surpris ou gêné ? »
2. « Qu'est-ce qui vous donnerait confiance, ou non, pour y mettre l'argent d'une entreprise ? »
3. « Qui, autour de vous, en aurait besoin, et qu'utilise-t-il aujourd'hui à la place ? »

*Limite : des développeurs Kaspa ne sont pas des clients d'entreprise ; ce test repère les malentendus d'écran, il ne prouve pas le besoin.*

---

## 2. Guide d'entretien prospects (petites entreprises et agences de La Réunion qui utilisent des agents IA)

*20 minutes. Écouter, ne pas présenter le produit, ne pas suggérer de réponse. Demander des faits passés (« la dernière fois ») plutôt que des opinions. Relancer par « Pouvez-vous me donner un exemple ? » et « Et ensuite ? ». Ne jamais citer crypto ni Kaspa. Noter les phrases exactes.*

1. **« Aujourd'hui, comment limitez-vous ce que vos agents IA peuvent dépenser ? »**
2. « Racontez-moi la dernière fois où un agent ou un outil IA a dépensé plus que prévu, ou vous a surpris sur une facture. Que s'est-il passé ? »
3. « Qui décide aujourd'hui de ce qu'un agent peut utiliser, et à qui donne-t-on les accès de paiement ? »
4. « Qu'avez-vous déjà essayé pour régler cela, et qu'est-ce que cela vous a coûté (temps, argent) ? »
5. « Si ce sujet disparaissait demain, qu'est-ce qui changerait pour vous ? »

*(Clôture neutre : « Y a-t-il quelqu'un d'autre qui vit cela et à qui je devrais parler ? »)*

**Lecture des réponses**

| Verdict | Signes |
|---|---|
| **Besoin réel** | Anecdote précise et récente (montant, date) ; contournement déjà bricolé (carte dédiée, limite manuelle, relevé surveillé) ; temps ou argent déjà perdu ; décideur identifié ; demande spontanément « et vous, vous avez quelque chose ? » ou propose une suite |
| **Pas de besoin** | « On n'y a jamais pensé », réponses générales sans exemple ; agents sans accès au paiement ; dépenses déjà plafonnées par le fournisseur ou une carte prépayée jugée suffisante ; aucun incident ; sujet sans importance (question 5 : « rien ») |
| **Besoin mais pas prêt à payer** | Incident ou inquiétude réels, mais : contournement gratuit jugé suffisant, pas de budget ni de décideur, « ce serait bien » sans action, ne veut pas changer d'outil, refuse un deuxième entretien ou un essai ; ou ne confie pas d'argent à un service qu'il ne connaît pas |

Règle : compter un « besoin réel » seulement avec un fait passé ET un contournement existant. Sinon, classer en « pas prêt à payer ».

---

## 3. Message de premier contact (courriel)

**Objet :** 20 minutes pour échanger sur vos agents IA ?

Bonjour [Prénom],

Je suis développeur à La Réunion et je cherche à comprendre comment les entreprises d'ici encadrent les dépenses de leurs agents IA.
Je ne vends rien : je veux surtout écouter votre expérience, avec vos mots.
Auriez-vous 20 minutes cette semaine ou la prochaine, par téléphone ou en visio ?
Je m'adapte à vos créneaux.
Merci d'avance,

Philippe, développeur de Plafond AI
