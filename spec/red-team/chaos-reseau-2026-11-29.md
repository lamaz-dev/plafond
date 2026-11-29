# Mission « chaos réseau » — rapport (29 nov. 2026)

Périmètre : l'outil seulement (`cli/`, `sdk/python/`). Aucun contrat (`contracts/`) modifié.
Suite complète : `cd cli && RUSTUP_TOOLCHAIN=stable cargo test --release --locked` → **239 tests,
tous passent** (233 avant, 6 nouveaux). SDK Python : `python3 -m unittest discover -s tests` → 9 tests, OK.

## 1. Réorganisations

### Constat de départ

- Le squelette `reorganisation_sous_la_courbe` n'est plus ignoré : c'est déjà un vrai test
  (`cli/src/coeur.rs:1339`, 192 scénarios, plus `reorganisation_cas_choisis`). Il couvre le
  **consensus** : branches A/B, paiements rejoués à d'autres scores, doubles dépenses, gels ; la
  courbe et la borne par fenêtre tiennent sur l'historique final (point a). Rien à y changer.
- Ce qui manquait : l'**état local de l'outil** face à une réorganisation (point b). L'outil ne voit
  que des lectures successives des pièces du coffre (`coffre::suivre`, appelé par la console,
  `console.rs:283`) et décide la fin d'un gel avec `SuiviGel` (R58).

### Défaut trouvé dans `suivre` (corrigé)

Avant correction, `suivre` ne savait pas qu'une pièce dépensée pouvait revenir :

1. Paiement P confirmé et vu (achat noté), puis défait par une réorganisation, puis **ré-inscrit à
   l'identique** : l'achat était noté **deux fois** (même txid, deux entrées).
2. Paiement P défait, **paiement concurrent** Q de la même pièce inscrit à la place : P restait
   compté en plus de Q (achats affichés = P + Q au lieu de Q).
3. Chaîne de paiements défaite d'un coup : tous restaient comptés.

C'est un défaut d'affichage (la perte nette « apports − solde » et l'exposition, qui comptent pour
la sécurité, ne dépendent pas de `suivre`), mais l'historique des achats finissait faux.

**Correction** (`cli/src/coffre.rs`) :
- `AchatVu` garde désormais les pièces disparues (`entrees`, outpoint + valeur) et les
  continuations apparues (`sorties`) de chaque achat (`coffre.rs:95-108`, champs sérialisés
  optionnels : les anciens fichiers se relisent).
- `suivre` (`coffre.rs:137`, bloc `coffre.rs:144-226`) : si une pièce qu'un achat avait dépensée
  **réapparaît** (preuve d'une réorganisation), la valeur revenue moins ce qui a disparu est déduite
  des achats, d'abord de ceux qui sont certainement défaits (ceux qui dépensaient la pièce revenue,
  puis transitivement ceux qui dépensaient leurs continuations), ensuite des plus récents. Une pièce
  revenue n'est jamais prise pour un revenu ni pour un apport. Sans pièce revenue, un retour net
  n'est jamais déduit (il peut venir d'un dépôt de tiers, qui ne doit pas pouvoir effacer les achats).

### Tests ajoutés (module `coffre::chaos_reseau`, `coffre.rs:1549`)

- `reorganisation_suivi_des_achats` (proptest, 512 cas ; validé à 20 000 cas pendant la mise au
  point) : tronc commun (paiements, dépôts), branche A abandonnée, branche B finale qui repart de la
  fourche (horloge comprise), rejoue une partie de A, intercale des doubles dépenses et des dépôts.
  - lectures serrées (une par transaction, une à la fourche) : achats reconnus = **exactement** la
    dépense réelle de la branche finale, et **aucun txid compté deux fois** ;
  - lectures espacées : l'écart entre achats et dépense finale ne dépasse jamais, dans un sens ou
    dans l'autre, ce que la branche abandonnée avait dépensé ; sans réorganisation, compte exact.
- `reorganisation_suivi_cas_choisis` : (1) paiement défait puis concurrent → seul le concurrent
  reste ; (2) même paiement ré-inscrit → compté une fois ; (3) chaîne défaite → plus rien ;
  (4) réorganisation invisible entre deux lectures → total exact si le concurrent dépense plus,
  trop grand (jamais trop petit) s'il dépense moins ; (5) achat regroupant deux paiements dont un
  seul défait → recompté à la seule partie encore vraie.
- `depot_et_paiement_entre_deux_lectures` : limite trouvée par le modèle (hors réorganisation).
- `gel_et_reorganisation_profonde` : voir ci-dessous.
- `cli/proptest-regressions/coffre.txt` (nouveau) : graines des cas difficiles trouvés en cours de
  route, rejouées à chaque exécution.

### Gel (R58)

`SuiviGel` est sain : il ne conclut « stable » qu'après `GEL_STABLE` (100 DAA ≈ 10 s) d'adresse
vide, repart de zéro si l'horloge recule ou si une pièce utilisable reparaît, et reprend
(`ARapatrier`) même après avoir conclu. `coffre092::fermer` a sa propre copie (`vide_depuis`,
`saturating_sub`) : si l'horloge recule, elle attend plus longtemps, ce qui est prudent.
**Limite restante** : `geler`/`fermer` s'arrêtent à la première conclusion stable et suppriment
l'état local. Une réorganisation plus profonde que `GEL_STABLE` après cette conclusion (rare sur
Kaspa, mais pas impossible) laisserait le gel annoncé terminé alors qu'une continuation est vivante.
Le test le montre côté suivi ; la piste : relire l'adresse au lancement suivant de la console et
alerter si une pièce de lignée reparaît après un gel.

## 2. Pas de double paiement après un échec apparent

### Chemins examinés

| Chemin | Relance automatique ? | Constat |
|---|---|---|
| `agent-payer` → `payer_agent` → `coffre::payer` | non (sortie code 2 sur « REFUSÉ ») | **double paiement possible** (corrigé) |
| `coffre::payer` (attente `attente_max`) | boucle d'attente AVANT signature seulement | idem |
| x402, agent (`x402::agent_buy`, routeur, passerelle) | non ; idempotence en mémoire par clé | **double paiement possible avec une nouvelle clé** (corrigé) |
| x402, vendeur (`verify_and_settle`) | lectures relancées (`relance!`), diffusion jamais | répond 402 après diffusion si non accepté en 30 s (`x402.rs:278`) |
| relais `exact` (`relais.rs`) | non, sans état ; le client officiel diffuse | sélection déterministe dans l'ordre fourni ; idempotence laissée au client (payment-identifier) |
| SDK Python (`VaultClient.fetch`) | non ; clé neuve à chaque appel | délai de lecture non intercepté ; clé non rendue (corrigé) |

Les relances de lecture (`relance!` dans `x402.rs:89`) ne rediffusent jamais : correct.

### Le trou

Une transaction ne s'identifie pas par la demande : à chaque appel, l'outil choisit « la plus grosse
pièce prête ». Si la diffusion échoue en apparence (délai dépassé, refus d'un nœud alors qu'un autre
l'a relayée, vendeur muet ou 402 après la remise), l'appelant relance :
- le paiement 1 était en fait inscrit (réponse perdue) : sa pièce a disparu, la relance prend
  **l'autre pièce prête** → second paiement au même vendeur ;
- le paiement 1 est encore en vol : sa pièce est toujours là, mais avec des pièces de même valeur
  (cas normal : `decouper` crée des pièces égales) le choix dépend de l'ordre renvoyé par le nœud
  → la relance peut prendre l'autre pièce, et les deux paiements passer.
Le routeur protège une même clé d'idempotence, mais en mémoire seulement (perdue au redémarrage),
et le SDK génère une clé neuve à chaque appel.

### Correction (minimale)

- Registre des paiements en cours, sur disque à côté de l'état du coffre
  (`<état>.en-cours.json`), une entrée par demande, 20 au plus : `EnCours`, `Sort`, `sort_de`,
  `en_cours_noter/lire/oublier`, `en_cours_de`, `requete_payer` (`coffre.rs:592-680`). La
  transaction signée est **notée avant** d'être remise (réseau ou vendeur) et oubliée dès que
  l'issue est constatée.
- `coffre::payer` (`coffre.rs:704-777`, `reprendre` `coffre.rs:781`) : une demande identique
  (même destination, même montant) à un paiement resté sans issue :
  - `Inscrit` (une sortie de la transaction est au coffre) → renvoie le même txid, rien de signé ;
  - `EnAttente` (sa pièce n'est pas dépensée) → **rediffuse les mêmes octets** ; jamais d'autre
    pièce ; message « EN ATTENTE … Aucun second paiement n'est signé » si le nœud refuse ;
  - `Inconnu` (pièce dépensée sans trace lisible) → erreur « ISSUE INCONNUE … vérifier » une fois,
    la demande suivante paiera. Le mode `forcer` (démonstration du refus) n'est pas concerné.
  - le message de refus indique que la transaction est gardée.
- Choix de pièce factorisé : `piece_prete` (`coffre.rs:678`), utilisé par `payer` et l'agent x402.
- Agent x402 (`x402.rs:441-516`, `decider_precedent` `x402.rs:518`) : même registre, demande =
  hash de la requête + vendeur + montant. En vol → **la même pièce est imposée** (la transaction
  reconstruite a le même identifiant, test à l'appui) ; inscrit → refus « le vendeur est payé » ;
  inconnu → refus une fois. Noté avant la remise, oublié quand le contenu est reçu. Cela couvre
  aussi le redémarrage du routeur (idempotence en mémoire) et les clés neuves du SDK.
- SDK Python (`sdk/python/kaspa_vault/__init__.py`) : délai de lecture / coupure après l'envoi
  interceptés (avant : `TimeoutError` brute) ; `ErreurCoffre.cle_idempotence` rend la clé envoyée
  et le message dit de relancer avec elle.

### Tests ajoutés

- `coffre::chaos_reseau::double_paiement_apres_echec_apparent` : montre l'ancien comportement
  (sans mémoire, la relance choisit l'autre pièce ; avec deux pièces égales, le choix dépend de
  l'ordre de lecture), puis `Inscrit` / `EnAttente` / `Inconnu`, la reconstruction à l'identique
  (même txid), l'aller-retour borsh, et le registre (remplacement, borne de 20, suppression).
- `x402::chaos_reseau::meme_requete_jamais_payee_deux_fois` : décision de l'agent x402.
- SDK : `test_sans_reponse_la_cle_est_rendue_pour_relancer` (faux routeur lent).

## Ce qui reste

1. **Lectures espacées + réorganisation invisible** : si aucune pièce déjà vue ne réapparaît (par
   exemple la pièce intermédiaire d'une chaîne revient), `suivre` ne peut pas savoir ; l'écart est
   borné par la dépense de la branche abandonnée (propriété testée). Exact seulement avec un index
   des transactions.
2. **Dépôt puis paiement de la pièce déposée entre deux lectures** (sans réorganisation) : l'achat
   n'apparaît pas dans la liste (test `depot_et_paiement_entre_deux_lectures`) ; la perte nette
   reste exacte. Piste : compter les apports déclarés jamais vus comme pièces disparues.
3. **Dépôt défait par une réorganisation et jamais ré-inscrit** : l'apport reste dans l'état local,
   la courbe affichée est trop large et la perte nette affichée trop grande (sens prudent).
4. **Gel plus profond que `GEL_STABLE`** : voir §1.
5. **Idempotence du routeur et de la passerelle en mémoire** : perdue au redémarrage. Le registre
   sur disque couvre désormais le cas « même URL, même vendeur, même montant », pas une réponse
   servie avec succès puis rejouée après redémarrage (elle paierait de nouveau : nouvel achat).
6. **402 du vendeur après la remise** : `conclure` le traite comme un refus net, alors que le
   vendeur détient une transaction valable (notre vendeur de démonstration répond 402 s'il ne voit
   pas l'acceptation en 30 s, `x402.rs:278`). Le registre empêche désormais le second paiement ;
   le message pourrait aussi dire « la transaction a pu partir ».
7. Paiement d'un ancien coffre v0.5.1 (`payer_agent_ancien`) : non couvert par le registre.
8. Un paiement accepté (Ok) puis défait par une réorganisation et jamais ré-inscrit : l'agent croit
   avoir payé, le vendeur n'est pas payé (sens sans double paiement ; non traité).
9. Abandon volontaire d'un paiement en attente : supprimer `<état>.en-cours.json` (pas de commande).

## Fichiers modifiés

- `cli/src/coffre.rs` (suivi des achats, registre des paiements en cours, `payer`, tests)
- `cli/src/x402.rs` (agent x402 : même pièce / pas de second paiement, test)
- `cli/src/console_tests.rs` (littéraux `AchatVu` adaptés)
- `cli/proptest-regressions/coffre.txt` (nouveau : graines proptest)
- `sdk/python/kaspa_vault/__init__.py`, `sdk/python/tests/test_client.py`
