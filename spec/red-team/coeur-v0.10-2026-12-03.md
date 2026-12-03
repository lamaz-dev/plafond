# Cœur v0.10 (destinataire imposé) : note Red Team du 3 décembre 2026

Objet : `contracts/coeur.sil` (cœur v0.10, 660 octets) et ce que l'outil construit, accepte et
atteste autour de lui (`cli/src/coffre.rs`, `coffre092.rs`, `lignee.rs`, `coeur.rs`,
`attestation.rs`). La v0.10 ajoute une seule chose à la v0.9.2 : un paramètre
`destinataireSpkHash` ; s'il n'est pas nul, `pay` exige
`blake2b(tx.outputs[0].scriptPubKey) == destinataireSpkHash`. Nul : `pay` de la v0.9.2.

Méthode : objectif hostile, pas relecture. Un défaut = d'abord un test qui échoue, puis la
correction, puis la suite verte. Banc local uniquement : vrai moteur de script (`kaspa-txscript`
2.2.0 figé par `Cargo.lock`), lignées validées par la fonction du nœud, compilateur SilverScript
figé (`7eb04634`). Aucune transaction n'a été envoyée sur un réseau. `contracts/archive/*` et
`contracts/coeur.sil` n'ont pas été modifiés.

Documents liés : `spec/coeur-v0.10-bytecode.md` (bytecode comparé octet par octet),
`spec/red-team/coeur-v0.9.2-2026-11-28.md` (note précédente), `spec/borne-de-perte-v0.9.md` (preuve).

## Résumé

**Le contrat tient.** Aucune des attaques n'a fait payer à la clé de l'agent un autre script que le
destinataire imposé, ni dépasser le plafond ou le rythme, ni sortir de l'argent par `ownerControl`,
`absorb` ou le sas d'une façon que la v0.9.2 refusait, ni rendre le coffre inutilisable. Le source
du contrat n'a pas été touché.

**L'outil avait neuf défauts** (T1 à T6, T9, T10 et le texte de l'attestation), tous dans la façon de créer, relire ou décrire un coffre à
destinataire imposé ; aucun ne permettait de sortir de l'argent d'un coffre existant. Tous sont
corrigés, chacun avec son test. Les plus sérieux : trois chemins créaient ou relisaient **un coffre
libre à la place du coffre bridé demandé, sans le dire** (T3, T4, T6).

**Deux limites restent ouvertes, par construction, et sont documentées** : D1 (la dépense de
l'agent peut partir en frais plutôt qu'au destinataire, dans le plafond) et F2 (la pièce payée peut
porter une lignée neuve), cette dernière héritée de la v0.9.2.

| Réf. | Sujet | Verdict | Gravité |
|---|---|---|---|
| C1–C8 | Attaques sur le contrat (§1) | **tient** | — |
| D1 | La dépense peut partir en frais, pas au destinataire | **limite ouverte**, documentée et figée | faible |
| F2 | Pièce du destinataire marquée d'une lignée neuve | **limite héritée**, reclassée | faible (intégration) |
| S1 | « Deux sorties » dans `pay` devient une règle porteuse | constaté, couvert par un sabotage | information |
| T1 | L'outil construisait un paiement vers un autre bénéficiaire | **corrigé** | faible |
| T2 | L'outil acceptait le sas d'un autre coffre | **corrigé** | faible |
| T3 | Destinataire illisible dans le fichier d'état : repli silencieux sur « coffre libre » | **corrigé** | moyenne |
| T4 | `PLAFOND_COEUR=v0.7` avec un destinataire : coffre libre créé sans le dire | **corrigé** | moyenne |
| T5 | Adresse du destinataire acceptée sous une forme non exacte dans une fiche | **corrigé** | moyenne |
| T6 | `deployer <retour> <destinataire>` sans drapeau : coffre libre créé sans le dire | **corrigé** | moyenne |
| T7 | Mélange de réseaux (préfixe de l'adresse) | **tient** | — |
| T8 | Empreinte nulle obtenue par l'outil | **tient** | — |
| T9 | « Destinataire imposé » annoncé pour un coffre sans lignée (v0.7, v0.6) | **corrigé** | moyenne |
| T10 | Destinataire = adresse de la clé de l'agent | **corrigé** | faible |
| T11 | Destinataire retiré, changé ou ajouté dans le fichier d'état | **tient** | — |
| T12 | Méthode de preuve d'une attestation et version de la fiche | **tient** | — |
| D1 (texte) | L'attestation disait « seul bénéficiaire possible » | **corrigé** | faible |

Chiffres du banc : 21 transactions légitimes et 105 attaques nommées de la v0.9.2 rejouées sur la
v0.10 (libre et à destinataire imposé) ; 12 détournements et 10 contournements propres à la v0.10 ;
41 sabotages hérités rejoués sur trois cœurs ; 15 sabotages de la règle du destinataire ; un
différentiel aléatoire v0.9.2 / v0.10 (400 tirages par défaut) ; le fuzzing du coffre entier rejoué
en v0.10.

## 1. Le contrat : ce qui a été attaqué, et ce qui tient

Tous les tests de cette section sont dans `cli/src/lignee_v010_tests.rs` (module
`lignee::tests::v010`), sauf mention.

### C1. Faire payer un autre script que le destinataire : tient

`v010_tout_le_banc_de_la_v092_rejoue`. Douze paiements permis en montant et en temps, vers : un
autre tiers ; l'adresse de l'agent ; celle du propriétaire ; l'adresse de retour ; un autre coffre ;
le sas du coffre ; **la clé du destinataire sous forme ECDSA** ; **le script du destinataire
enveloppé dans une adresse script (P2SH)** ; **le même script sous une autre version de script** ;
le script allongé d'un octet ; tronqué d'un octet ; un script vide. Tous refusés par le coffre à
destinataire imposé. Témoin : chacun passe sur un coffre libre (v0.9.2 et v0.10), donc seule la
règle du destinataire le refuse.

`v010_formes_de_destinataire` : le destinataire est un script quelconque (clé Schnorr, clé ECDSA,
adresse script, sas d'un autre coffre). Pour chaque forme, elle seule est payée ; les autres formes
de la même clé ne le sont pas. Une empreinte calculée **sans la version du script** ne désigne
personne : l'empreinte de l'outil (`sequestre::spk_hash`) est bien celle que le script calcule
(version sur 2 octets, puis le script).

### C2. Contourner la règle par la forme de la transaction : tient

Même test, dix contournements, refusés par les trois cœurs : le destinataire reçoit une miette et
une troisième sortie part chez un tiers ; sorties inversées ; destinataire seul, sans reste au
coffre ; pièce d'un tiers ajoutée en entrée ; l'agent signe un gel vers le destinataire ; la clé du
propriétaire gèle vers le destinataire ; retrait partiel vers le destinataire ; regonflement sans
clé dont la pièce part chez le destinataire ; dépôt du sas renvoyé au destinataire ; dépôt du sas
versé au destinataire.

Le destinataire n'est donc une destination que pour `pay`. `ownerControl`, `absorb` et le sas ne
gagnent aucune sortie : le bytecode de ces deux entrées est celui de la v0.9.2 octet pour octet
(`v010_bytecode_v092_plus_un_bloc`).

### C3. Dépasser le plafond ou le rythme : tient

`v010_differentiel_avec_la_v092` (propriété aléatoire : montant, frais, verrou, script payé,
signataire, forme des sorties, lignée) : le cœur v0.10 libre rend **le même verdict** que la
v0.9.2 ; le cœur à destinataire imposé accepte **si et seulement si** la v0.9.2 accepte ET que la
sortie 0 porte exactement le script du destinataire. La v0.10 n'accepte donc rien que la v0.9.2
refuse. `v010_differentiel_les_trois_cas_existent` vérifie que la propriété n'est pas vide.

`coffre_entier_v010_sous_la_borne` (`lignee::tests`) : le fuzzing du coffre entier de la v0.9.2
(paiements, versements, poussières, scissions, retraits, gels, clé volée) rejoué sur un coffre à
destinataire imposé ; mêmes bornes, mêmes comptes au sompi ; avant chaque paiement permis, le même
paiement vers un autre bénéficiaire est refusé.

### C4. Sentinelle « libre » (empreinte nulle) : tient

Un coffre v0.10 compilé avec 32 octets nuls se comporte comme la v0.9.2 (C3). On ne peut pas
obtenir « libre » par une adresse : il faudrait une préimage de zéro pour blake2b. La sentinelle
est une constante de 32 octets nuls, pas une chaîne vide (`spec/coeur-v0.10-bytecode.md`, §3, 5).
Sabotée (`0x01…`), elle rend le coffre libre incapable de payer : détecté.

### C5. Destinataire = adresse de retour : tient

`v010_destinataire_egal_a_l_adresse_de_retour`. Le réseau accepte un tel coffre (l'outil refuse
d'en créer). Rien de plus ne sort : l'agent paie l'adresse de retour, elle seule, au plafond et au
rythme ; il ne gèle pas ; le propriétaire gèle comme avant. Aucune règle n'en neutralise une autre.
Le coffre ne peut pas être son propre destinataire (point fixe de blake2b, et sortie 0 ≠ coffre).

### C6. Le sas : tient

`v010_sas_lie_au_script_du_coffre`. Le sas contient l'empreinte du script du coffre, donc son
destinataire. Sur le moteur : un dépôt fait au sas du coffre libre des mêmes clés ne se verse pas
dans le coffre à destinataire imposé, ni l'inverse, ni avec le coffre v0.9.2. Les 105 attaques de
la v0.9.2 (dont celles du sas) sont refusées avec un sas lié au script v0.10.

### C7. Rendre le coffre inutilisable : tient

- Règles héritées : les mêmes sabotages donnent les mêmes résultats (S1 ci-dessous).
- Budget de calcul : `v010_budget_de_calcul_selon_le_destinataire`. `pay` coûte 11 unités en v0.10
  comme en v0.9.2, pour chaque forme de destinataire et aux plus grands réglages permis ; le budget
  déclaré par l'outil est 12. **Marge : une unité**, comme en v0.9.2.
- Masse et frais : `v010_transactions_de_l_outil`. Genèse, paiement, versement sans clé, gel,
  retrait partiel, fermeture, retour d'un dépôt : acceptés par le moteur avec le script v0.10,
  standard, dans les frais de la v0.9.2 ; le plus petit paiement est toujours celui de `masse.rs`.
- Un destinataire qui perd sa clé, ou une empreinte que personne ne peut satisfaire : l'agent ne
  peut plus payer, le propriétaire reprend tout par `ownerControl`. Ce n'est pas un blocage.

### C8. Le compilateur : tient

`v010_bytecode_v092_plus_un_bloc` et `spec/coeur-v0.10-bytecode.md` : `pay`(v0.10) = `pay`(v0.9.2)
+ un bloc de 109 octets + un `OpDrop` ; le reste identique octet pour octet. Les essais du
compilateur (`tests/coeur_tests.rs`, `tests/sas_tests.rs`, 14 + 6) passent dans une copie du
compilateur figé.

### S1. Sabotages (livrable 1)

`lignee::tests::chaque_regle_sabotee_est_detectee`.

- Les 41 sabotages de la v0.9.2 sont rejoués **trois fois** : cœur v0.9.2 (couverture d'origine,
  inchangée), cœur v0.10 libre, cœur v0.10 à destinataire imposé. Chaque règle héritée est présente
  une seule fois dans le source v0.10 et toujours porteuse (ou toujours non porteuse).
- 15 sabotages de la règle du destinataire. Un sabotage se voit de deux façons, vérifiées
  exactement : une attaque nommée passe, ou une transaction légitime ne passe plus.

| Sabotage | Coffre | Ce qu'on voit |
|---|---|---|
| règle retirée | imposé | paiement vers un autre tiers accepté |
| mauvais indice (`outputs[1]`) | imposé | plus aucun paiement |
| mauvaise empreinte (`retourSpkHash`) | imposé | paiement refusé ET paiement vers l'adresse de retour accepté |
| mauvaise fonction (`sha256`) | imposé | plus aucun paiement |
| empreinte d'autre chose (`moi`) | imposé | plus aucun paiement |
| comparaison inversée (`!=`) | imposé | paiement refusé ET autre tiers accepté |
| affaiblie (seulement les gros paiements) | imposé | autre tiers accepté |
| condition inversée (`== libre`) | imposé / libre | autre tiers accepté / plus aucun paiement |
| condition toujours vraie | imposé / libre | rien / plus aucun paiement |
| sentinelle changée (`0x01…`) | libre / imposé | plus aucun paiement / rien |
| « deux sorties » retirée de `pay` | imposé | miette au destinataire, troisième sortie chez un tiers |
| « sortie 0 ≠ coffre » retirée | imposé | rien (non porteuse, comme en v0.9.2) |

**Constat S1.** La règle « deux sorties » de `pay` était annoncée en v0.9.2 comme une règle
d'attribution (un seul bénéficiaire, pour le moteur de risque), non porteuse de la borne. **En
v0.10 elle porte la garantie du destinataire** : sans elle, le destinataire reçoit une miette et le
reste part ailleurs. Le commentaire du source (`contracts/coeur.sil`, « Deux sorties : un seul
bénéficiaire… ») reste exact mais ne le dit pas ; à préciser à la prochaine révision du contrat
(le source n'a pas été modifié pendant cette session).

## 2. Limites ouvertes du contrat

### D1. « L'agent ne peut payer que le destinataire » ne veut pas dire « tout ce que l'agent dépense arrive au destinataire »

`v010_limite_d1_la_depense_peut_partir_en_frais`. Le contrat fixe le script de la sortie 0, pas sa
valeur ; `spent` compte le paiement et les frais. Une clé d'agent volée peut donner 1 sompi au
destinataire et laisser `C − 1` aux mineurs, à chaque période. Ce n'est ni un vol vers une adresse
choisie (sauf collusion avec un mineur, comme pour toute transaction à frais élevés), ni un
dépassement : la borne de perte est inchangée et c'était déjà vrai en v0.9.2. Le plafond et le
rythme bornent cette fuite (deux refus dans le même test). L'outil, lui, ne construit que des frais
fixes.

L'en-tête de `contracts/coeur.sil` dit qu'une clé d'agent volée « ne peut plus envoyer le budget
ailleurs ; elle ne peut que payer ce destinataire » : c'est vrai des SORTIES, pas des frais. Un voleur
qui mine lui-même le bloc récupère ces frais ; sinon il ne fait que les brûler. À préciser dans
l'en-tête à la prochaine révision (le source n'a pas été modifié : son empreinte est publiée).

Gravité : faible. Pas de correction dans le contrat (il faudrait borner les frais dans `pay`, donc
modifier l'entrée la plus relue). **Corrigé dans le texte** : l'attestation disait « seul
bénéficiaire possible de l'agent » ; elle dit maintenant « seule adresse que l'agent peut payer ;
les frais de chaque paiement vont aux mineurs, dans le plafond »
(`attestation::tests::texte_destinataire_impose_et_frais`).

### F2. La pièce payée au destinataire peut naître marquée d'une lignée neuve (héritée)

`v010_limite_f2_piece_du_destinataire_marquee`. Inchangé depuis la v0.9.2, mais le contexte
change : le bénéficiaire n'est plus choisi par l'agent, c'est un tiers fixé à la création, qui peut
recevoir d'une clé d'agent volée des pièces que son portefeuille n'affiche peut-être pas. L'argent
reste à son script, dépensable par lui ; la pièce ne peut pas entrer dans la lignée du coffre
(refus vérifié). Gravité : faible, risque d'intégration. À dire au destinataire.

## 3. L'outil : défauts trouvés et corrigés

Chaque test ci-dessous a échoué avant sa correction.

**T1 (faible). L'outil construisait un paiement que le réseau refuse.** `lignee::build_pay` ne
connaissait pas le destinataire : un paiement vers un autre bénéficiaire était construit et signé,
puis refusé par le réseau. Il est refusé à la construction, comme un montant au-delà de la
capacité. Test : `v010_transactions_de_l_outil`.

**T2 (faible). Le sas d'un autre coffre était accepté.** `Sas::verifier` ne comparait pas le sas au
script du coffre : le sas du coffre libre des mêmes clés passait pour celui du coffre à destinataire
imposé, et `build_recharger` construisait un versement que le réseau refuse. Le sas est maintenant
lié au script, à l'adresse de retour et au propriétaire. Tests :
`coffre092::tests::sas_lie_au_coffre_avec_son_destinataire`, `v010_transactions_de_l_outil`.

**T3 (moyenne). Destinataire illisible : repli silencieux sur « coffre libre ».**
`coffre::coeur_de` lisait le destinataire avec `.ok().flatten()` : une adresse vide, abîmée ou d'un
autre réseau dans le fichier d'état donnait un coffre **libre**, donc un autre script et une autre
adresse, sans contrôle local du bénéficiaire et sans message. C'est maintenant une erreur, propagée
à tous les appelants (paiement, rechargement, gel, fiche, console, campagne). Test :
`coffre::tests::destinataire_illisible_ou_incoherent_jamais_libre`.

**T4 (moyenne). `PLAFOND_COEUR=v0.7` et un destinataire : coffre libre créé sans le dire.** Le cœur
v0.7 ne sait pas imposer un destinataire ; la création l'ignorait. Refusé. Test :
`coffre::tests::destinataire_demande_jamais_ignore_a_la_creation`.

**T5 (moyenne). Adresse du destinataire non exacte dans une fiche.** La signature du propriétaire
couvre l'adresse du coffre, qui ne dépend du destinataire que par son empreinte ; le champ lisible
était accepté avec des espaces, des sauts de ligne ou une autre casse autour d'une adresse valide,
puis affiché tel quel dans le verdict d'une attestation (par exemple suivi d'une fausse ligne
« CONFORME »). Seule la forme exacte, celle que l'outil écrit, est acceptée dans une fiche, une
attestation ou un fichier d'état. Test :
`coffre092::tests::fiche_destinataire_sous_sa_forme_exacte`.

**T6 (moyenne). `deployer <retour> <destinataire>` sans le drapeau : coffre libre.** La seconde
adresse était ignorée. Tout argument en trop, tout drapeau inconnu, un drapeau sans adresse ou donné
deux fois est refusé. Test : `coffre::tests::deployer_refuse_les_arguments_en_trop`.

**T9 (moyenne). « Destinataire imposé » annoncé pour un script qui ne l'impose pas.** Un fichier
d'état sans lignée (cœur v0.7 ou v0.6) portant un champ `destinataire` faisait afficher
« destinataire imposé par le réseau » et refuser localement des paiements que le réseau accepte,
alors que le script paie qui l'agent veut. Erreur. La ligne d'état du coffre affiche la version
d'après le script recalculé. Test : le même que T3.

**T10 (faible). Destinataire tenu par la clé de l'agent.** Rien n'empêchait de créer un coffre dont
le destinataire imposé est une adresse de la clé de l'agent (Schnorr, ou ECDSA des deux parités) :
qui vole cette clé se paie lui-même, et la fiche annonce pourtant un destinataire imposé. Refusé à
la création, comme l'adresse de retour. Le réseau, lui, accepte un tel coffre et un tiers peut en
présenter la fiche : le texte de vérification d'une attestation le signale (« ATTENTION : ce
destinataire est une adresse de la clé de l'agent », et de même pour l'adresse de retour). Tests :
`coffre::tests::destinataire_tenu_par_l_agent_refuse_a_la_creation`,
`attestation::tests::texte_destinataire_tenu_par_l_agent_signale`.

## 4. L'outil : ce qui tient

- **T7, mélange de réseaux.** Le script ne contient pas le préfixe : la même clé donne le même
  script sur tous les réseaux. L'outil n'accepte qu'une adresse du réseau de test, à la création,
  dans `payer --vers`, dans une fiche et dans le fichier d'état (tests de T3 et
  `coffre092::tests::fiche_a_destinataire_impose`).
- **T8, empreinte nulle.** `Coeur::artifact_v010(Some(zéros))` est refusé ; un coffre libre se
  compile en v0.9.2 (`v010_transactions_de_l_outil`).
- **T11, fichier d'état modifié.** Le destinataire fait partie du script, donc de la lignée :
  retiré, changé ou ajouté dans le fichier d'état, la lignée recalculée n'est plus celle de la
  création et l'outil ne publie ni fiche ni adresse de dépôt
  (`coffre092::tests::etat_au_destinataire_retire_change_ou_ajoute_refuse`).
- **T12, attestation.** La méthode de preuve suit la version de la fiche ; une fiche v0.9.2 avec un
  destinataire, ou v0.10 sans, est refusée ; un autre destinataire que celui du script change
  l'adresse et la fiche est refusée (`attestation::tests::methode_de_preuve_liee_a_la_version_de_la_fiche`,
  `coffre092::tests::fiche_a_destinataire_impose`).
- **Fiche dont le destinataire est l'adresse de retour** : cohérente pour le réseau, vérifiée comme
  les autres, signalée dans le texte (T10)
  (`coffre092::tests::fiche_destinataire_egal_a_l_adresse_de_retour`).

## 5. Ce qui n'a pas pu être testé

- **Le réseau réel.** Tout est local. Les règles de consensus hors script ne sont pas exécutées par
  le banc : une sortie de valeur nulle vers le destinataire satisfait le script (D1), le réseau la
  refuse. La masse de stockage (KIP-9) est calculée par `masse.rs`, pas par un nœud.
- **Les chemins de l'outil qui parlent à un nœud** (`creer`, `payer`, `ajouter`, `fermer`, la
  console, le serveur MCP, la passerelle) : seules leurs parties pures sont testées (choix de la
  version, arguments, lecture du fichier d'état, construction et vérification des transactions).
  L'enchaînement complet avec un coffre v0.10 n'a pas été rejoué ici.
- **Un destinataire qui est lui-même un contrat** autre que le sas (adresse script quelconque) :
  seule l'égalité du script est testée, pas ce que ce contrat fait de l'argent.
- **Les portefeuilles et plateformes du destinataire** face à une pièce marquée d'une lignée (F2).
- **Une autre version du moteur de script ou du compilateur** que celles figées par le dépôt.
- **La preuve machine** (`spec/preuve-machine-v0.9.2.md`, Z3) n'a pas été rejouée pour la v0.10.
  Argument : les octets des règles qu'elle modélise sont ceux de la v0.9.2 et la règle ajoutée ne
  fait que refuser. C'est un argument, pas une exécution.
- **Le différentiel aléatoire** ne tire que des transactions `pay` à une entrée ; `ownerControl` et
  `absorb` sont couverts par le banc nommé, le fuzzing du coffre entier et l'identité du bytecode.
- **La marge du budget de calcul** de `pay` (11 sur 12) est mesurée sur ce moteur ; si le barème
  change sur le réseau, elle est à remesurer.

## 6. À décider par le propriétaire du projet

1. D1 : accepter la limite (recommandé, comme en v0.9.2), ou borner les frais dans `pay` à la
   prochaine version du contrat. Dans les deux cas, corriger la phrase de l'en-tête du source.
2. S1 : préciser dans le source que « deux sorties » porte la garantie du destinataire.
3. F2 : prévenir le destinataire, ou interdire une lignée sur la sortie 0 à la prochaine version.
