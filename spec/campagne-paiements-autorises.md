# Allowed-payment campaign on Kaspa testnet-10 / Campagne de paiements autorisés

*English first · [Français plus bas](#français)*

**What this is.** The counterpart of the [overspend campaign](campagne-tentatives.md): automated
payments made **by Plafond itself** from its own allowed-payment vault, on Kaspa's test network
(testnet-10, test coins with no value). The overspend campaign shows that the network refuses what
breaks the rules; this one shows that it lets through what respects them. Every line of the log is
labelled `"etiquette": "paiement autorisé automatisé par Plafond"`. This is a demonstration on a test
network, not an audit.

**What one payment is.** A real transaction, signed with the vault's agent key, that respects every
rule of the contract: 0.25 test KAS plus 0 to 9,999 sompi (so that every transaction differs), network
fees of 0.015 test KAS counted inside the budget, below the maximum per payment (0.5), sent only once the vault coin has aged exactly the wait that this amount requires, to the test
vendor address. The rest stays in the vault, in its KIP-20 lineage. When the vault runs low, the test
vendor sends what it received back to the vault's deposit address, and the deposit is poured into the
vault without any key (the same path any payer uses): only network fees are spent.

**What is counted.** A payment is counted (`"issue": "inscrit-sur-la-chaine"`) only once the node has
accepted it **and** the vault's new coin created by that transaction is read back confirmed. Anything
else (node unreachable, accepted but not seen in a block in time) is logged and not counted. An allowed
payment refused by the vault script would be logged as `ALERTE-REFUSEE` and stop the campaign.

**How to check.** Unlike a refusal, an accepted payment is recorded on the blockchain: each `txid` in
the log can be looked up on any testnet-10 node (or explorer, when one indexes testnet-10). The full
signed transactions are kept in `transactions-*.jsonl.gz`.

**Pace.** The vault allows at most 0.5 test KAS per payment and 100 per hour: the campaign cannot go
faster than that budget, which is the point. In practice one payment every 10 seconds or so.

**Where.** Workflow `.github/workflows/campagne-permis.yml`; tool `cli/src/campagne_permis.rs`; log on
branch `testnet-journal`, folder `testnet/campagne-permis/`.

## Français

**De quoi il s'agit.** Le pendant de la [campagne de tentatives de dépassement](campagne-tentatives.md) :
des paiements automatisés **par Plafond lui-même** depuis son propre coffre, sur le réseau de test de
Kaspa (testnet-10, pièces de test sans valeur). La campagne de tentatives montre que le réseau refuse
ce qui enfreint les règles ; celle-ci montre qu'il laisse passer ce qui les respecte. Chaque ligne du
journal porte `"etiquette": "paiement autorisé automatisé par Plafond"`. Démonstration sur un réseau de
test, pas un audit.

**Un paiement.** Une vraie transaction, signée par la clé de l'agent, qui respecte toutes les règles du
contrat : 0,25 KAS de test plus 0 à 9 999 sompi (pour que chaque transaction diffère), frais de 0,015
comptés dans le budget, sous le maximum par paiement (0,5), envoyée seulement quand
la pièce du coffre a l'âge exact que ce montant exige, vers l'adresse de test du vendeur. Le reste reste
au coffre, dans sa lignée KIP-20. Quand le coffre baisse, le vendeur de test renvoie ce qu'il a reçu à
l'adresse de dépôt du coffre, et le dépôt est versé dans le coffre sans aucune clé (le chemin de tout
payeur) : seuls les frais du réseau sont dépensés.

**Ce qui est compté.** Un paiement n'est compté (`"issue": "inscrit-sur-la-chaine"`) que lorsque le
nœud l'a accepté **et** que la nouvelle pièce du coffre créée par cette transaction est relue confirmée.
Toute autre issue est notée, non comptée. Un paiement autorisé refusé par le script du coffre serait
noté `ALERTE-REFUSEE` et arrêterait la campagne.

**Vérifier.** Contrairement à un refus, un paiement accepté est inscrit sur la chaîne : chaque `txid`
du journal se retrouve sur n'importe quel nœud testnet-10. Les transactions signées complètes sont dans
`transactions-*.jsonl.gz`.

**Rythme.** Le coffre permet au plus 0,5 KAS de test par paiement et 100 par heure : la campagne ne peut
pas aller plus vite que ce budget, c'est ce qu'elle montre. En pratique, un paiement toutes les dix
secondes environ.
