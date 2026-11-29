# Registre des affirmations rassurantes de Plafond (cycle 1)

Périmètre : README.md, en-têtes de contracts/*.sil (hors archive), spec/*.md, spec/red-team/*.md, dist/nouveautes.md, cli/console/index.html (chaînes françaises). Relevé par grep ; aucun fichier du projet modifié.
Notation « Où » : `fichier:ligne`. Dans la console, le dictionnaire français `fr:{…}` tient sur UNE seule ligne (index.html:726) ; la clé est donnée entre parenthèses, et les `data-t` du HTML ont leur propre ligne.
« Preuve » : je ne cite un test ou une démonstration que si je l'ai vu référencé. « Démonstration » = preuve sur papier (spec/borne-de-perte-v0.9.md), non vérifiée par machine (aveu : spec/moteur-de-risque.md:187).
Réserve générale lue dans les documents : contrat et preuve non audités, non relus indépendamment (README.md:~44, moteur-de-risque.md:187) ; aucune transaction « agent compromis » v0.9 sur mainnet ; testnet-10 seulement.

## A. Borne de perte, plafond, « le réseau refuse »

| # | Affirmation (verbatim, court) | Où | Type de preuve existante | Déjà attaquée ? | Fragilité |
|---|---|---|---|---|---|
| 1 | « the Kaspa network enforces it, even if an agent is hacked » / « le réseau refuse… même si l'agent est piraté » | README.md:10 ; console index.html:255 (acc_txt), :311 et :488 (couvre_oui), :275 (g_ok1) ; :726 (acc_e3_txt) | Démonstration (borne-de-perte-v0.9.md §1) + tests `lignee::tests::coffre_entier_sous_la_borne`, `coffre_a_lignee_legitimes_acceptees_attaques_refusees` (borne-de-perte-v0.9.md:~236-246) + essai testnet-10 du 28 nov. (essai-testnet-2026-11-28-v0.9.2.md) et refus d'un paiement hors plafond (nouveautes.md:3). Hypothèse « règles de lignée du réseau » (L4) | W1-W3, S3, L1-L6 (lignee/retrait) ; F4 (marge C du gel) | 3 |
| 2 | « a mandate's total loss never exceeds `C × t / R`, capped at its capital, whatever the agent does » | README.md:37 ; console :360 (courbe_txt), :726 (g_ok4, perte_max_mandat) | Renvoie à la preuve v0.6 (borne-de-perte-v0.6.md), alors que le cœur déployé est v0.9.2 dont la borne a une autre forme (`k×(C+C·D/R)`, borne-de-perte-v0.9.md:40) ; test `agent_avide_ne_depasse_jamais_la_borne` (moteur-de-risque.md:231) | R57 (courbe en retard, corrigé) ; R59 | 4 |
| 3 | « sur toute fenêtre de D unités DAA, un coffre créé avec k pièces perd au plus k × (capacity + capacity × D / period) » « Borne prouvée » | contracts/coeur.sil:55-58 ; borne-de-perte-v0.9.md:38-47 | Démonstration papier + tests lignee.rs (voir #1). « Non vérifié : tout ce qui demande un nœud » (borne-de-perte-v0.9.md:252) | Retrait/F4 : marge C extractible (coeur-v0.9.2:30, 78) | 3 |
| 4 | « le plafond du coffre ENTIER est garanti sans condition » / « Cela vaut sans condition » | contracts/coeur.sil:28-30 ; borne-de-perte-v0.9.md:40 | Démonstration ; condition cachée : « sans condition » suppose les règles de consensus KIP-20 et le moteur kaspa-txscript 2.2.0 figé (borne-de-perte-v0.9.md:232-236), et W9 (version moteur 2.1.0 vs 2.2.0) | W9, L4 | 4 |
| 5 | « Ce que le script ne vérifie pas parce que le réseau le garantit déjà : les sorties ne dépassent jamais les entrées… la pièce a vraiment l'âge annoncé » | contracts/coeur.sil:60-63 | Règles de consensus copiées dans les tests (borne-de-perte-v0.9.md:234) ; relue par aucun tiers ; test de réorganisation `coeur::tests::reorganisation_sous_la_courbe` (moteur-de-risque.md:~196) | R63 (comportement indéfini du compilateur), spec/questions-relecteurs.md (questions 1-3 ouvertes) | 4 |
| 6 | « Les frais sont comptés dans `spent` : la borne tient quels qu'ils soient » / « impossible de vider le coffre par les frais » | contracts/coeur.sil:63 ; contracts/agent_budget.sil:19 | Test `vidage_par_les_frais_refuse` (invariants.md:11) ; W1 fermé par le contrat | W1 ; S2 (frais brûlés par un tiers, borné par `maxFrais`, « valeur à régler après mesure ») | 3 |
| 7 | « Au pire : {j} en 24 h, et jamais plus que ce que vous mettez dans le coffre » | console :726 (resume_mandat) | Dérivé de #3 via cli/src/risque.rs ; « Contrat et preuve non audités » (moteur-de-risque.md:187) | R59 (fenêtre démesurée) | 3 |
| 8 | « Plafond tells you how much your agents can lose at most… guaranteed worst case is the product » ; « mesurable, vérifiable et garanti » | README.md:10, 18, 27 ; moteur-de-risque.md:1 | Dépend de #3 ; l'outil additionne les bornes (moteur-de-risque.md:37) ; test `coffre_moteur_egal_modele` (2 000 séquences, invariants.md:71) | R59, R62 | 3 |
| 9 | « Jamais plus ne peut être perdu. » (sous « Fonds dans le coffre ») | console index.html:341 (solde_txt), :731 | Aucune : phrase ambiguë ; elle peut se lire comme « le solde du coffre est à l'abri », ce que contredit la perte permise #3 et la clé du propriétaire volée (#17) | Non | 5 |
| 10 | « Chaque mandat ne peut jamais perdre plus que son capital alloué » | console :275 (g_ok3), :726 (agents_txt) ; moteur-de-risque.md:133 | Trivial en tant que borne (≤ solde) ; la garantie « repose sur le capital alloué, pas sur la date » (moteur-de-risque.md:135) | R62 (regonflement dépassait le budget affiché, corrigé) | 2 |
| 11 | « Budget garanti par période » / « Règles : budget garanti {b} par période de {p} » | console :730 (budget), :754 (regles), :730 (exposition_txt) | Même base que #3 ; le « budget par période » est une pente de recharge, la rafale `C` est permise d'un coup (R55 choix assumé, threat-model.md:94) | R55 | 3 |
| 12 | « L'agent ne peut que payer, au rythme permis » ; « Un agent ne peut jamais dépenser plus que les fonds de son coffre » | contracts/coeur.sil:73 ; console :301 (agents_txt) | Même base que #1 ; invariant I1 `agent_ne_peut_pas_depasser_le_budget` (invariants.md:11) pour l'ancien contrat | S1, S4 | 2 |
| 13 | « un agent compromis ne dépasse jamais M2 » (supposé totalement compromis) | threat-model.md:19 ; moteur-de-risque.md:231-232 | Test `agent_avide_ne_depasse_jamais_la_borne` ; threat-model.md:19 « Le coffre doit tenir quoi qu'il fasse » | R7 et R-série (threat-model) | 3 |
| 14 | « jamais plus de `maxPerPayment` par paiement » ; « plafond par achat » | threat-model.md:29 ; console :726 (tester_conf) | Test testnet : paiement au-dessus du plafond refusé (README.md:113 L83 ; nouveautes.md:3 « refusé par le réseau »). Attention : `maxPerPayment` n'est plus une règle du cœur v0.9.2 (coeur.sil ne le porte pas dans l'en-tête lu) | Non attaqué sous ce nom pour v0.9.2 | 4 |
| 15 | « Un agent compromis simulé (`agent-payer --sans-verif`) … atteint le réseau, qui le refuse » | dist/nouveautes.md:11 | Essai testnet-10 du 29 nov. (testnet/journal.md cité en nouveautes.md:3) ; essai unique | Non | 3 |

## B. Clé du propriétaire, adresse de retour, non-custodie

| # | Affirmation | Où | Preuve | Attaquée ? | Fragilité |
|---|---|---|---|---|---|
| 16 | « Même si la clé du propriétaire est volée, l'argent ne peut aller nulle part ailleurs » (que coffre / adresse de retour) | contracts/coeur.sil:44-47 ; README.md:39 | Démonstration + sabotage 25 règles `chaque_regle_sabotee_est_detectee` ; relayé non vérifié sur nœud pour retraits partiels (borne-de-perte-v0.9.md:451) | W1, W2, W3, W10, F1, F4 (marge C vers un tiers) | 3 |
| 17 | « Votre propre clé, si elle était volée : elle peut tout faire » vs « ne peut renvoyer l'argent… que vers l'adresse de retour » | console index.html:275 (g_non3 version courte), :726 (g_non3) | Message contradictoire entre deux libellés ; la seconde formulation concorde avec #16 | W1 ; W11 (rechargement nul, blocage) | 4 |
| 18 | « La clé propriétaire peut toujours tout récupérer ou recharger » | spec/threat-model.md:11 | Aucune démonstration citée ; « toujours » contredit W4 (attente avant retrait partiel) et L2 | W4 « acceptée par le propriétaire du projet » | 4 |
| 19 | « Plafond ne détient jamais vos fonds » / « le sas n'a pas de clé de dépense » / « Plafond ne détient jamais l'argent » | console :255 (acc_txt) ; contracts/sas.sil:10 | Pour le sas : lecture du contrat. Pour l'outil : aucune démonstration ; la console garde la clé de l'agent tant qu'il n'est pas connecté et la clé propriétaire chiffrée localement (console :239, :564, :726 cx_ok_txt) ; la passerelle et le routeur existent | R65-R73 (clé agent, secrets) | 4 |
| 20 | « Cette console ne détient plus la clé privée de l'agent » (après connexion) | console :726 (cx_ok_txt, cx_fini, cx_e3) | Essai testnet-10 du 29 nov. (nouveautes.md:3) ; R72 corrigé (clé sortie par lien de session) | R72 CRITIQUE (rapport-2026-11-26-agent.md:26), R73 corrigé l'après-midi | 3 |
| 21 | « Cette adresse sera FIGÉE dans le coffre : personne ne pourra la changer, pas même vous » | console :726 (rt_avert_plateforme) | Lecture du contrat (adresse de retour fixée à la création, coeur.sil:46) ; avertissement honnête | W10 (pièce de retour marquée) fermé v0.9.2 | 2 |
| 22 | « Votre clé… personne, pas même nous, ne peut les récupérer » (sauvegarde) | console :239 (sauv_non_txt) | Aucune ; vrai par conception du chiffrement local | R65-R67 (double authentification, phrase) | 2 |
| 23 | Clés/secrets : « Une fois enregistrée, une clé n'est plus jamais affichée » ; « La clé n'est jamais exportée en clair » ; « jamais effacé » | console :392, :726 (sauvegarde_txt), :205 | Aucun test cité dans ces documents pour ces libellés | R65, R66, R68, R71 | 3 |
| 24 | « Les 24 mots… ne passent jamais par cet ordinateur » (option « le plus sûr ») | console :510 (rt_p1_pourquoi) | Aucune ; « La console n'a pas été ouverte dans un navigateur » (systeme-2026-11-28.md:135) | R66 | 3 |
| 25 | « Cette opération ne dépend ni du serveur de l'agent ni d'aucun prestataire » (arrêt d'urgence) | console :415, :726 (urg_txt, urg_txt_tous) | Gel = entrée `ownerControl` à la clé propriétaire (coeur.sil) ; « gel annoncé terminé trop tôt » R58 corrigé ; « L'arrêt d'urgence reste toujours en un clic » (:445) dépend de la console | R58 | 3 |

## C. Dépôts, sas, lignée

| # | Affirmation | Où | Preuve | Attaquée ? | Fragilité |
|---|---|---|---|---|---|
| 26 | « le nombre de pièces du coffre est fixé à la création et ne peut plus JAMAIS augmenter, quelle que soit la clé compromise » | contracts/coeur.sil:28 ; README.md:35 | Démonstration §4 (borne-de-perte-v0.9.md:123-135) ; `le_reseau_refuse_une_lignee_usurpee` ; test `lignee_une_seule_heritiere` | L1, L2, S3, W3 | 3 |
| 27 | « Aucune clé ne peut ensuite détourner ce dépôt : il ne peut que… » ; « Tout ce qui est envoyé à cette adresse ne peut que recharger ce coffre ou revenir à votre adresse de retour » | contracts/sas.sil:6-8 ; README.md:35 ; console :726 (depot_txt) | `le_depot_ne_va_que_dans_la_lignee_du_coffre` (tests/sas_tests.rs) ; essai testnet-10 du 28 nov. (versement sans signature) ; faux : un dépôt trop petit ne peut pas être versé (S6) et un dépôt tardif après gel est orphelin (console :726 orph_txt) | S3, S5, S6, S7 | 4 |
| 28 | « un dépôt ne peut donc pas ajouter un rythme de dépense » | contracts/sas.sil:15-16 | Démonstration (§4, §5) ; test `s3_ouvert_en_v08_ferme_en_v09` | S3 (fermé) | 2 |
| 29 | « une pièce envoyée à l'adresse du coffre par un tiers… l'agent ne peut pas la dépenser, personne ne peut la regonfler » | contracts/coeur.sil:31-33 ; borne-de-perte-v0.9.md:179 | `autre_lignee_a_la_meme_adresse_argent_du_tiers_seulement` | L1 (limite assumée figée par un test) | 3 |
| 30 | « Il ne sera jamais versé dans le coffre » (dépôt après fermeture) | console :726 (orph_txt) | Démonstration lemme N (borne-de-perte-v0.9.md:183) ; outil seulement | S5, L2 | 3 |
| 31 | « Sans danger pour les fonds » (poussière déposée par n'importe qui) | threat-model.md:92 (R53) | Raisonnement ; borne-de-perte-v0.9.md:179 | R53, S2 | 2 |
| 32 | « Un coffre fermé ne se rouvre pas » ; « le plus petit dépôt renvoyé en entier » | console :726 (nouveau_coffre_note, petits_frais) ; nouveautes.md:7 | Pas de test cité ; « La console n'a pas été ouverte dans un navigateur » (systeme-2026-11-28.md:135) | W5, L2 | 3 |

## D. Identité du coffre et vérification par un tiers

| # | Affirmation | Où | Preuve | Attaquée ? | Fragilité |
|---|---|---|---|---|---|
| 33 | « Retrouve chaque coffre depuis son origine… et vérifie qu'il porte bien sa lignée, sans faire confiance à aucun serveur » | console :472, :726 (lignee_txt, lignee_ok) | Étape 1 par le calcul (verification-sas.md:98-118) ; tests `geneses_piegees_toutes_refusees`, `fiches_adversariales_refusees` (genese-2026-11-28.md:58, 99) ; mais « console… n'a pas été essayée dans un navigateur » (genese:~127, systeme:135) et l'étape 2 lit un nœud | G1-G10, S7 | 4 |
| 34 | « Le coffre, c'est la lignée X… identifier le coffre par (adresse, lignée), jamais par l'adresse » | borne-de-perte-v0.9.md:20, 205 ; spec/verification-sas.md:29 | Démonstration + `coffre092::tests::trois_lignees_a_la_meme_adresse_seule_x_compte` (outil-2026-11-29.md:9) | G1, G2, S7 (haute, identité), scénarios 1-4 de la relecture externe | 4 |
| 35 | « Il suffit de calculer l'identifiant… » la vérification refuse sans corriger, un nœud qui ment est refusé par l'accord de deux nœuds | verification-sas.md:51, 105 ; genese-2026-11-28.md:32 (G6) | Accord de deux nœuds ; G9 « Deux nœuds publics complices : limite assumée » ; « indépendance réelle des nœuds publics » non vérifiée (systeme:135) | G6, G9 | 4 |
| 36 | « Création inhabituelle » acceptée mais signalée (k, valeurs inégales) | outil-2026-11-29.md:10 | Test `verification::tests::creation_valide_mais_inhabituelle_signalee` | relecture externe, scénario 2 | 2 |
| 37 | « une fausse fiche cohérente avec une fausse clé passe pour qui ne connaît pas la vraie clé » (limite avouée) | outil-2026-11-29.md:11 | Aucune ; renvoyé à un sujet produit | relecture externe, scénario 4 | 5 |
| 38 | « Vérifiez que l'adresse de dépôt est… » ; « Vous pouvez la vérifier sur n'importe quel explorateur » | console :460 (adr_proprio_txt), :726 | Aucune ; dépend du bon explorateur | Non | 3 |
| 39 | Historique : « reconstituée depuis le registre public et vérifiée ; elle ne peut pas être modifiée après coup » | console :408, :726 (histo_txt) | Aucune ; la ligne est vérifiée par l'outil, l'immutabilité vient de la chaîne sauf réorganisation | Réorganisations (moteur-de-risque.md:~196) | 3 |
| 40 | « Tout ce qu'on affiche vaut pour l'état lu sur le nœud interrogé » | moteur-de-risque.md:~190 | Aveu explicite | G6, G9 | 1 |

## E. Séquestre, ardoise, vendeur, liste blanche

| # | Affirmation | Où | Preuve | Attaquée ? | Fragilité |
|---|---|---|---|---|---|
| 41 | « le vendeur est payé SEULEMENT si un vérificateur a signé la preuve de livraison » ; « une preuve ne peut plus encaisser un second » | contracts/delivery_escrow.sil:15, 6 | Essai testnet : faux preuve rejetée, remboursement avant délai refusé (README.md:116-117) ; E3 `remboursement_apres_delai` (invariants.md:36) | R22, R26, R42, R44 ; « l'honnêteté du vérificateur relève de l'application » (pre-audit.md:149) | 3 |
| 42 | « le vendeur, et lui seul, encaisse le DERNIER bon » | contracts/ardoise.sil:8 | Aucune preuve citée dans l'en-tête ; R60 | R60 | 3 |
| 43 | « Chaque agent ne peut payer que les vendeurs de sa liste » | (retiré) ; console `g_non1` / c-g-vendeurs | « faux comme garantie du réseau » (systeme-2026-11-28.md:12) ; reformulé | systeme-2026-11-28 | 1 |
| 44 | « Le relais x402 de Plafond n'est pas exposé » (lignée sur la sortie du vendeur) ; vendeur refuse une pièce à lignée | outil-2026-11-29.md:14 ; systeme-2026-11-28.md:10 | Test existant non nommé ; correctif amont « prêt, non envoyé » | F2 | 3 |
| 45 | « Le vendeur ne livre qu'après acceptation par le réseau d'un paiement venant d'un coffre authentique et solvable » | threat-model.md:12 | Aucune démonstration ; « authentique » repose sur #33-35 | R15, R41 (relance), F2 | 4 |
| 46 | « Plafond adds a loss bound… (a compromised agent and a dishonest merchant together cannot exceed it) » | README.md:144-146 | Lien vers borne-de-perte.md (v0.5.1, ancien contrat) et non v0.9 : lien obsolète ; le vendeur malhonnête est dans le modèle #3 | R61 | 4 |

## F. Assurance globale, audit, tests

| # | Affirmation | Où | Preuve | Attaquée ? | Fragilité |
|---|---|---|---|---|---|
| 47 | « proven on paper and verified by tests against the real Kaspa script engine » ; « reproducible in one command: ./verify-proof.sh » | README.md:37-38 | Tests lignee.rs ; verify-proof.sh existe (non exécuté ici) ; preuve non vérifiée par machine (moteur-de-risque.md:187) | Mutations (mutations.md) | 3 |
| 48 | « automated CI on every push, long fuzzing campaign every week » | README.md:40 | Aucune ici (config CI non lue) ; `coffre_moteur_egal_modele` 2 000 séquences (invariants.md:71) | Non | 3 |
| 49 | « Aucune faille nouvelle » / « aucune transaction connue ne dépasse la borne » (relectures externes, 29 nov.) | pre-audit.md:138 ; outil-2026-11-29.md:3-4 ; coeur-v0.9.2:30 | Relectures automatisées ; pas d'audit humain ; README « not independently reviewed, not audited » (README.md:42) | F4 trouvé en relecture externe | 4 |
| 50 | « Contract unchanged since v0.9.2 (same fingerprints) » ; empreintes vérifiées en CI | dist/nouveautes.md:2 ; README.md:~100 | Fichier contracts/EMPREINTES.txt, diff en CI (README) ; test `versions_precedentes_archivees_a_l_identique` | Non | 2 |
| 51 | « 550 octets, 27 de moins… » et taille/masse (« plus petit paiement ≈ 0,02 KAS ») | contracts/coeur.sil:11-13 ; README.md:118 | Mesure testnet (journal L337) ; « Non vérifié : prix au gramme mainnet » (coeur-v0.9.2:135) | W6, L3 | 2 |
| 52 | « Cœur v0.9.2 : tried on testnet-10 » | README.md:35 | essai-testnet-2026-11-28-v0.9.2.md (étapes 1-n) ; borne-de-perte-v0.9.md:252 affirme « aucune transaction v0.9 diffusée » : daté avant l'essai, jamais mis à jour | W8, S8 | 3 |

## Les 5 plus fragiles

1. **#9, « Jamais plus ne peut être perdu » (console:341)** : phrase absolue, lue sous le solde du coffre, sans aucune preuve, et en contradiction avec la perte maximale permise (#3) et la clé propriétaire volée.
2. **#37, ancrage d'identité du propriétaire** : toute la chaîne « vérifiée par le calcul » repose sur la clé du propriétaire (étape 0), mais une fausse fiche cohérente passe : aucun correctif de code, seulement « sujet produit ».
3. **#2 / #46, courbe `C × t / R` et lien README vers borne-de-perte.md (v0.5.1)** : la phrase phare du README renvoie à des preuves de v0.5.1/v0.6 alors que le cœur déployé est v0.9.2 avec une borne de forme différente ; reassurance forte, référence périmée.
4. **#19, « Plafond ne détient jamais vos fonds »** : vrai pour le sas, mais la console, le routeur et la passerelle manipulent clés d'agent et clé propriétaire ; aucune démonstration de non-custodie de l'outil, et la série R65-R73 montre que ces fuites ont existé.
5. **#4 / #5, « garanti sans condition » reposant sur le réseau** : dépend du consensus KIP-20, de la version du moteur (W9) et d'un compilateur figé, avec des questions ouvertes (questions-relecteurs.md) ; seul avis tiers : IA, aucun audit humain.
