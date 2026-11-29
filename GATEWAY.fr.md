# Passerelle Plafond

*[English](GATEWAY.md) · Français*

Un seul point de passage où tous les agents IA d'une organisation paient leurs API, chacun depuis son propre
coffre à covenant, derrière une adresse que l'équipe de sécurité surveille et peut arrêter.

La passerelle repose sur une règle : **une passerelle piratée ne doit pas coûter plus que ce que les coffres
permettent déjà.**

## Ce qu'elle garantit

| | |
|---|---|
| **Jamais la clé d'un propriétaire** | La passerelle ne charge que la clé de chaque agent et la clé *publique* de son propriétaire. Elle refuse de démarrer si une clé de propriétaire est présente dans son environnement. Si elle est piratée, la perte reste dans la limite du covenant de chaque coffre (`C × t / R`), et les fonds ne peuvent toujours revenir qu'à l'adresse de retour de chaque coffre. |
| **Aucune clé d'API stockée** | Le fichier de configuration ne garde que l'empreinte SHA-256 des clés. Une copie volée du fichier ne permet pas d'appeler la passerelle. Les clés sont comparées en temps constant. |
| **Arrêt d'urgence** | Une clé d'administration distincte arrête un agent ou tous, immédiatement. Une demande d'arrêt passe avant les requêtes d'agents déjà en attente : elle n'attend que l'achat en cours. L'arrêt est écrit sur le disque et survit à un redémarrage ; il est aussi relu dans le journal d'audit au démarrage : supprimer le fichier des arrêts ne le lève pas. (C'est un arrêt local : la passerelle refuse de payer. Le gel d'un coffre sur la chaîne reste l'affaire de son propriétaire.) |
| **Journal d'audit chaîné** | Chaque ligne porte l'empreinte SHA-256 de la précédente. Une ligne modifiée, supprimée ou insérée casse la chaîne : la passerelle refuse de démarrer et `passerelle-verifier` désigne la ligne. La tête de chaîne est exposée pour être recopiée dans un SIEM : c'est ce qui empêche de réécrire tout le journal d'un coup. |
| **Rien payé sans trace** | La demande est journalisée *avant* le paiement. Si le journal ne peut pas être écrit, le paiement est refusé. Les paramètres d'URL ne sont jamais journalisés (ils peuvent contenir des secrets). |
| **Tout refusé par défaut** | Clé inconnue, agent arrêté, vendeur hors de la liste de l'agent, http, adresse interne ou de métadonnées cloud, URL ambiguë : refusés avant tout appel réseau. Hors démo, chaque agent doit avoir une liste de vendeurs explicite. |
| **Clés d'agent privées** | La passerelle refuse de démarrer si le fichier de clé d'un agent est lisible par d'autres comptes de la machine. |
| **Agents isolés** | Chaque agent a son coffre, sa liste de vendeurs, son plafond par requête, sa limite de débit et son cache d'idempotence. Un agent ne peut ni payer depuis le coffre d'un autre, ni rejouer ses réponses. |

Les requêtes sont traitées une par une : deux achats ne lisent jamais le même état de coffre en même temps. Le corps des requêtes (64 Kio au plus) est lu et les réponses sont écrites hors de cette boucle : un client lent ou muet, même sans clé, ne retient ni les autres agents ni l'arrêt d'urgence. Les refus sont journalisés au plus 30 fois par minute et par agent ; au-delà ils sont comptés, et le total est écrit avec la ligne suivante. `GET /v1/coffre` et `GET /v1/financement` interrogent le nœud : 60 par minute et par agent, puis `429`, pour qu'un agent ne ralentisse pas les achats des autres.

## Installation

1. Installer chaque agent sur la machine de la passerelle avec le kit remis par la console du propriétaire :
   `vault-cli agent-installer kit.json` (un dossier par agent).
2. Créer une clé par agent et une clé d'administration. Chaque clé s'affiche une seule fois ; seule son
   empreinte va dans la configuration :
   ```bash
   vault-cli passerelle-cle
   ```
3. Écrire la configuration (`passerelle.json`), voir l'exemple dans [GATEWAY.md](GATEWAY.md#setup).
4. La lancer, derrière votre proxy TLS :
   ```bash
   vault-cli passerelle passerelle.json
   ```

## API

Les agents utilisent la même API que le routeur à un seul agent : le SDK Python (`sdk/python`) fonctionne sans
changement. Points d'entrée : `GET /v1/coffre`, `POST /v1/fetch`, et pour l'administration `GET /admin/etat`,
`POST /admin/arret`, `POST /admin/reprise`. Une clé d'agent n'atteint pas `/admin`, et la clé d'administration
ne peut pas payer. Avec l'en-tête `Idempotency-Key`, une même clé ne paie jamais deux fois, et sa réponse n'est rejouée que
pour le même achat (même URL, même plafond) ; réutilisée pour un autre achat, elle reçoit `422` et rien n'est payé.

## Demande de financement

Ajoutez à un agent `"recharge": { "requetes_cible": 1000, "seuil_requetes": 200, "devise": "eur" }` (et, si
vous voulez, un modèle `"lien_achat"` à la racine, en https, avec `{adresse}`, `{montant}`, `{devise}`).
`GET /admin/financement` donne alors, pour chaque agent, le nombre de requêtes restantes, le montant à envoyer
dans la devise du client et l'adresse de dépôt ; `GET /v1/financement` donne la même fiche à l'agent lui-même.

L'adresse de dépôt ne vient jamais de l'agent. Pour un coffre à lignée, c'est celle de la fiche de dépôt signée
par la clé du propriétaire, que la passerelle recalcule et vérifie ; si elle n'est pas vérifiable, aucune adresse
n'est donnée. Plafond ne détient pas les fonds : l'achat et la revente se font sur une plateforme régulée, au nom
du client (Finst en lien principal, Kraken en secours). Il n'y a pas d'espace d'échange entre utilisateurs. Si un
lien devenait rémunéré, la mention « partenariat rémunéré » s'afficherait à côté.

## Vérifier le journal d'audit

```bash
vault-cli passerelle-verifier passerelle-journal.jsonl
```

## Limites actuelles

- Réseau de test (testnet-10) uniquement, comme le reste de Plafond. Pas audité.
- Les vendeurs doivent parler le profil x402 de Plafond (`covenant-budget`). Payer les vendeurs publics
  `exact` passe aujourd'hui par le relais kaspa-x402, pas encore par la passerelle elle-même.
- La passerelle garde les clés des agents en mémoire. La lancer sur une machine dédiée, derrière TLS, avec des
  dossiers d'agents lisibles par son seul utilisateur, fait partie du déploiement.
- La bibliothèque HTTP ouvre un fil par connexion, sans plafond. Placez la passerelle derrière un proxy qui limite
  les connexions et met les corps de requête en tampon (réglage par défaut de la plupart).
- Le journal d'audit est chaîné mais pas scellé par une clé : qui peut écrire tout le fichier peut tout réécrire.
  Recopiez la tête de chaîne ailleurs (SIEM) et comparez.
