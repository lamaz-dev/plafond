# Test d'intrusion web : console du propriétaire, passerelle, routeur

*Revue interne, 29 novembre 2026. Contrats inchangés.*

## 1. Périmètre

| Composant | Fichiers |
|---|---|
| Console du propriétaire (127.0.0.1:8404) | `cli/src/console.rs`, `cli/src/console_tests.rs`, `cli/console/index.html` |
| Passerelle d'entreprise | `cli/src/passerelle.rs`, `GATEWAY.md`, `GATEWAY.fr.md` |
| Routeur (un agent) | `cli/src/routeur.rs` |
| Code partagé touché par les constats | `cli/src/sobriete.rs` (journaux), `cli/src/x402.rs` (reçu du vendeur), `cli/src/financement.rs` (cours), `cli/src/entree.rs` (nouveau) |

Hors périmètre : `contracts/` (non modifié), la preuve, le nœud, les sites tiers (explorateur, source
des cours).

Positions d'attaque essayées :

- (a) une page web malveillante ouverte dans le navigateur du propriétaire ;
- (b) un autre processus ou un autre utilisateur de la même machine ;
- (c) un agent malveillant ou compromis qui parle à la passerelle ou au routeur, et un vendeur x402 piégé ;
- (d) l'injection dans la page et la fuite de secrets dans les journaux, erreurs et exports ;
- (e) ajouté en cours de mission : tromper l'affichage avant une confirmation (montant, cours, adresse
  de retour, adresse de dépôt).

## 2. Méthode

Lecture complète du code du périmètre et de la bibliothèque HTTP utilisée (`tiny_http` 0.12.0), puis
essais réels : tests unitaires dans le style existant, et requêtes brutes contre les binaires compilés
(passerelle lancée sur un port libre, avant et après correction). Les commandes `curl` données plus bas
décrivent l'attaque ; seules celles marquées « vérifié sur le binaire » ont été lancées telles quelles,
les autres sont exécutées sous la forme du test cité.

Chaque constat corrigé a son test. Les tests P1 (console), P3 et P4 ont été rejoués sur une copie du
dépôt à l'état de départ : ils y échouent. Le test P2 n'y obtient jamais son refus (la création se
poursuit jusqu'aux appels réseau, sans réponse dans ce bac à sable) : pas d'échec net à montrer, le
défaut se lit dans le code. Les tests P5, P6, P7 et P1 (passerelle) utilisent des fonctions créées par
la correction : ils ne compilent pas sur l'état de départ.

Suite de tests : 239 au départ, 249 à la fin, 0 échec
(`cd cli && RUSTUP_TOOLCHAIN=stable cargo test --release --locked`).

## 3. Constats

| Id | Gravité | Constat | État |
|---|---|---|---|
| P1 | Haute | Une seule requête sans clé ni jeton fige ou arrête la console, le routeur et la passerelle (arrêt d'urgence compris) | **Corrigé** (P1b compris, par la copie corrigée `cli/vendor/tiny_http`) |
| P1b | Moyenne à haute | Corps annoncé gigantesque puis connexion coupée : le programme s'arrête net | **Corrigé** : copie corrigée de la bibliothèque HTTP (`cli/vendor/tiny_http`), test de non-régression |
| P2 | Haute | Compte protégé : le lien de session seul permettait de sortir la trésorerie (mandat à adresse de retour extérieure, puis fermeture), sans mot de passe ni code | **Corrigé** |
| P3 | Moyenne | Raccourcir un journal contenant des accents arrêtait net le programme (console, routeur) | **Corrigé** |
| P4 | Moyenne | Le vendeur x402 choisissait la « transaction » écrite au journal d'audit et dans le lien de preuve | **Corrigé** |
| P5 | Moyenne | Un agent arrêté ou hors politique remplissait le journal d'audit sans limite (disque plein : plus aucun achat pour les autres agents) | **Corrigé** |
| P6 | Faible à moyenne | Cours reçus de l'extérieur montrés sans contrôle : un cours faux fait envoyer plus que ce que l'écran annonce en devise | **Corrigé en partie** (contrôles de vraisemblance ; une première lecture fausse mais cohérente passe encore) |
| P7 | Moyenne | L'arrêt d'urgence de la passerelle faisait la queue derrière les achats en attente | **Corrigé** |
| P8 | Faible | `/api/restaurer` acceptait un mot de passe vide ou court ; `lien()` acceptait n'importe quel schéma d'URL | **Corrigé** |
| P9 à P22 | Faible ou information | Voir la section 6 | Suite du 29-30 nov. : 9 corrigés, 4 documentés, 1 hors périmètre (section 6) |

### P1. Client muet : console, routeur et passerelle figés ou arrêtés sans authentification (haute)

Les trois serveurs traitent les requêtes une par une. La bibliothèque HTTP ne lit le corps d'une
requête de plus de 1024 octets qu'à la demande, et, quand la requête est libérée, elle lit elle-même
ce qui reste du corps annoncé (`equal_reader.rs`, `Drop`). Cette lecture se faisait dans la boucle
unique, même pour un appelant refusé (401) dont le corps n'était jamais lu. Trois effets :

1. **Gel.** Corps annoncé, jamais envoyé, connexion gardée ouverte : la boucle attend sans fin. Plus
   personne n'est servi : ni le propriétaire (bouton d'arrêt), ni les agents, ni l'administrateur
   (`/admin/arret`). Aucune clé, aucun jeton requis.
2. **Arrêt par débordement.** `Content-Length: 18446744073709551615` : erreur « capacity overflow »
   dans la boucle, le programme s'arrête.
3. **Arrêt par mémoire.** Voir P1b.

Un agent authentifié pouvait aussi figer la passerelle par un corps envoyé au compte-gouttes, et un
client qui demande la page de la console (270 Ko) sans la lire pouvait bloquer l'écriture.

Reproduction (état de départ), console puis passerelle :

```bash
# gel : la console ne répond plus tant que cette connexion reste ouverte
( printf 'POST /api/geler HTTP/1.1\r\nHost: 127.0.0.1:8404\r\nContent-Length: 4096\r\n\r\n'; sleep 600 ) | nc 127.0.0.1 8404 &
curl -m 5 http://127.0.0.1:8404/        # délai dépassé

# arrêt : la passerelle se termine (vérifié sur le binaire : « capacity overflow »)
printf 'POST /v1/fetch HTTP/1.1\r\nHost: x\r\nContent-Length: 18446744073709551615\r\n\r\n' | nc 127.0.0.1 8403
```

Depuis une page web (position a), la variante par mémoire suffit (P1b) ; le gel demande de garder une
connexion ouverte sans envoyer le corps, ce qu'un processus local fait sans peine (position b).

Correction (`cli/src/entree.rs`, nouveau, utilisé par `console::porte`, `console::servir`,
`routeur::servir`, `passerelle::servir`) : tout ce qui dépend du client se passe hors de la boucle.
Le corps est lu en entier, borné (16 Kio console, 64 Kio routeur et passerelle), dans un fil à part,
avant que la requête n'entre dans la file ; la réponse est écrite dans un fil à part ; un corps trop
gros est refusé (413) sans être gardé en mémoire. La boucle reste unique : deux achats ne se
chevauchent toujours pas.

Tests : `console::tests::p1_corps_annonce_jamais_envoye_ne_fige_pas_la_console` (échoue sur l'état de
départ), `console::tests::p1_corps_demesure_et_client_qui_ne_lit_pas`,
`passerelle::tests::p1_client_muet_sans_cle_ne_fige_pas_la_passerelle`.
Essai réel sur les binaires, `Content-Length: 18446744073709551615` : avant, le programme s'arrête ;
après, il reste en vie et `/admin/etat` répond 200.

### P1b. Corps annoncé gigantesque : arrêt net (moyenne à haute, CORRIGÉ)

**Correctif (même jour)** : copie de tiny_http 0.12.0 dans `cli/vendor/tiny_http`, utilisée par
`[patch.crates-io]`, avec un tampon borné à 8 Kio (`src/util/equal_reader.rs`, voir `PLAFOND-PATCH.md`).
Test `passerelle::tests::p1b_corps_gigantesque_puis_coupure_n_arrete_pas_la_passerelle` : sans la copie corrigée,
le processus de test s'arrête (« memory allocation of 100000000000 bytes failed », SIGABRT) ; avec, il passe.
Essai réel sur le binaire de la passerelle avec `Content-Length: 900000000` puis coupure : le processus reste en vie.
À retirer dès qu'une version officielle de tiny_http corrige le défaut.

Description d'origine :

En libérant une requête dont le corps n'a pas été lu en entier, la bibliothèque alloue un tampon de la
taille du **reste annoncé** (`vec![0; remaining_to_read]`). Le programme plafonne sa mémoire à 512 Mo
(`sobriete.rs`) : une demande plus grosse échoue et le programme s'arrête net. Les tests ne sont pas
soumis à ce plafond : le défaut ne se voit que sur le binaire.

```bash
# vérifié sur le binaire de la passerelle, AVANT et APRÈS correction : le processus s'arrête (« Aborted »)
python3 -c 'import socket,time; s=socket.create_connection(("127.0.0.1",8403)); s.sendall(b"POST /v1/fetch HTTP/1.1\r\nHost: x\r\nContent-Length: 900000000\r\n\r\n"); time.sleep(1); s.close()'
```

Depuis une page web, contre la console (non exécuté dans un navigateur, déduit de l'essai ci-dessus) :

```html
<script>
const c = new AbortController();
fetch("http://127.0.0.1:8404/", { method: "POST", mode: "no-cors", signal: c.signal,
  body: new Blob(Array(900).fill(new Uint8Array(1e6))) }).catch(() => {});
setTimeout(() => c.abort(), 300);   // coupe pendant l'envoi : le reste annoncé est énorme
</script>
```

Conséquence : indisponibilité seulement. Rien n'est payé pendant que le programme est arrêté ; les
coffres restent bornés par leur contrat ; relancer la console suffit. Mais le bouton d'arrêt de la
console n'est plus là tant qu'elle n'est pas relancée, et un agent déjà connecté continue de dépenser
dans ses limites. Pour la passerelle, un proxy TLS qui met le corps en tampon et borne sa taille
(réglage par défaut de la plupart des proxys) arrête cette requête avant elle.

Pourquoi ce n'est pas corrigé : aucun code de l'outil ne peut empêcher cette allocation, elle est dans
le destructeur de la bibliothèque. Ce que fait déjà la correction de P1 : le corps trop gros est lu
par petits morceaux et jeté, donc un client qui envoie vraiment son corps ne déclenche rien ; il
reste le cas « annoncé, puis coupé ».

Correctif proposé, à décider (il modifie une dépendance) : copier `tiny_http` 0.12.0 dans le dépôt
(`[patch.crates-io]`) et remplacer, dans `src/util/equal_reader.rs`, `vec![0; remaining_to_read]` par
`vec![0; remaining_to_read.min(8192)]`. Une ligne ; le comportement est le même, le tampon est borné.
Autre voie : remplacer la bibliothèque. Dans les deux cas, ajouter au test P1 l'essai sur le binaire.

### P2. Sortir la trésorerie avec le seul lien de session (haute, corrigé)

Sur un compte protégé, « Envoyer » demande le mot de passe, et le code si la double authentification
est active. Mais `POST /api/agents` créait sans rien demander un mandat dont l'adresse de retour était
libre, et `POST /api/geler` (sans mot de passe, pour ne jamais freiner l'arrêt) renvoie le contenu du
coffre à cette adresse. Deux appels avec le jeton de session suffisaient donc à envoyer la trésorerie
à une adresse choisie : le mot de passe et la double authentification étaient contournés. Le jeton
s'obtient par exemple en échangeant le ticket du lien avant le propriétaire (autre utilisateur de la
machine, R73).

```bash
J=<jeton de session> ; A=kaspatest:<adresse de l'attaquant>
curl -s -H "X-Jeton: $J" -d '{"nom":"x","confirmation":"CREER","budget_sompi":100000000000,"periode_daa":864000,"plafond_sompi":20000000,"retour":"'$A'"}' http://127.0.0.1:8404/api/agents
curl -s -H "X-Jeton: $J" -d '{"confirmation":"GELER","agent":"<id rendu>"}' http://127.0.0.1:8404/api/geler
```

Correction (`console.rs`, `retour_hors_ordinateur`) : sur un compte protégé, créer un mandat dont
l'adresse de retour n'est ni la trésorerie ni le portefeuille de retour de test (dont l'envoi demande
déjà le mot de passe) exige le mot de passe, et le code s'il y a double authentification. Sinon : 403,
rien n'est inscrit. Les trois façons de donner l'adresse sont couvertes (ancien appel, portefeuille,
plateforme) ainsi que « Je n'ai rien ». La page (`index.html`) affiche les champs dans la fenêtre de
création dès qu'une situation d'adresse de retour est choisie sur un compte protégé.

Changement visible pour l'utilisateur : sur un compte protégé, créer un mandat vers son téléphone ou
une plateforme demande maintenant le mot de passe. Le mode essai (sans mot de passe) ne change pas.

Test : `console::tests::p2_mandat_a_retour_exterieur_exige_mot_de_passe_et_code`.

### P3. Journal accentué : arrêt du programme au raccourcissement (moyenne, corrigé)

`sobriete::borner` coupait le journal à un octet donné. Si cet octet tombait au milieu d'un caractère
accentué, le programme s'arrêtait (« byte index … is not a char boundary »). Les journaux de la
console contiennent des accents ; celui du routeur contient l'URL demandée par l'agent, telle quelle.

```bash
# environ 600 requêtes : le journal dépasse 1 Mo, la coupe tombe dans un « é » une fois sur deux
for i in $(seq 600); do curl -s -H "Authorization: Bearer $ROUTEUR_CLE" -d '{"url":"https://hors-liste.example/'$(printf 'é%.0s' $(seq 900))'"}' http://127.0.0.1:8403/v1/fetch >/dev/null; done
```

Correction : la coupe avance jusqu'au début du caractère suivant.
Test : `sobriete::tests::p3_journal_accentue_raccourci_sans_arret` (échoue sur l'état de départ).

### P4. Le vendeur choisissait la transaction écrite au journal d'audit (moyenne, corrigé)

Après un achat, `x402::conclure` notait comme transaction la valeur du champ `transaction` du reçu
renvoyé par le **vendeur** (`PAYMENT-RESPONSE`), à la place de celle signée par l'outil. Cette valeur
allait dans le journal d'audit chaîné, dans le lien vers l'explorateur et dans la réponse à l'agent.
Un vendeur pouvait y faire écrire la transaction d'un tiers ou un texte libre, et la vraie transaction
n'était plus tracée.

```
HTTP/1.1 200 OK
PAYMENT-RESPONSE: <base64 de {"success":true,"transaction":"../../addresses/kaspatest:attaquant?"}>
```

Résultat avant correction : `"explorateur": "https://tn10.kaspa.stream/transactions/../../addresses/kaspatest:attaquant?"`.

Correction : la transaction notée est toujours celle que l'outil a signée ; un reçu qui en annonce une
autre est signalé et ignoré.
Test : `x402::vendeurs_malveillants::p4_recu_du_vendeur_ne_remplace_pas_la_transaction_signee`
(échoue sur l'état de départ).

### P5. Journal d'audit de la passerelle rempli par un agent (moyenne, corrigé)

Chaque refus opposé à un agent (agent arrêté, URL hors politique, débit dépassé) écrivait et
synchronisait une ligne, sans limite, avec jusqu'à 2 Ko choisis par l'agent. La limite de débit ne
s'appliquait qu'après le contrôle de politique. Un agent compromis, même arrêté, pouvait remplir le
disque ; or un journal impossible à écrire fait refuser tous les achats, pour tous les agents.

```bash
while :; do curl -s -H "Authorization: Bearer $CLE_AGENT" -d '{"url":"https://hors-liste.example/'$(head -c 1500 /dev/zero | tr '\0' a)'"}' http://127.0.0.1:8403/v1/fetch >/dev/null; done
```

Correction (`passerelle.rs`, `journaliser_refus`) : 30 lignes de refus par minute et par agent ;
au-delà, le refus est toujours opposé, il est compté, et le total part avec la ligne suivante
(`refus_non_journalises_avant`). Le chemin écrit pour un agent arrêté est coupé à 64 caractères.
Demandes, résultats, erreurs, arrêts et reprises restent tous journalisés.
Test : `passerelle::tests::p5_refus_en_rafale_journal_borne`.

### P6. Cours faux : montant envoyé différent de la devise affichée (faible à moyenne, corrigé en partie)

La console convertit avec le cours reçu de l'extérieur les montants saisis en devise (envoyer,
ajouter, budgets). Seul `usd > 0` était contrôlé. Un cours cent fois trop bas (source piratée, réponse
abîmée) fait partir cent fois plus que les « 10 € » saisis ; le récapitulatif affiche les mêmes
« 10 € ». Le nombre de requêtes affiché à côté, lui, ne dépend pas du cours : c'est le seul indice.

Reproduction : faire répondre à la source `{"kaspa":{"usd":0.0005,"eur":0.00046}}` (au lieu de 0,05).

Correction (`financement::cours_plausibles`) : cours nul, négatif ou non fini refusé ; devises
incohérentes entre elles refusées (euro, livre, yen contre dollar ; monnaie stable loin de 1 dollar) ;
saut de plus de 2 fois par rapport au dernier cours accepté écarté tant qu'une seconde lecture ne le
confirme pas. Sans cours, la page n'affiche que des requêtes et ne convertit plus.
Limite : une toute première lecture fausse mais cohérente passe. Une seconde source indépendante
serait la vraie réponse (section 7).
Test : `financement::tests::p6_cours_faux_ecartes`.

### P7. Arrêt d'urgence de la passerelle derrière la file (moyenne, corrigé)

Les requêtes étaient servies dans l'ordre d'arrivée. Un arrêt demandé pendant que des achats
attendaient passait après eux : ils étaient tous payés avant que l'arrêt ne prenne effet.

Correction : les requêtes de l'administrateur passent avant celles des agents en attente ; l'arrêt
n'attend que l'achat en cours.
Test : `passerelle::tests::p7_arret_d_urgence_prioritaire_sur_la_file` (8 achats en file, arrêt
demandé pendant le premier : 2 payés au plus, les autres refusés en 423).

### P8. Deux durcissements (faible, corrigés)

- `POST /api/restaurer` écrivait un fichier de clé chiffré par un mot de passe vide ou court :
  12 caractères exigés, comme partout ailleurs.
- `lien(url, texte)` dans la page posait n'importe quelle URL dans un lien : seules les URL `https://`
  le sont maintenant. Aucune URL non https n'y arrivait aujourd'hui ; c'est une ceinture.
  Test : `console::tests::page_sans_point_d_injection`.

## 4. Tromper l'affichage avant une confirmation (position e)

| Ce qui est affiché | D'où vient la valeur | Résultat |
|---|---|---|
| Adresse de dépôt (console) | Recalculée par la console à partir des clés et de l'état du coffre, puis signée (`coffre092::fiche`) ; jamais lue telle quelle | Tient |
| Adresse de dépôt (passerelle, `/v1/financement`, `/admin/financement`) | Fiche recalculée et signature du propriétaire vérifiée ; sinon l'adresse écrite par l'administrateur ; sinon aucune adresse. Jamais une valeur donnée par l'agent | Tient |
| Adresse de retour (tableau de bord, fermeture) | Valeur de l'état local, la même qui sert à calculer l'adresse du coffre : une valeur différente désignerait un autre coffre, vide | Tient |
| Destinataire d'un envoi | Contrôlé par le serveur (`/api/retour/controler`), montré en entier par groupes de quatre caractères, puis contrôlé de nouveau à l'envoi | Tient |
| Montants en devise | Cours extérieur | **P6** |
| Montants en requêtes | Tarif local ; indépendant du cours | Tient |
| Transaction d'un achat (journal, lien de preuve) | Reçu du vendeur | **P4** |
| Historique, soldes | Lus sur le nœud ; les pièces étrangères à la lignée sont comptées à part (revue du 29 nov., `outil-2026-11-29.md`) | Tient |
| Noms d'agents, messages d'erreur, textes traduits | Posés comme du texte (`textContent`), jamais comme du HTML | Tient |
| QR codes | Générés localement | Tient |

Restes notés : un nœud malveillant peut écrire ce qu'il veut dans un message d'erreur affiché tel quel
(texte seulement) ; le fil « En direct » lit `evenements.jsonl`, qu'un processus du même utilisateur
peut écrire (affichage seulement, aucune action n'en dépend) ; les adresses de l'historique sont
abrégées (8 premiers et 6 derniers caractères) : ne jamais recopier une adresse depuis l'historique.

## 5. Ce qui a été essayé et a tenu

**Page web malveillante (a).** Requêtes entre origines sans jeton ; jeton dans l'URL, un cookie ou
`Authorization` ; jetons presque justes ; origines voisines (`null`, autre port, https, sous-domaines
piégés) ; noms d'hôte de substitution (« DNS rebinding ») ; pré-vérification CORS ; affichage en
cadre ; lecture de réponses entre origines ; formulaire `text/plain` sans en-tête ; échange du ticket
par l'URL, par GET, depuis une autre origine ; rejeu du ticket. Il n'y a ni WebSocket ni attente
longue. Comparaisons de secrets en temps constant. Tout est refusé (tests existants
`page_malveillante_sans_prise_sur_la_console`, `r73_*`, `protections_de_la_console`). Seul P1 passait.

**Processus local (b).** Port déjà pris : la console refuse de démarrer et n'affiche aucun lien (lecture
du code, Linux). Fichiers de clé : créés neufs, en 0600 (liste d'accès privée sous Windows, non rejouée ici),
clés d'agent chiffrées par la clé du propriétaire ; `essai.json` en 0600 ; pas de fichier temporaire de
secret trouvé. Ticket lu dans la ligne de commande : usage unique, deux minutes, le propriétaire reprend la
main avec un nouveau lien (R73) ; depuis P2, un jeton volé ne sort plus de fonds d'un compte protégé.

**Agent ou vendeur malveillant (c).** Clés d'API : empreintes seulement, comparaison sans sortie
anticipée, clé d'agent refusée sur `/admin`, clé d'administration incapable de payer. URL : hôtes
déguisés, identifiants, redirections (jamais suivies), adresses internes y compris après résolution
du nom, réponse du vendeur bornée. Isolement entre agents (vendeurs, plafond, débit, idempotence).
Injection dans le journal : les lignes sont du JSON, un retour à la ligne ne crée pas de ligne ; les
paramètres d'URL ne sont pas journalisés ; les erreurs de transport ne citent pas l'URL. Traversée de
dossiers : les dossiers d'agents viennent de la configuration, les identifiants de la console sont
tirés au hasard, aucun chemin ne vient d'une requête. Arrêt d'urgence : vérifié avant tout traitement,
persistant ; hors P7, pas de contournement trouvé. Chaîne d'audit : ligne modifiée, supprimée ou
insérée détectée (test existant).

**Injection dans la page et fuites (d).** La page n'utilise ni `innerHTML`, ni `document.write`, ni
`eval` ; tout est posé par `textContent` (test `page_sans_point_d_injection`). Liens externes en
https avec `noopener`. Le jeton reste dans le `sessionStorage` de l'onglet. Journal de la console :
ni mot de passe, ni phrase, ni clé, ni valeur de secret (test existant
`chaine_complete_sans_fuite_de_cle_ni_de_secret`).

## 6. Constats faibles ou d'information

| Id | Gravité | Constat | Suite possible | État (30 nov.) |
|---|---|---|---|---|
| P9 | Faible | `console-journal.jsonl` est écrit dans le dossier courant avec les droits par défaut (lisible par les autres utilisateurs sous Linux) : adresses, montants, identifiants de mandat | Le créer en 0600, dans le dossier du compte | **Corrigé** |
| P10 | Information | Un POST sans en-tête `Origin` est accepté (clients non navigateurs) ; le jeton reste exigé | Exiger `Origin` pour `/api/session` | **Documenté** |
| P11 | Information | `localhost` est accepté comme hôte et origine, alors que la console n'écoute que sur 127.0.0.1 : un processus local à l'écoute sur `[::1]:8404` reçoit l'origine `http://localhost:8404`. Sans jeton il n'obtient rien | N'accepter que `127.0.0.1` | **Corrigé** |
| P12 | Information | La politique CSP autorise les scripts en ligne (`'unsafe-inline'`). Sans point d'injection aujourd'hui, c'est sans effet ; une future injection ne serait pas arrêtée | Script dans une ressource servie à part, ou CSP à empreinte | **Corrigé** (CSP à empreinte) |
| P13 | Faible | Sous Windows, le port d'écoute n'est pas réservé en exclusivité (`SO_EXCLUSIVEADDRUSE`) | À essayer sur Windows | **Vérifié** (30 nov., prise du port refusée) |
| P14 | Faible | `/v1/coffre` et `/v1/financement` interrogent le nœud à chaque appel, sans limite de débit : un agent ralentit les autres | Limite de débit sur les lectures | **Corrigé** |
| P15 | Information | Une clé d'idempotence déjà vue rejoue la réponse même si l'URL a changé (l'agent ne trompe que lui-même) | Lier la clé à l'URL | **Corrigé** (passerelle et routeur) |
| P16 | Faible, documenté | Supprimer `passerelle-arrets.json` fait oublier les arrêts au redémarrage ; le journal n'est pas scellé par une clé (réécriture complète possible, d'où la tête à recopier ailleurs) | Recalculer les arrêts depuis le journal au démarrage | **Corrigé** (arrêts) ; journal sans clé : **Documenté** |
| P17 | Faible | Le contenu et le motif renvoyés par le vendeur sont imprimés tels quels dans le terminal du routeur (caractères de contrôle) | Filtrer les caractères de contrôle à l'affichage | **Corrigé** |
| P18 | Faible | La bibliothèque HTTP ouvre un fil par connexion, sans plafond ; le sas ajoute un fil par corps en attente | Proxy devant la passerelle ; plafond de connexions | **Documenté** |
| P19 | Information | `evenements.jsonl` et `*-compte.json` (indicateurs d'affichage) sont modifiables par tout processus du même utilisateur | Hors modèle de menace | **Hors périmètre** (même utilisateur ; P22 retire à `*-compte.json` tout effet sur ce que le serveur exige) |
| P20 | Information | Le vendeur de démonstration (`x402.rs`) garde l'ancienne boucle (P1) | Démo seulement | **Corrigé** |
| P21 | Connu (R73) | Avec un jeton de session volé il reste possible de fermer un coffre (les fonds vont à l'adresse de retour), d'alimenter un coffre, de remplacer un secret d'agent, de renommer, de créer un mandat qui revient à la trésorerie | Mot de passe sur le remplacement d'un secret | **Corrigé** (30 nov.) |
| P22 | Faible (essai dans un navigateur, 30 nov.) | La page montrait le champ du code d'après `compte.double_auth` (`*-compte.json`), le serveur l'exige d'après le fichier de clé chiffré : en désaccord, la page cachait un champ exigé (connexion, « Envoyer », création de mandat, fenêtres d'identification) | Le serveur seul fait foi | **Corrigé** |

### Suite du 29-30 nov. 2026

Suite de tests : 250 avant, 260 après, 0 échec. Chaque correction a son test ; ceux de P9, P11, P15,
P16 et P22 ont été rejoués sur le code d'avant la correction : ils y échouent. Ceux de P12 (la CSP
d'avant contient `'unsafe-inline'`, refusé par le test), P14, P17 et P20 utilisent des éléments créés
par la correction.

- **P9.** Le journal va dans le dossier du compte (celui du fichier d'état par défaut), créé privé
  (`prive::creer` : 0600, liste d'accès privée sous Windows) ; un journal laissé ouvert par une version
  précédente est restreint à la ligne suivante ; `sobriete::borner` recrée privée la copie d'un journal
  privé. Les tests n'écrivent plus dans `cli/console-journal.jsonl`.
  Test `console::tests::p9_journal_de_la_console_prive_dans_le_dossier_du_compte`.
- **P10, documenté.** Exiger `Origin` n'apporte rien : un client non navigateur l'écrit à sa guise, et un
  navigateur l'envoie déjà sur tout POST entre origines, refusé (tests existants). Le ticket (usage
  unique, deux minutes) reste la protection de `/api/session`. Les scripts d'essai (`tests/*.py`) et les
  tests de la console échangent le ticket sans `Origin` : les casser n'aurait rien protégé.
- **P11.** Hôte et origine : `127.0.0.1:<port>` seulement, à la porte comme console ouverte. Le lien
  affiché a toujours été en 127.0.0.1 ; aucune documentation ne citait `localhost`.
  Test `console::tests::p11_localhost_ni_hote_ni_origine`.
- **P12.** `script-src 'sha256-…'` : empreinte du script unique de la page, calculée au démarrage (fins
  de ligne ramenées à LF, comme le fait l'analyseur HTML). Les styles en ligne restent permis. Vérifié
  dans Chrome sans interface : le script s'exécute avec la bonne empreinte, il est bloqué avec une
  fausse. Test `console::tests::p12_script_autorise_par_son_empreinte_seulement` (un seul script, aucun
  gestionnaire `on…=` dans le HTML).
- **P13, documenté puis vérifié** (`SECURITY.md`). Essai du 30 nov. sous Windows 11 : prise du port
  refusée, même par un administrateur avec `SO_REUSEADDR`. La correction demande du code Windows non sûr (créer la socket
  soi-même, puis la confier à la bibliothèque HTTP), non essayable ici. La console écoute sur une adresse
  précise (127.0.0.1) et, par défaut, Windows ne laisse pas un autre compte se lier à la même adresse et
  au même port.
- **P14.** 60 lectures par minute et par agent (`/v1/coffre` et `/v1/financement` ensemble), puis 429
  sans interroger le nœud ; le refus passe par le journal borné de P5.
  Test `passerelle::tests::p14_lectures_limitees_par_agent`.
- **P15.** La réponse gardée sous une clé n'est rejouée que pour le même achat (même URL, même
  plafond, quelle que soit la mise en forme du JSON) ; une autre requête sous la même clé reçoit 422,
  sans paiement. Passerelle et routeur. Tests `passerelle::tests::p15_cle_d_idempotence_liee_a_l_achat`,
  `routeur::tests::p15_cle_d_idempotence_liee_a_l_achat`.
- **P16.** Au démarrage, après la vérification de la chaîne, les lignes « arret » et « reprise » du
  journal sont rejouées ; les arrêts absents du fichier sont rétablis (message sur la sortie d'erreur)
  et le fichier est réécrit. En cas de désaccord, l'union est gardée : on arrête plutôt qu'on ne
  reprend. Le journal reste sans clé : documenté dans `GATEWAY.md`, `GATEWAY.fr.md`.
  Test `passerelle::tests::p16_arrets_retrouves_dans_le_journal`.
- **P17.** `x402::pour_terminal` : caractères de contrôle et de mise en forme invisibles (dont
  l'inversion du sens d'écriture) remplacés, 300 caractères au plus. Appliqué au contenu et au motif du
  vendeur, à l'URL demandée par l'agent (routeur et agent) et aux messages du vendeur de démonstration.
  Seul l'affichage change. Test `x402::vendeurs_malveillants::p17_texte_du_vendeur_neutralise_dans_le_terminal`.
- **P18, documenté** (`GATEWAY.md`, `GATEWAY.fr.md`, `entree.rs`). Plafonner les fils du sas ne change
  rien tant que la bibliothèque en ouvre un par connexion ; un proxy devant la passerelle est la bonne
  place. Console et routeur n'écoutent que sur la boucle locale.
- **P19, hors périmètre.** Un programme du même utilisateur peut déjà lire les fichiers du compte.
- **P20.** Le vendeur de démonstration passe par `entree::boucle`.
  Test `x402::vendeurs_malveillants::p20_vendeur_de_demo_non_fige_par_un_client_muet`.
- **P21.** Remplacer un secret existant demande le mot de passe (et le code si la double
  authentification est active) ; en ajouter un nouveau reste possible avec la session. La fenêtre des
  secrets montre les champs au remplacement. Test `console::tests::p21_remplacer_un_secret_exige_mot_de_passe_et_code`.
  Le reste de ce que permet le seul jeton est décrit dans `SECURITY.md`.
- **P22.** Le fichier de clé fait foi. À chaque mot de passe vérifié, le serveur lit si le code est
  exigé, s'en sert pour l'état que lit la page (`/api/tableau`, `/api/securite`) et remet
  `*-compte.json` d'accord ; à la connexion, l'indicateur est corrigé dès le mot de passe vérifié. Un
  refus pour code absent ou faux porte `code_requis: true` ; la page montre alors le champ du code
  (connexion, « Envoyer » avec retour au formulaire, création de mandat, fenêtres d'identification),
  avec un message traduit (fr, en, ja) quand le champ était caché, et garde le mot de passe saisi.
  Test `console::tests::p22_le_fichier_de_cle_fait_foi_pour_la_double_authentification`.

### Essai dans un navigateur (30 nov., Windows 11, programme de la CI au commit 0e36fe2)

Compte d'essai neuf, protégé par un mot de passe depuis la page, double authentification activée
depuis la page, connexion par le lien à usage unique.

- **P22.** Indicateur `double_auth` de `proprietaire-compte.json` mis à `false` à la main, fichier de
  clé avec la double authentification. La page de connexion ne montre que le mot de passe ; la
  connexion au mot de passe seul est refusée, le champ du code apparaît avec « Saisissez le code à 6
  chiffres… », le mot de passe reste saisi ; avec le code, la connexion passe et l'indicateur est remis
  à `true` dans le fichier.
- **P21.** Ajouter une clé à l'agent principal : accepté sans mot de passe, la fenêtre ne montre pas
  les champs d'identification. « Modifier » : titre « Remplacer la clé », texte, champs du mot de passe
  et du code affichés. Sans mot de passe : refus « mot de passe incorrect ». Mot de passe sans code :
  refus, curseur sur le champ du code. Mot de passe et code : remplacement accepté. Le journal porte
  les trois refus et les deux enregistrements, sans aucune valeur de clé.
- **P9.** Le journal est écrit dans le dossier du compte (`compte-essai/console-journal.jsonl`).
- Remarques d'ergonomie, non bloquantes : les champs du mot de passe et du code de la fenêtre des
  secrets n'ont pas de texte d'exemple ; après un refus, la clé saisie est effacée (voulu) et doit
  être retapée.

## 7. Ce qui reste

1. **P1b : corrigé le jour même** (copie corrigée `cli/vendor/tiny_http`). Reste à surveiller : retirer la copie
   quand une version officielle corrige le défaut.
2. **P6.** Seconde source de cours indépendante, ou afficher le montant du réseau à côté de la
   devise dans le récapitulatif d'envoi (aujourd'hui exclu par choix produit).
3. **P2, ergonomie.** Vérifier à l'écran le parcours de création d'un mandat à adresse de retour
   extérieure sur un compte protégé (P21 et P22 essayés dans un navigateur le 30 nov., voir section 6).
4. **Windows.** Réservation du port vérifiée (P13, point 5) ; droits des fichiers non rejoués.
5. Section 6 : traitée le 30 nov., P21 compris. P13 essayé sous Windows 11 : une seconde écoute sur le
   port de la console (`SO_REUSEADDR`, PowerShell administrateur) est refusée par le système (WSAEACCES).
6. Le test P2 n'a pas d'échec net sur l'état de départ (il y attend le réseau) : le rejouer avec un
   nœud joignable si une preuve par l'échec est voulue.
7. `tests/__pycache__/` apparaît après la suite de tests (non suivi par git, non créé par cette revue
   à la main).
