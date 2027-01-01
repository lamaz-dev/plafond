
## 2026-11-19 04:07 UTC

```
$ vault-cli adresses
Propriétaire (à alimenter au faucet) : kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz
Agent                                : kaspatest:qz07e7axgtmxaclyvnyk2e5vf95da8t6saalu0ym8nly5xpk8samsgkcr7c8a
Service payé par l'agent             : kaspatest:qquknj8t2nw0nctxgg3kfcqfzwpq9uj5vjsd44rgvpl3neqakdnmwy8muhgdl
Porte-monnaie du relais (Kaspa x402) : kaspatest:qz3mjp07l8e09zrjzfwckrz0cupuu84ae70mqsu7sn6ujcnvawqwugghhl3s4

```

## 2026-11-19 04:21 UTC

```
$ vault-cli etat
Connecté au testnet-10 : wss://quark-10.kaspa.red/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 627272510
Solde du propriétaire : 1000 TKAS (1 UTXO)
Coffre : pas encore déployé

$ vault-cli deployer
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Coffre déployé : 5 TKAS, budget 2 TKAS, lignée 605a11382264b13adf2c53e2e135258805cbc4ca21e3e14fa06632af2f66524e
Transaction : https://tn10.kaspa.stream/transactions/2c1777009e5c3ee913523e5dd5507185f291e0650a750f25581eec0c8d65cf1d

$ vault-cli pause 30
(pause de 30 s)

$ vault-cli etat
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 627273003
Solde du propriétaire : 994.985 TKAS (1 UTXO)
Coffre : 5 TKAS, budget disponible ~2 TKAS (sortie 2c1777009e5c3ee913523e5dd5507185f291e0650a750f25581eec0c8d65cf1d:0)

$ node tests/juge-kaspa-x402/essai-testnet.mjs
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Porte-monnaie du relais : kaspatest:qz3mjp07l8e09zrjzfwckrz0cupuu84ae70mqsu7sn6ujcnvawqwugghhl3s4 (0 sompi)
GET https://demo.kaspa-x402.org/exact
Échec : fetch failed
VERDICT : ÉCHEC
(code de sortie 1)

```

## 2026-11-19 04:25 UTC

```
$ node tests/juge-kaspa-x402/essai-testnet.mjs
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Porte-monnaie du relais : kaspatest:qz3mjp07l8e09zrjzfwckrz0cupuu84ae70mqsu7sn6ujcnvawqwugghhl3s4 (0 sompi)
Diagnostic /health : HTTP 200
  {"ok":true,"enabled":true,"gateway":"kaspa-x402-testnet","releaseVersion":"1.0.1","hostedExactSettlementEnabled":true,"exactProfile":"standard-native","chainBroadcastMode":"pnn","chainEvidenceSource":"pnn","chainTrustMode":"trusted-single-source","chainEvidenceAuthorities":1}
Diagnostic /supported : HTTP 200
  {"ok":true,"enabled":true,"kinds":[{"x402Version":2,"scheme":"exact","network":"kaspa:testnet-10","extra":{"asset":"KAS","binding":"kaspa-exact-v2","profile":"standard-native","transactionEncoding":"kaspa-sdk-safe-json-v2.0.0","modes":["verify","settle"]}},{"x402Version":2,"scheme":"batch-settlement
Diagnostic /exact : HTTP 402 (offre 402 : {"accepts":[{"amount":"20000000","asset":"KAS","extra":{"binding":"kaspa-exact-v2","finality":"accepted","payToScriptPublicKey":"000020bee817fbf708b7ad2b12530bcc99e285805ab64faeea22f6d31e2bbcb164edf9ac","paymentFlow":"upfront","profile":"standard-native","transactionEncoding":"kaspa-sdk-safe-json-v2)
GET https://demo.kaspa-x402.org/exact
Échec : fetch failed ← bounded fetch DNS answer contains a private or reserved address
VERDICT : ÉCHEC
(code de sortie 1)

```

## 2026-11-19 04:39 UTC

```
$ node tests/juge-kaspa-x402/essai-testnet.mjs
Connecté au testnet-10 : wss://electron-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Porte-monnaie du relais : kaspatest:qz3mjp07l8e09zrjzfwckrz0cupuu84ae70mqsu7sn6ujcnvawqwugghhl3s4 (0 sompi)
Diagnostic /health : HTTP 200
  {"ok":true,"enabled":true,"gateway":"kaspa-x402-testnet","releaseVersion":"1.0.1","hostedExactSettlementEnabled":true,"exactProfile":"standard-native","chainBroadcastMode":"pnn","chainEvidenceSource":"pnn","chainTrustMode":"trusted-single-source","chainEvidenceAuthorities":1}
Diagnostic /supported : HTTP 200
  {"ok":true,"enabled":true,"kinds":[{"x402Version":2,"scheme":"exact","network":"kaspa:testnet-10","extra":{"asset":"KAS","binding":"kaspa-exact-v2","profile":"standard-native","transactionEncoding":"kaspa-sdk-safe-json-v2.0.0","modes":["verify","settle"]}},{"x402Version":2,"scheme":"batch-settlement
Diagnostic /exact : HTTP 402 (offre 402 : {"accepts":[{"amount":"20000000","asset":"KAS","extra":{"binding":"kaspa-exact-v2","finality":"accepted","payToScriptPublicKey":"000020bee817fbf708b7ad2b12530bcc99e285805ab64faeea22f6d31e2bbcb164edf9ac","paymentFlow":"upfront","profile":"standard-native","transactionEncoding":"kaspa-sdk-safe-json-v2)
GET https://demo.kaspa-x402.org/exact
Échec : invalid_kaspa_x402_payload exact funding requires a complete payer policy or explicit authorization callback
VERDICT : ÉCHEC
(code de sortie 1)

```

## 2026-11-19 04:41 UTC

```
$ node tests/juge-kaspa-x402/essai-testnet.mjs
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Porte-monnaie du relais : kaspatest:qz3mjp07l8e09zrjzfwckrz0cupuu84ae70mqsu7sn6ujcnvawqwugghhl3s4 (0 sompi)
Diagnostic /health : HTTP 200
  {"ok":true,"enabled":true,"gateway":"kaspa-x402-testnet","releaseVersion":"1.0.1","hostedExactSettlementEnabled":true,"exactProfile":"standard-native","chainBroadcastMode":"pnn","chainEvidenceSource":"pnn","chainTrustMode":"trusted-single-source","chainEvidenceAuthorities":1}
Diagnostic /supported : HTTP 200
  {"ok":true,"enabled":true,"kinds":[{"x402Version":2,"scheme":"exact","network":"kaspa:testnet-10","extra":{"asset":"KAS","binding":"kaspa-exact-v2","profile":"standard-native","transactionEncoding":"kaspa-sdk-safe-json-v2.0.0","modes":["verify","settle"]}},{"x402Version":2,"scheme":"batch-settlement
Diagnostic /exact : HTTP 402 (offre 402 : {"accepts":[{"amount":"20000000","asset":"KAS","extra":{"binding":"kaspa-exact-v2","finality":"accepted","payToScriptPublicKey":"000020bee817fbf708b7ad2b12530bcc99e285805ab64faeea22f6d31e2bbcb164edf9ac","paymentFlow":"upfront","profile":"standard-native","transactionEncoding":"kaspa-sdk-safe-json-v2)
GET https://demo.kaspa-x402.org/exact
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Connecté au testnet-10 : wss://quark-10.kaspa.red/kaspa/testnet-10/wrpc/borsh
Coffre → porte-monnaie : 0.5 TKAS : https://tn10.kaspa.stream/transactions/4abbbbabc8aa384a315f74dfac7a37825938db648b828c08885233c3cebf4426
Recharge du porte-monnaie depuis le coffre : 0.5 TKAS, transaction 4abbbbabc8aa384a315f74dfac7a37825938db648b828c08885233c3cebf4426
  https://tn10.kaspa.stream/transactions/4abbbbabc8aa384a315f74dfac7a37825938db648b828c08885233c3cebf4426
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Échec : invalid_kaspa_settlement_response paid retry response is missing PAYMENT-RESPONSE
VERDICT : ÉCHEC
(code de sortie 1)

```

## 2026-11-19 04:43 UTC

```
$ vault-cli pieces-porte-monnaie
Connecté au testnet-10 : wss://electron-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
[{"address":"kaspatest:qz3mjp07l8e09zrjzfwckrz0cupuu84ae70mqsu7sn6ujcnvawqwugghhl3s4","amount":"50000000","outpoint":{"index":0,"txid":"4abbbbabc8aa384a315f74dfac7a37825938db648b828c08885233c3cebf4426"},"scriptPublicKey":"000020a3b905fef9f2f28872125d8b0c4fc703ce1ebdcf9fb0439e84f5c9626ceb80eeac"}]
$ node tests/juge-kaspa-x402/essai-testnet.mjs
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Porte-monnaie du relais : kaspatest:qz3mjp07l8e09zrjzfwckrz0cupuu84ae70mqsu7sn6ujcnvawqwugghhl3s4 (50000000 sompi)
Diagnostic /health : HTTP 200
  {"ok":true,"enabled":true,"gateway":"kaspa-x402-testnet","releaseVersion":"1.0.1","hostedExactSettlementEnabled":true,"exactProfile":"standard-native","chainBroadcastMode":"pnn","chainEvidenceSource":"pnn","chainTrustMode":"trusted-single-source","chainEvidenceAuthorities":1}
Diagnostic /supported : HTTP 200
  {"ok":true,"enabled":true,"kinds":[{"x402Version":2,"scheme":"exact","network":"kaspa:testnet-10","extra":{"asset":"KAS","binding":"kaspa-exact-v2","profile":"standard-native","transactionEncoding":"kaspa-sdk-safe-json-v2.0.0","modes":["verify","settle"]}},{"x402Version":2,"scheme":"batch-settlement
Diagnostic /exact : HTTP 402 (offre 402 : {"accepts":[{"amount":"20000000","asset":"KAS","extra":{"binding":"kaspa-exact-v2","finality":"accepted","payToScriptPublicKey":"000020bee817fbf708b7ad2b12530bcc99e285805ab64faeea22f6d31e2bbcb164edf9ac","paymentFlow":"upfront","profile":"standard-native","transactionEncoding":"kaspa-sdk-safe-json-v2)
GET https://demo.kaspa-x402.org/exact
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Réponse à la tentative payée : HTTP 503
  content-type: application/json; charset=utf-8
  corps : {"error":"exact_settlement_recovery_required"}
Échec : invalid_kaspa_settlement_response paid retry response is missing PAYMENT-RESPONSE
VERDICT : ÉCHEC
(code de sortie 1)

```

## 2026-11-19 04:47 UTC

```
$ vault-cli relais-test-diffusion
Connecté au testnet-10 : wss://alpha-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Masses : calcul 2036 g, transitoire 1264 g, stockage 63670 g (engagée 63670)
Transaction v0 acceptée : https://tn10.kaspa.stream/transactions/b137fd8ecbd66b00e6df107876bf6e0385e00bc0521ae681a98e5f9ebbf45f93

$ vault-cli pieces-porte-monnaie
Connecté au testnet-10 : wss://quark-10.kaspa.red/kaspa/testnet-10/wrpc/borsh
[{"address":"kaspatest:qz3mjp07l8e09zrjzfwckrz0cupuu84ae70mqsu7sn6ujcnvawqwugghhl3s4","amount":"29700000","outpoint":{"index":1,"txid":"b137fd8ecbd66b00e6df107876bf6e0385e00bc0521ae681a98e5f9ebbf45f93"},"scriptPublicKey":"000020a3b905fef9f2f28872125d8b0c4fc703ce1ebdcf9fb0439e84f5c9626ceb80eeac"}]
```

## 2026-11-19 04:49 UTC

```
$ node tests/juge-kaspa-x402/essai-testnet.mjs
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Porte-monnaie du relais : kaspatest:qz3mjp07l8e09zrjzfwckrz0cupuu84ae70mqsu7sn6ujcnvawqwugghhl3s4 (29700000 sompi)
Diagnostic /health : HTTP 200
  {"ok":true,"enabled":true,"gateway":"kaspa-x402-testnet","releaseVersion":"1.0.1","hostedExactSettlementEnabled":true,"exactProfile":"standard-native","chainBroadcastMode":"pnn","chainEvidenceSource":"pnn","chainTrustMode":"trusted-single-source","chainEvidenceAuthorities":1}
Diagnostic /canary : HTTP 200
  {"ok":true,"enabled":true,"exactHeads":{"total":0,"available":0,"claimed":0,"unavailable":0,"retired":0},"canary":{"checkedAt":"2026-11-19T04:45:51.590Z","trigger":"scheduled","ok":true,"checks":[{"name":"kaspa-chain","status":"ok","detail":"PNN chain health returned testnet-10 evidence","evidence":{"ok":true,"networkId":"testnet-10","endpoint":"wss://vector-10.kaspa.green","virtualDaaScore":"627286645"}},{"name":"schema-url","status":"ok","detail":"payment-required schema resolved","evidence":{
Diagnostic /exact : HTTP 402 (offre 402 : {"accepts":[{"amount":"20000000","asset":"KAS","extra":{"binding":"kaspa-exact-v2","finality":"accepted","payToScriptPublicKey":"000020bee817fbf708b7ad2b12530bcc99e285805ab64faeea22f6d31e2bbcb164edf9ac","paymentFlow":"upfront","profile":"standard-native","transactionEncoding":"kaspa-sdk-safe-json-v2)
GET https://demo.kaspa-x402.org/exact
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Réponse à la tentative payée : HTTP 503
  content-type: application/json; charset=utf-8
  corps : {"error":"exact_settlement_recovery_required"}
Échec : invalid_kaspa_settlement_response paid retry response is missing PAYMENT-RESPONSE
VERDICT : ÉCHEC
(code de sortie 1)

$ vault-cli pieces-porte-monnaie
Connecté au testnet-10 : wss://alpha-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
[{"address":"kaspatest:qz3mjp07l8e09zrjzfwckrz0cupuu84ae70mqsu7sn6ujcnvawqwugghhl3s4","amount":"29700000","outpoint":{"index":1,"txid":"b137fd8ecbd66b00e6df107876bf6e0385e00bc0521ae681a98e5f9ebbf45f93"},"scriptPublicKey":"000020a3b905fef9f2f28872125d8b0c4fc703ce1ebdcf9fb0439e84f5c9626ceb80eeac"}]
```

## 2026-11-20 04:25 UTC

```
$ routeur (démo) + agent Python
Budget de l'agent : 2.0 TKAS disponibles, 0.5 TKAS max par paiement

=== 1. L'agent achète une donnée (0,2 TKAS) ===
Contenu : Météo du réseau Kaspa : 10 blocs/s, mempool calme, frais bas.
Payé 0.2 TKAS depuis le coffre : https://tn10.kaspa.stream/transactions/3583ba3e9d0fb145ccf62d4e952f79bea38b9e361dfbc3673ff79e8b48a4aa75

=== 2. Le vendeur demande 1 TKAS, au-dessus du plafond de 0,5 ===
Refusé avant tout paiement : prix 100000000 sompi supérieur au plafond demandé (50000000)

=== 3. Agent compromis : il contourne le logiciel et diffuse 1 TKAS directement ===
Le réseau Kaspa REFUSE la transaction : elle viole le covenant du coffre.
Réponse du nœud : RPC Server (remote error) -> Rejected transaction 6f23fff91d6cb185f5c23fc8f035c62528f4cb10e6baaead72f8b1fe390d493b: failed to verify the signature script: script ran, but verification failed

Budget restant : 1.78794444 TKAS
VERDICT : le coffre a payé ce qui était permis et le réseau a bloqué le reste.
--- journal du routeur ---
[ROUTEUR] à l'écoute sur http://127.0.0.1:8403 (démo : oui, plafond par requête : 50000000 sompi)
[ROUTEUR] l'agent demande http://127.0.0.1:8402/meteo-kaspa

[AGENT] GET http://127.0.0.1:8402/meteo-kaspa
[VENDEUR] /meteo-kaspa : paiement requis (0.2 TKAS)
[AGENT] 402 reçu : 0.2 TKAS à payer à kaspatest:qquknj8t2nw0nctxgg3kfcqfzwpq9uj5vjsd44rgvpl3neqakdnmwy8muhgdl
[AGENT] paiement signé depuis le coffre, envoi au vendeur
[VENDEUR] autorisation valide : signée par la clé agent du coffre pour cette requête
[VENDEUR] coffre authentique : script AgentBudget recompilé = sortie on-chain (4.485 TKAS), lignée 605a11382264b13adf2c53e2e135258805cbc4ca21e3e14fa06632af2f66524e
[VENDEUR] solvable : budget restant 2 TKAS ≥ prix 0.2 TKAS
[VENDEUR] paiement accepté par le réseau : https://tn10.kaspa.stream/transactions/3583ba3e9d0fb145ccf62d4e952f79bea38b9e361dfbc3673ff79e8b48a4aa75
[AGENT] ✅ contenu reçu : « Météo du réseau Kaspa : 10 blocs/s, mempool calme, frais bas. »
[AGENT] reçu de paiement : transaction 3583ba3e9d0fb145ccf62d4e952f79bea38b9e361dfbc3673ff79e8b48a4aa75
[ROUTEUR] l'agent demande http://127.0.0.1:8402/rapport-premium

[AGENT] GET http://127.0.0.1:8402/rapport-premium
[VENDEUR] /rapport-premium : paiement requis (1 TKAS)
[AGENT] 402 reçu : 1 TKAS à payer à kaspatest:qquknj8t2nw0nctxgg3kfcqfzwpq9uj5vjsd44rgvpl3neqakdnmwy8muhgdl
[AGENT] je refuse : prix supérieur au plafond de cette requête
[ROUTEUR] démo : paiement de 1 TKAS diffusé SANS contrôle local

```

## 2026-11-20 09:43 UTC

```
$ vault-cli recuperer-v04
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Coffre récupéré par le propriétaire : https://tn10.kaspa.stream/transactions/1e56fb331dfe10dc2016f9186801d3d05cb75d5c1d2e8a3471342de6a25792df

$ vault-cli pause 15
(pause de 15 s)

$ vault-cli deployer
Connecté au testnet-10 : wss://proton-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Coffre déployé : 5 TKAS, budget 2 TKAS, lignée 5bfda1d635cf07e8b5dfbdd90227a2f04fac7f3006dee8afe1ccb447b155e3f9
Transaction : https://tn10.kaspa.stream/transactions/cccae0caa2211c86e687b0b82369d7f5dcef06a2e20fd0883b265de68b502f78

$ vault-cli pause 20
(pause de 20 s)

$ vault-cli payer 20000000
Connecté au testnet-10 : wss://electron-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Budget disponible : 2 TKAS, paiement demandé : 0.2 TKAS
Paiement accepté par le réseau : https://tn10.kaspa.stream/transactions/dbd1e55df21c4eec090b6928473d26f55e7d6dcefb58e57f0133f62dc402134f

$ vault-cli pause 15
(pause de 15 s)

$ vault-cli payer 30000000
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Budget disponible : 1.78805555 TKAS, paiement demandé : 0.3 TKAS
Paiement accepté par le réseau : https://tn10.kaspa.stream/transactions/41323aed939bd3fe953638c53b9ab8f33a5a6ecccf61e1995e9d17b097311939

$ vault-cli pause 15
(pause de 15 s)

$ vault-cli etat
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 628327461
Solde du propriétaire : 994.41 TKAS (2 UTXO)
Coffre : 4.47 TKAS, budget disponible ~1.47672221 TKAS (sortie 41323aed939bd3fe953638c53b9ab8f33a5a6ecccf61e1995e9d17b097311939:1)

$ vault-cli recuperer --sans-etat
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
État local absent ou périmé : recherche du coffre courant (mode survie)…
Coffre retrouvé après 2 paiement(s), chaque saut vérifié : sortie 41323aed939bd3fe953638c53b9ab8f33a5a6ecccf61e1995e9d17b097311939:1, 4.47 TKAS
Coffre récupéré par le propriétaire : https://tn10.kaspa.stream/transactions/02ba27cf4adcbf72c7b2614985d7e514cfd4506a0affccafdfdb06ceeea6465e

$ vault-cli pause 10
(pause de 10 s)

$ vault-cli etat
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 628327578
Solde du propriétaire : 998.865 TKAS (3 UTXO)
Coffre : pas encore déployé

```

## 2026-11-20 10:15 UTC

```
$ vault-cli deployer
Connecté au testnet-10 : wss://electron-10.kaspa.blue/kaspa/testnet-10/wrpc/borsh
Coffre déployé : 5 TKAS, budget 2 TKAS, lignée 7cbd7f2a5432734844520b75518b727dc7343c6278dd0bb4b562fd140cc7a180
Transaction : https://tn10.kaspa.stream/transactions/f3479b88a8ff10029413054c43569ae4a29e4c6a84ee9870cbbdcd8b49859d11

$ vault-cli pause 360
(pause de 360 s)

$ vault-cli etat
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 628348205
Solde du propriétaire : 993.82 TKAS (1 UTXO)
Coffre : 5 TKAS, budget disponible ~2 TKAS (sortie f3479b88a8ff10029413054c43569ae4a29e4c6a84ee9870cbbdcd8b49859d11:0)

$ vault-cli attaque tout
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
[ATTAQUE] jetons gonflés dans l'état suivant : REJETÉE par le réseau, comme attendu
          message du nœud : RPC Server (remote error) -> Rejected transaction c1d2c8337a26d4c704e8eb98bff3ccb73d11c27c9592860eddc74626a4782864: failed to verify the signature script: script ran, but verification failed
[ATTAQUE] règles plus lâches dans la continuation : REJETÉE par le réseau, comme attendu
          message du nœud : RPC Server (remote error) -> Rejected transaction 68ccb42347486e42b9aafa488e1431e3862e5f0b8cc64d214172fded09c92931: failed to verify the signature script: script ran, but verification failed
[ATTAQUE] reste du coffre détourné vers l'attaquant : REJETÉE par le réseau, comme attendu
          message du nœud : RPC Server (remote error) -> Rejected transaction c77007a53c4548103827f0a775a28746737b79b72f493c37475e2e0ec857cd83: failed to verify the signature script: script ran, but verification failed
[ATTAQUE] frais excessifs (vidage par les frais) : REJETÉE par le réseau, comme attendu
          message du nœud : RPC Server (remote error) -> Rejected transaction a8f17aebfd024f1a4afe57c6246e7eec65650c6bdea5f4bcac7275f61053b126: failed to verify the signature script: script ran, but verification failed
[ATTAQUE] paiement de poussière (1 000 sompi, KIP-9) : REJETÉE par le réseau, comme attendu
          message du nœud : RPC Server (remote error) -> Rejected transaction f9b559c91534606b6272eeebea057d6cc3074a16e6878f1e0952150e691a7732: transaction storage mass of 1000000024 is larger than max allowed size of 500000
[TÉMOIN] vidage antidaté n°1 (0.5 TKAS) : acceptée : https://tn10.kaspa.stream/transactions/35fe0e1e92c9eafd20df5368872f78746bb20fd5fdb22efa2e9c81691ea79ef8
[TÉMOIN] vidage antidaté n°2 (0.5 TKAS) : acceptée : https://tn10.kaspa.stream/transactions/41450c51953a83f161cc083e61def2f07a8044db353b0560e4f202f3b0331105
[TÉMOIN] vidage antidaté n°3 (0.5 TKAS) : acceptée : https://tn10.kaspa.stream/transactions/a8ac4d8484b6b62b51a8bbdd1b4dfb6742f1b206ee5f9e6a1f92c3e98a8009a3
[TÉMOIN] vidage antidaté n°4 (0.44 TKAS) : acceptée : https://tn10.kaspa.stream/transactions/28141982d17612af275e465a07764ae258c9deab897d56cda1c88972bc05e269
[ATTAQUE] temps mis de côté : en v0.4 l'agent aurait disposé de 0.18555555 TKAS ; en v0.5 de 0 TKAS ; il tente 0.17055555 TKAS
Error: "paramètres invalides : plafond, frais ou jetons supérieurs à la capacité"
(code de sortie 1)

$ vault-cli etat
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 628348311
Solde du propriétaire : 993.82 TKAS (1 UTXO)
Coffre : 3 TKAS, budget disponible ~0 TKAS (sortie 28141982d17612af275e465a07764ae258c9deab897d56cda1c88972bc05e269:1)

$ vault-cli recuperer
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Coffre récupéré par le propriétaire : https://tn10.kaspa.stream/transactions/4370f70c55a197ccf475ee808f436bee247399d317c6f334c4db36a210141c28

$ vault-cli pause 10
(pause de 10 s)

$ vault-cli etat
Connecté au testnet-10 : wss://proton-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 628348819
Solde du propriétaire : 996.805 TKAS (2 UTXO)
Coffre : pas encore déployé

```

## 2026-11-20 10:26 UTC

```
$ vault-cli deployer
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Coffre déployé : 5 TKAS, budget 2 TKAS, lignée 1793d11282748ddd8bfa5a7c6ec0aca9b66cf9af41a03af4dd69fd10cb7b8c2a
Transaction : https://tn10.kaspa.stream/transactions/a25188efb9a05d0e1136c7b7a329ebfc443cc97ac7c53a148e94d0c85941f6ec

$ vault-cli pause 360
(pause de 360 s)

$ vault-cli attaque temps
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
[TÉMOIN] vidage antidaté n°1 (0.5 TKAS) : acceptée : https://tn10.kaspa.stream/transactions/5a849a0aecf85bb595e052818a675b37820bdbaffe00d1ffcee03bd4d640ccbf
[TÉMOIN] vidage antidaté n°2 (0.5 TKAS) : acceptée : https://tn10.kaspa.stream/transactions/864010c3e73449226b71518f1b542e0720b9a2c34a31c5ebdfca18f75d95c0b2
[TÉMOIN] vidage antidaté n°3 (0.5 TKAS) : acceptée : https://tn10.kaspa.stream/transactions/7180c9aff2639389b11879edd2f3a687ea3ab3cdd01cac2c3c64e82d3d873f89
[TÉMOIN] vidage antidaté n°4 (0.44 TKAS) : acceptée : https://tn10.kaspa.stream/transactions/15b462e7d9ecc24aef4073925c29e57ba7f664651d71fe1126148a07ad8fde37
[ATTAQUE] temps mis de côté : en v0.4 l'agent aurait disposé de 0.21244444 TKAS ; en v0.5 de 0 TKAS ; il tente 0.19744444 TKAS
[ATTAQUE] réclamation du temps mis de côté : REJETÉE par le réseau, comme attendu
          message du nœud : RPC Server (remote error) -> Rejected transaction d240a5babcd6d78c56bc4629785d56b2a67f13b1b6edc04732f3aeff4638624e: failed to verify the signature script: script ran, but verification failed

$ vault-cli etat
Connecté au testnet-10 : wss://electron-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 628354532
Solde du propriétaire : 993.715 TKAS (5 UTXO)
Coffre : 3 TKAS, budget disponible ~0.0075 TKAS (sortie 15b462e7d9ecc24aef4073925c29e57ba7f664651d71fe1126148a07ad8fde37:1)

$ vault-cli recuperer
Connecté au testnet-10 : wss://electron-10.kaspa.blue/kaspa/testnet-10/wrpc/borsh
Coffre récupéré par le propriétaire : https://tn10.kaspa.stream/transactions/3dfe079679f73134ea32f1605cdd1f8a84bb09b6b650d7554917e1e1f6b67f91

$ vault-cli pause 10
(pause de 10 s)

$ vault-cli etat
Connecté au testnet-10 : wss://electron-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 628354893
Solde du propriétaire : 996.7 TKAS (6 UTXO)
Coffre : pas encore déployé

```

## 2026-11-20 11:30 UTC

```
$ vault-cli deployer
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Coffre déployé : 5 TKAS, budget 2 TKAS, lignée 65168a33b23989fa3e00293455d9b5f0b5a3572b381500061d8b2dcbd2f80854
Transaction : https://tn10.kaspa.stream/transactions/e4a5c1f147fc08dce3b96d25ba2a3804f103ea600eb51880f0a69cd743d84687

$ vault-cli pause 20
(pause de 20 s)

$ vault-cli payer 20000000
Connecté au testnet-10 : wss://electron-10.kaspa.blue/kaspa/testnet-10/wrpc/borsh
Budget disponible : 2 TKAS, paiement demandé : 0.2 TKAS
Paiement accepté par le réseau : https://tn10.kaspa.stream/transactions/4c5924717e0bcdcc68d36a70a93d6fd3de74b00ce5702e8424863ab35483b630

$ vault-cli pause 15
(pause de 15 s)

$ vault-cli attaque regles
Connecté au testnet-10 : wss://proton-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
[ATTAQUE] jetons gonflés dans l'état suivant : REJETÉE par le réseau, comme attendu
          message du nœud : RPC Server (remote error) -> Rejected transaction 37f412d993efbfb5a1a049b7182be665f5f8575346a0313d571a518544744765: failed to verify the signature script: script ran, but verification failed
[ATTAQUE] règles plus lâches dans la continuation : REJETÉE par le réseau, comme attendu
          message du nœud : RPC Server (remote error) -> Rejected transaction 3368770c8d5a23404ed7ee8eee6028a246fdb1d12beaad3317c72d3e2872528b: failed to verify the signature script: script ran, but verification failed
[ATTAQUE] reste du coffre détourné vers l'attaquant : REJETÉE par le réseau, comme attendu
          message du nœud : RPC Server (remote error) -> Rejected transaction 80d74ea8bcc85374a3c140681cb03d0c33a360a230324a6b729fa5cd7a141da7: failed to verify the signature script: script ran, but verification failed
[ATTAQUE] frais excessifs (vidage par les frais) : REJETÉE par le réseau, comme attendu
          message du nœud : RPC Server (remote error) -> Rejected transaction 40998bc7fc91bdbd4e3d61ac9fbc641e1727e3026719121adf6428dae9de14c1: failed to verify the signature script: script ran, but verification failed
[ATTAQUE] paiement de poussière (1 000 sompi, KIP-9) : REJETÉE par le réseau, comme attendu
          message du nœud : RPC Server (remote error) -> Rejected transaction 9c7c6d92ed89d40ff5d9a69a3c963b944492969045964a4f8f3766d966938a29: transaction storage mass of 1000000027 is larger than max allowed size of 500000

$ vault-cli recuperer --sans-etat
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
État local absent ou périmé : recherche du coffre courant (mode survie)…
Coffre retrouvé après 1 paiement(s), chaque saut vérifié : sortie 4c5924717e0bcdcc68d36a70a93d6fd3de74b00ce5702e8424863ab35483b630:1, 4.785 TKAS
Coffre récupéré par le propriétaire : https://tn10.kaspa.stream/transactions/071908d565f36609e31ce85bff589abf3175dab4f614b49725d00949211d17b2 (frais 0.06 TKAS, tentative 1)

$ vault-cli pause 10
(pause de 10 s)

$ vault-cli etat
Connecté au testnet-10 : wss://electron-10.kaspa.blue/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 628390860
Solde du propriétaire : 996.41 TKAS (7 UTXO)
Coffre : pas encore déployé

```

## 2026-11-20 11:50 UTC

```
$ vault-cli deployer
Connecté au testnet-10 : wss://electron-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Coffre déployé : 5 TKAS, budget 2 TKAS, lignée d2c1a6d9cdce6c5870aff43e92085066a230d0133e45a059f01c20c863850f95
Transaction : https://tn10.kaspa.stream/transactions/f9a335c113f4b3d805c50b3e355a774764a34ca8fda859c0956099b4147b0a1d

$ vault-cli pause 20
(pause de 20 s)

$ vault-cli payer 20000000
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Budget disponible : 2 TKAS, paiement demandé : 0.2 TKAS
Paiement accepté par le réseau : https://tn10.kaspa.stream/transactions/191e4474dfaa89db7235e31d4bf555a851f7d4c030ed9e7257aa8f26809ce553

$ vault-cli pause 15
(pause de 15 s)

$ vault-cli payer 30000000
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Budget disponible : 1.81111111 TKAS, paiement demandé : 0.3 TKAS
Paiement accepté par le réseau : https://tn10.kaspa.stream/transactions/35aa90a097000aaf8f6eef7c1602b6c1909152117773767aa922a18b52426a1a

$ vault-cli pause 15
(pause de 15 s)

$ vault-cli recuperer --sans-etat
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
État local absent ou périmé : recherche du coffre courant (mode survie)…
Coffre retrouvé après 2 paiement(s), chaque saut vérifié : sortie 35aa90a097000aaf8f6eef7c1602b6c1909152117773767aa922a18b52426a1a:1, 4.47 TKAS
Coffre récupéré par le propriétaire : https://tn10.kaspa.stream/transactions/4982d4c321ae25c132cb6fdd4417e9e170c539bb77a4c5e5fd9b6fbe8a39c071 (frais 0.06 TKAS, tentative 1)

$ vault-cli pause 10
(pause de 10 s)

$ vault-cli etat
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 628403450
Solde du propriétaire : 995.79 TKAS (7 UTXO)
Coffre : pas encore déployé

```

## 2026-11-20 13:06 UTC

```
$ vault-cli deployer
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Coffre déployé : 5 TKAS, budget 2 TKAS, lignée 39f8db380f7984143e80adaeef122e3f90334ee964ba832d20740d69dfa54f5c
Transaction : https://tn10.kaspa.stream/transactions/98fee03c839e70ab57309ebb575210fd45064df056d89dc0c2a852b7d751ca27

$ vault-cli pause 20
(pause de 20 s)

$ vault-cli payer 20000000
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Budget disponible : 2 TKAS, paiement demandé : 0.2 TKAS
Paiement accepté par le réseau : https://tn10.kaspa.stream/transactions/8f1df8f70ea029a15d29a37e91b685e4d54d8dbc0b8232d61ec43b5eb62e021d

$ vault-cli pause 15
(pause de 15 s)

$ vault-cli payer 30000000
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Budget disponible : 1.78805555 TKAS, paiement demandé : 0.3 TKAS
Paiement accepté par le réseau : https://tn10.kaspa.stream/transactions/e85503772a2ae8358896ecd94a62595c7299e7a16ab079e8a328f90658f4354f

$ vault-cli pause 15
(pause de 15 s)

$ vault-cli tableau
Connecté au testnet-10 : wss://electron-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
{
  "adresse_proprietaire": "kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz",
  "cours": null,
  "depense_periode_sompi": 53000000,
  "exposition_immediate_sompi": 148638888,
  "historique": [
    {
      "destinataire": "203969c8eb54dcf9e166422364e009138202f25464a0dad468607f19e41db367b7ac",
      "frais_sompi": 1500000,
      "genre": "achat",
      "instant_daa": 628448454,
      "montant_sompi": 30000000,
      "txid": "e85503772a2ae8358896ecd94a62595c7299e7a16ab079e8a328f90658f4354f"
    },
    {
      "destinataire": "203969c8eb54dcf9e166422364e009138202f25464a0dad468607f19e41db367b7ac",
      "frais_sompi": 1500000,
      "genre": "achat",
      "instant_daa": 628448288,
      "montant_sompi": 20000000,
      "txid": "8f1df8f70ea029a15d29a37e91b685e4d54d8dbc0b8232d61ec43b5eb62e021d"
    }
  ],
  "regles": {
    "budget_garanti_par_periode_sompi": 400000000,
    "frais_max_par_achat_sompi": 3000000,
    "periode_daa": 36000,
    "periode_secondes": 3600,
    "plafond_par_achat_sompi": 50000000,
    "reserve_sompi": 200000000
  },
  "sante": "normal",
  "solde_coffre_sompi": 447000000,
  "solde_proprietaire_sompi": 99076000000,
  "technique": {
    "contrat": "AgentBudget v0.5.1 (covenant SilverScript)",
    "empreinte_source_contrat": "849ca5814d6fd359c806e522fa06479ac2ee43298f1a66e97a7e9b30ec0f8223",
    "explorateur": "https://tn10.kaspa.stream/transactions/e85503772a2ae8358896ecd94a62595c7299e7a16ab079e8a328f90658f4354f",
    "lignee": "39f8db380f7984143e80adaeef122e3f90334ee964ba832d20740d69dfa54f5c",
    "reseau": "Kaspa testnet-10",
    "sortie_courante": "e85503772a2ae8358896ecd94a62595c7299e7a16ab079e8a328f90658f4354f:1"
  }
}

$ vault-cli recuperer
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Coffre récupéré par le propriétaire : https://tn10.kaspa.stream/transactions/cb6ed00ff0e3dad0afca0d36f2eb8c7053c34748f9feb03835905251fd84c6ba (frais 0.06 TKAS, tentative 1)

$ vault-cli pause 15
(pause de 15 s)

$ vault-cli tableau
Connecté au testnet-10 : wss://alpha-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
{
  "adresse_proprietaire": "kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz",
  "cours": null,
  "gel": "cb6ed00ff0e3dad0afca0d36f2eb8c7053c34748f9feb03835905251fd84c6ba",
  "historique": [
    {
      "destinataire": "203969c8eb54dcf9e166422364e009138202f25464a0dad468607f19e41db367b7ac",
      "frais_sompi": 1500000,
      "genre": "achat",
      "instant_daa": 628448288,
      "montant_sompi": 20000000,
      "txid": "8f1df8f70ea029a15d29a37e91b685e4d54d8dbc0b8232d61ec43b5eb62e021d"
    },
    {
      "destinataire": "203969c8eb54dcf9e166422364e009138202f25464a0dad468607f19e41db367b7ac",
      "frais_sompi": 1500000,
      "genre": "achat",
      "instant_daa": 628448454,
      "montant_sompi": 30000000,
      "txid": "e85503772a2ae8358896ecd94a62595c7299e7a16ab079e8a328f90658f4354f"
    },
    {
      "destinataire": null,
      "frais_sompi": 6000000,
      "genre": "gel",
      "instant_daa": null,
      "montant_sompi": 441000000,
      "txid": "cb6ed00ff0e3dad0afca0d36f2eb8c7053c34748f9feb03835905251fd84c6ba"
    }
  ],
  "regles": {
    "budget_garanti_par_periode_sompi": 400000000,
    "frais_max_par_achat_sompi": 3000000,
    "periode_daa": 36000,
    "periode_secondes": 3600,
    "plafond_par_achat_sompi": 50000000,
    "reserve_sompi": 200000000
  },
  "sante": "gele",
  "solde_proprietaire_sompi": 99517000000
}

```

## 2026-11-24 07:56 UTC

```
$ node tests/juge-kaspa-x402/essai-testnet.mjs
Connecté au testnet-10 : wss://alpha-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Porte-monnaie du relais : kaspatest:qz3mjp07l8e09zrjzfwckrz0cupuu84ae70mqsu7sn6ujcnvawqwugghhl3s4 (29700000 sompi)
Diagnostic /health : HTTP 200
  {"ok":true,"enabled":true,"gateway":"kaspa-x402-testnet","releaseVersion":"1.0.1","hostedExactSettlementEnabled":true,"exactProfile":"standard-native","chainBroadcastMode":"pnn","chainEvidenceSource":"pnn","chainTrustMode":"trusted-single-source","chainEvidenceAuthorities":1}
Diagnostic /canary : HTTP 200
  {"ok":true,"enabled":true,"exactHeads":{"total":0,"available":0,"claimed":0,"unavailable":0,"retired":0},"canary":{"checkedAt":"2026-11-24T07:46:26.942Z","trigger":"scheduled","ok":true,"checks":[{"name":"kaspa-chain","status":"ok","detail":"PNN chain health returned testnet-10 evidence","evidence":{"ok":true,"networkId":"testnet-10","endpoint":"wss://vector-10.kaspa.green","virtualDaaScore":"631708669"}},{"name":"schema-url","status":"ok","detail":"payment-required schema resolved","evidence":{
Diagnostic /exact : HTTP 402 (offre 402 : {"accepts":[{"amount":"20000000","asset":"KAS","extra":{"binding":"kaspa-exact-v2","finality":"accepted","payToScriptPublicKey":"000020bee817fbf708b7ad2b12530bcc99e285805ab64faeea22f6d31e2bbcb164edf9ac","paymentFlow":"upfront","profile":"standard-native","transactionEncoding":"kaspa-sdk-safe-json-v2)
GET https://demo.kaspa-x402.org/exact
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Réponse à la tentative payée : HTTP 503
  content-type: application/json; charset=utf-8
  corps : {"error":"exact_settlement_recovery_required"}
Échec : invalid_kaspa_settlement_response paid retry response is missing PAYMENT-RESPONSE
VERDICT : ÉCHEC
(code de sortie 1)

```

## 2026-11-24 07:58 UTC

```
$ node tests/juge-kaspa-x402/essai-testnet.mjs
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Porte-monnaie du relais : kaspatest:qz3mjp07l8e09zrjzfwckrz0cupuu84ae70mqsu7sn6ujcnvawqwugghhl3s4 (29700000 sompi)
Diagnostic /health : HTTP 200
  {"ok":true,"enabled":true,"gateway":"kaspa-x402-testnet","releaseVersion":"1.0.1","hostedExactSettlementEnabled":true,"exactProfile":"standard-native","chainBroadcastMode":"pnn","chainEvidenceSource":"pnn","chainTrustMode":"trusted-single-source","chainEvidenceAuthorities":1}
Diagnostic /canary : HTTP 200
  {"ok":true,"enabled":true,"exactHeads":{"total":0,"available":0,"claimed":0,"unavailable":0,"retired":0},"canary":{"checkedAt":"2026-11-24T07:46:26.942Z","trigger":"scheduled","ok":true,"checks":[{"name":"kaspa-chain","status":"ok","detail":"PNN chain health returned testnet-10 evidence","evidence":{"ok":true,"networkId":"testnet-10","endpoint":"wss://vector-10.kaspa.green","virtualDaaScore":"631708669"}},{"name":"schema-url","status":"ok","detail":"payment-required schema resolved","evidence":{
Diagnostic /exact : HTTP 402 (offre 402 : {"accepts":[{"amount":"20000000","asset":"KAS","extra":{"binding":"kaspa-exact-v2","finality":"accepted","payToScriptPublicKey":"000020bee817fbf708b7ad2b12530bcc99e285805ab64faeea22f6d31e2bbcb164edf9ac","paymentFlow":"upfront","profile":"standard-native","transactionEncoding":"kaspa-sdk-safe-json-v2)
GET https://demo.kaspa-x402.org/exact
Connecté au testnet-10 : wss://neutrino-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Réponse 503 (reprise du règlement en cours) : nouvel envoi de la même requête signée dans 10 s (1/6)
Réponse 503 (reprise du règlement en cours) : nouvel envoi de la même requête signée dans 10 s (2/6)
Réponse 503 (reprise du règlement en cours) : nouvel envoi de la même requête signée dans 10 s (3/6)
Réponse 503 (reprise du règlement en cours) : nouvel envoi de la même requête signée dans 10 s (4/6)
Réponse 503 (reprise du règlement en cours) : nouvel envoi de la même requête signée dans 10 s (5/6)
Réponse 503 (reprise du règlement en cours) : nouvel envoi de la même requête signée dans 10 s (6/6)
Réponse à la tentative payée : HTTP 503
  content-type: application/json; charset=utf-8
  corps : {"error":"exact_settlement_recovery_required"}
Échec : invalid_kaspa_settlement_response paid retry response is missing PAYMENT-RESPONSE
VERDICT : ÉCHEC
(code de sortie 1)

```

## 2026-11-24 11:22 UTC

```
$ node tests/juge-kaspa-x402/essai-testnet.mjs
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://proton-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Porte-monnaie du relais : kaspatest:qz3mjp07l8e09zrjzfwckrz0cupuu84ae70mqsu7sn6ujcnvawqwugghhl3s4 (29700000 sompi)
Diagnostic /health : HTTP 200
  {"ok":true,"enabled":true,"gateway":"kaspa-x402-testnet","releaseVersion":"1.0.1","hostedExactSettlementEnabled":true,"exactProfile":"standard-native","chainBroadcastMode":"pnn","chainEvidenceSource":"pnn","chainTrustMode":"trusted-single-source","chainEvidenceAuthorities":1}
Diagnostic /canary : HTTP 200
  {"ok":true,"enabled":true,"exactHeads":{"total":0,"available":0,"claimed":0,"unavailable":0,"retired":0},"canary":{"checkedAt":"2026-11-24T11:16:20.648Z","trigger":"scheduled","ok":true,"checks":[{"name":"kaspa-chain","status":"ok","detail":"PNN chain health returned testnet-10 evidence","evidence":{"ok":true,"networkId":"testnet-10","endpoint":"wss://vector-10.kaspa.green","virtualDaaScore":"631834233"}},{"name":"schema-url","status":"ok","detail":"payment-required schema resolved","evidence":{
Diagnostic /exact : HTTP 402 (offre 402 : {"accepts":[{"amount":"20000000","asset":"KAS","extra":{"binding":"kaspa-exact-v2","finality":"accepted","payToScriptPublicKey":"000020bee817fbf708b7ad2b12530bcc99e285805ab64faeea22f6d31e2bbcb164edf9ac","paymentFlow":"upfront","profile":"standard-native","transactionEncoding":"kaspa-sdk-safe-json-v2)
GET https://demo.kaspa-x402.org/exact
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Réponse 503 (reprise du règlement en cours) : nouvel envoi de la même requête signée dans 10 s (1/6)
Réponse 503 (reprise du règlement en cours) : nouvel envoi de la même requête signée dans 10 s (2/6)
Réponse 503 (reprise du règlement en cours) : nouvel envoi de la même requête signée dans 10 s (3/6)
Réponse 503 (reprise du règlement en cours) : nouvel envoi de la même requête signée dans 10 s (4/6)
Réponse 503 (reprise du règlement en cours) : nouvel envoi de la même requête signée dans 10 s (5/6)
Réponse 503 (reprise du règlement en cours) : nouvel envoi de la même requête signée dans 10 s (6/6)
Réponse à la tentative payée : HTTP 503
  content-type: application/json; charset=utf-8
  corps : {"ok":false,"error":"invalid_transaction_state"}
Échec : invalid_kaspa_settlement_response paid retry response is missing PAYMENT-RESPONSE
VERDICT : ÉCHEC
(code de sortie 1)

```

## 2026-11-24 11:26 UTC

```
$ node tests/juge-kaspa-x402/essai-testnet.mjs
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://proton-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Porte-monnaie du relais : kaspatest:qz3mjp07l8e09zrjzfwckrz0cupuu84ae70mqsu7sn6ujcnvawqwugghhl3s4 (29700000 sompi)
Diagnostic /health : HTTP 200
  {"ok":true,"enabled":true,"gateway":"kaspa-x402-testnet","releaseVersion":"1.0.1","hostedExactSettlementEnabled":true,"exactProfile":"standard-native","chainBroadcastMode":"pnn","chainEvidenceSource":"pnn","chainTrustMode":"trusted-single-source","chainEvidenceAuthorities":1}
Diagnostic /canary : HTTP 200
  {"ok":true,"enabled":true,"exactHeads":{"total":0,"available":0,"claimed":0,"unavailable":0,"retired":0},"canary":{"checkedAt":"2026-11-24T11:16:20.648Z","trigger":"scheduled","ok":true,"checks":[{"name":"kaspa-chain","status":"ok","detail":"PNN chain health returned testnet-10 evidence","evidence":{"ok":true,"networkId":"testnet-10","endpoint":"wss://vector-10.kaspa.green","virtualDaaScore":"631834233"}},{"name":"schema-url","status":"ok","detail":"payment-required schema resolved","evidence":{
Diagnostic /exact : HTTP 402 (offre 402 : {"accepts":[{"amount":"20000000","asset":"KAS","extra":{"binding":"kaspa-exact-v2","finality":"accepted","payToScriptPublicKey":"000020bee817fbf708b7ad2b12530bcc99e285805ab64faeea22f6d31e2bbcb164edf9ac","paymentFlow":"upfront","profile":"standard-native","transactionEncoding":"kaspa-sdk-safe-json-v2)
GET https://demo.kaspa-x402.org/exact
Connecté au testnet-10 : wss://alpha-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Transaction de paiement signée 2026-11-24T11:27:22.395Z : tentative 21f6a62d399c7089fcc09521abcbb3dde51d01104d9015b03d48f5d4e613b581, transaction 6837e74168aa97b717b5fa9a436ae424e70faa2bd4865e058955e126ddaa4cb7, entrées b137fd8ecbd66b00e6df107876bf6e0385e00bc0521ae681a98e5f9ebbf45f93:1
2026-11-24T11:27:34.676Z réponse 503 {"error":"exact_settlement_recovery_required"} : nouvel envoi de la même requête signée dans 10 s (1/6)
2026-11-24T11:27:54.152Z réponse 503 {"error":"exact_settlement_recovery_required"} : nouvel envoi de la même requête signée dans 10 s (2/6)
2026-11-24T11:28:16.234Z réponse 503 {"error":"exact_settlement_recovery_required"} : nouvel envoi de la même requête signée dans 10 s (3/6)
2026-11-24T11:28:35.645Z réponse 503 {"error":"exact_settlement_recovery_required"} : nouvel envoi de la même requête signée dans 10 s (4/6)
2026-11-24T11:28:59.122Z réponse 503 {"error":"exact_settlement_recovery_required"} : nouvel envoi de la même requête signée dans 10 s (5/6)
2026-11-24T11:29:21.122Z réponse 503 {"error":"exact_settlement_recovery_required"} : nouvel envoi de la même requête signée dans 10 s (6/6)
Réponse à la tentative payée : HTTP 503 (2026-11-24T11:29:40.523Z)
  content-type: application/json; charset=utf-8
  corps : {"error":"exact_settlement_recovery_required"}
Échec : invalid_kaspa_settlement_response paid retry response is missing PAYMENT-RESPONSE
VERDICT : ÉCHEC
(code de sortie 1)

```

## 2026-11-24 16:32 UTC

```
$ vault-cli etat
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 632023840
Solde du propriétaire : 995.17 TKAS (7 UTXO)
Coffre : pas encore déployé

$ vault-cli deployer
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Coffre créé (cœur v0.6) : 5 TKAS à l'adresse kaspatest:pp4me74nq5xs3llwv4lxjyd6tzsst29m2q29efjqs6fm83g39r8tz4y3ufxxr
Transaction : https://tn10.kaspa.stream/transactions/de54a55966a26542e22a24d0309279ed990da9f794e465da05fa67f88ba1df7b

$ vault-cli pause 30
(pause de 30 s)

$ vault-cli etat
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
(nœud injoignable, essai 2/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Error: "réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC"
(code de sortie 1)

$ vault-cli payer 5000000
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Paiement accepté par le réseau : https://tn10.kaspa.stream/transactions/845152a01e23d66ddd9b26bb85eed08f039d4b738a00f957e792b27a9273e2f4

$ vault-cli pause 240
(pause de 240 s)

$ routeur (démo) + agent Python
Budget de l'agent : 0.26220104 TKAS disponibles, 0.485 TKAS max par paiement

=== 1. L'agent achète une donnée (0,2 TKAS) ===
Contenu : Météo du réseau Kaspa : 10 blocs/s, mempool calme, frais bas.
Payé 0.2 TKAS depuis le coffre : https://tn10.kaspa.stream/transactions/6da83d6275b8bd0fb46433ac6690403885ed5f9e08e2ecd2b08284b3ab5f3b9f

=== 2. Le vendeur demande 1 TKAS, au-dessus du plafond de 0,5 ===
Refusé avant tout paiement : prix 100000000 sompi supérieur au plafond demandé (48500000)

=== 3. Agent compromis : il contourne le logiciel et diffuse 1 TKAS directement ===
Le réseau Kaspa REFUSE la transaction : elle viole le covenant du coffre.
Réponse du nœud : REFUSÉ par le réseau : RPC Server (remote error) -> Rejected transaction bca98bd4a33061bb49678017d71d5e86d5e71bbcb33b7f6006233173876ad144: failed to verify the signature script: script ran, but verification failed

Budget restant : 0.05735951 TKAS
VERDICT : le coffre a payé ce qui était permis et le réseau a bloqué le reste.
--- journal du routeur ---

[AGENT] GET http://127.0.0.1:8402/meteo-kaspa
[VENDEUR] /meteo-kaspa : paiement requis (0.2 TKAS)
[AGENT] 402 reçu : 0.2 TKAS à payer à kaspatest:qquknj8t2nw0nctxgg3kfcqfzwpq9uj5vjsd44rgvpl3neqakdnmwy8muhgdl
[AGENT] paiement signé depuis le coffre, envoi au vendeur
[VENDEUR] autorisation valide : signée par la clé agent du coffre pour cette requête
[VENDEUR] coffre authentique : script Plafond recompilé = pièce on-chain (4.935 TKAS)
[VENDEUR] solvable : âge de la pièce 2713 ≥ délai exigé 2212 pour 0.215 TKAS
[VENDEUR] paiement accepté par le réseau : https://tn10.kaspa.stream/transactions/6da83d6275b8bd0fb46433ac6690403885ed5f9e08e2ecd2b08284b3ab5f3b9f
[AGENT] ✅ contenu reçu : « Météo du réseau Kaspa : 10 blocs/s, mempool calme, frais bas. »
[AGENT] reçu de paiement : transaction 6da83d6275b8bd0fb46433ac6690403885ed5f9e08e2ecd2b08284b3ab5f3b9f
[ROUTEUR] l'agent demande http://127.0.0.1:8402/rapport-premium

[AGENT] GET http://127.0.0.1:8402/rapport-premium
[VENDEUR] /rapport-premium : paiement requis (1 TKAS)
[AGENT] 402 reçu : 1 TKAS à payer à kaspatest:qquknj8t2nw0nctxgg3kfcqfzwpq9uj5vjsd44rgvpl3neqakdnmwy8muhgdl
[AGENT] je refuse : prix supérieur au plafond de cette requête
[ROUTEUR] démo : paiement de 1 TKAS diffusé SANS contrôle local
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)

$ vault-cli payer 45000000 --sans-verif
Connecté au testnet-10 : wss://alpha-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Paiement REFUSÉ par le réseau : RPC Server (remote error) -> Rejected transaction 42f46b37f0ca2da8d55869481a77d6ceb486e886faa67a06bc84d399e87f5a85: failed to verify the signature script: Unsatisfied lock time: locktime requirement not satisfied -- locktime is greater than the transaction locktime: 4783 > 600
(code de sortie 2)

$ vault-cli pause 90
(pause de 90 s)

$ vault-cli payer 5000000
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://proton-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Paiement accepté par le réseau : https://tn10.kaspa.stream/transactions/31256050beea873135acf84063841011f1a88914acce69c41124ac0271cbabe1

$ vault-cli etat
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 632030112
Solde du propriétaire : 990.125 TKAS (5 UTXO)
Coffre (cœur v0.6) kaspatest:pp4me74nq5xs3llwv4lxjyd6tzsst29m2q29efjqs6fm83g39r8tz4y3ufxxr : 4.655 TKAS en 1 pièce(s)
  disponible maintenant : 0.0264437 TKAS ; pire cas sur 24 h : 4.655 TKAS
  perte nette depuis la création : 0.345 TKAS (courbe promise : 0.60927474 TKAS)

$ vault-cli recuperer
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
tentative 1 : RPC Server (remote error) -> Rejected transaction 89570617fddf15bb8e18c1f87e7967700c042cade44de9ae6b93ada8c8fa0ac3: failed to verify the signature script: script units exceeded the amount committed in the input: used=100589, limit=59999 ; remplacement du paiement en attente
tentative 1 refusée : RPC Server (remote error) -> Rejected transaction 89570617fddf15bb8e18c1f87e7967700c042cade44de9ae6b93ada8c8fa0ac3: replace by fee found no double spending transaction in the mempool
tentative 2 : RPC Server (remote error) -> Rejected transaction 1f7021434f17837fac09ef071ac57e387a55a1e9d73a6d68c08ad46d70b9df53: failed to verify the signature script: script units exceeded the amount committed in the input: used=100589, limit=59999 ; remplacement du paiement en attente
tentative 2 refusée : RPC Server (remote error) -> Rejected transaction 1f7021434f17837fac09ef071ac57e387a55a1e9d73a6d68c08ad46d70b9df53: replace by fee found no double spending transaction in the mempool
tentative 3 : RPC Server (remote error) -> Rejected transaction fed14dc43ae6e3839c82529adc86468a5f5e089e867967905d353e1ba88c6aac: failed to verify the signature script: script units exceeded the amount committed in the input: used=100589, limit=59999 ; remplacement du paiement en attente
tentative 3 refusée : RPC Server (remote error) -> Rejected transaction fed14dc43ae6e3839c82529adc86468a5f5e089e867967905d353e1ba88c6aac: replace by fee found no double spending transaction in the mempool
tentative 4 : RPC Server (remote error) -> Rejected transaction 16b93ac9db69822d8154e802c1c588f912cad1bdb8e069f42b06c79c47568014: failed to verify the signature script: script units exceeded the amount committed in the input: used=100589, limit=59999 ; remplacement du paiement en attente
tentative 4 refusée : RPC Server (remote error) -> Rejected transaction 16b93ac9db69822d8154e802c1c588f912cad1bdb8e069f42b06c79c47568014: replace by fee found no double spending transaction in the mempool
tentative 5 : RPC Server (remote error) -> Rejected transaction 6307d971549a6f460fe54cf5ba94a9fb49933c59be8cd215311d47995399b920: failed to verify the signature script: script units exceeded the amount committed in the input: used=100589, limit=59999 ; remplacement du paiement en attente
tentative 5 refusée : RPC Server (remote error) -> Rejected transaction 6307d971549a6f460fe54cf5ba94a9fb49933c59be8cd215311d47995399b920: replace by fee found no double spending transaction in the mempool
tentative 6 : RPC Server (remote error) -> Rejected transaction e2d1a8c22e85f4d2a3603efbac756d8e19b9a69aac451d240e66d91cf16edaed: failed to verify the signature script: script units exceeded the amount committed in the input: used=100589, limit=59999 ; remplacement du paiement en attente
tentative 6 refusée : RPC Server (remote error) -> Rejected transaction e2d1a8c22e85f4d2a3603efbac756d8e19b9a69aac451d240e66d91cf16edaed: replace by fee found no double spending transaction in the mempool
tentative 7 : RPC Server (remote error) -> Rejected transaction 1e47662c296684473bd1d8724654877e20b01892fa29b094a8984b2beee4e00f: failed to verify the signature script: script units exceeded the amount committed in the input: used=100589, limit=59999 ; remplacement du paiement en attente
tentative 7 refusée : RPC Server (remote error) -> Rejected transaction 1e47662c296684473bd1d8724654877e20b01892fa29b094a8984b2beee4e00f: replace by fee found no double spending transaction in the mempool
tentative 8 : RPC Server (remote error) -> Rejected transaction 3017eadfc75f42746732f19ca50e797c1559b0e80c5ee66d66041cfad6f6bdfd: failed to verify the signature script: script units exceeded the amount committed in the input: used=100589, limit=59999 ; remplacement du paiement en attente
tentative 8 refusée : RPC Server (remote error) -> Rejected transaction 3017eadfc75f42746732f19ca50e797c1559b0e80c5ee66d66041cfad6f6bdfd: replace by fee found no double spending transaction in the mempool
Error: "gel incomplet : 1 pièce(s) encore dans le coffre, relancer"
(code de sortie 1)

$ vault-cli etat
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 632030648
Solde du propriétaire : 990.125 TKAS (5 UTXO)
Coffre (cœur v0.6) kaspatest:pp4me74nq5xs3llwv4lxjyd6tzsst29m2q29efjqs6fm83g39r8tz4y3ufxxr : 4.655 TKAS en 1 pièce(s)
  disponible maintenant : 0.07835893 TKAS ; pire cas sur 24 h : 4.655 TKAS
  perte nette depuis la création : 0.345 TKAS (courbe promise : 0.66118996 TKAS)

```

## 2026-11-24 16:44 UTC

```
$ vault-cli etat
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 632032752
Solde du propriétaire : 990.125 TKAS (5 UTXO)
Coffre (cœur v0.6) kaspatest:pp4me74nq5xs3llwv4lxjyd6tzsst29m2q29efjqs6fm83g39r8tz4y3ufxxr : 4.655 TKAS en 1 pièce(s)
  disponible maintenant : 0.28261714 TKAS ; pire cas sur 24 h : 4.655 TKAS
  perte nette depuis la création : 0.345 TKAS (courbe promise : 0.86544818 TKAS)

$ vault-cli recuperer
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
1 pièce(s) rapatriée(s) : 4.625 TKAS, https://tn10.kaspa.stream/transactions/89570617fddf15bb8e18c1f87e7967700c042cade44de9ae6b93ada8c8fa0ac3

$ vault-cli etat
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 632033290
Solde du propriétaire : 994.75 TKAS (6 UTXO)
Coffre : pas encore déployé

```

## 2026-11-24 16:51 UTC

```
$ vault-cli etat
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 632037675
Solde du propriétaire : 994.75 TKAS (6 UTXO)
Coffre : pas encore déployé

```

## 2026-11-25 13:47 UTC

```
$ vault-cli deployer
Connecté au testnet-10 : wss://alpha-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Coffre créé (cœur v0.6) : 5 TKAS en 4 pièce(s) à l'adresse kaspatest:ppunu6a5274nn79m3rrg0ysvqmvf69zd3p9dxnuwla5lgxll44h5cfzmcqdp2
Transaction : https://tn10.kaspa.stream/transactions/23953cad4759f4bfe36cba4189989b6361d5572a32eebbbcf4b8d6646d4b31e1

$ vault-cli ardoise-ouvrir 20000000
Ardoise chez le vendeur kaspatest:qquknj8t2nw0nctxgg3kfcqfzwpq9uj5vjsd44rgvpl3neqakdnmwy8muhgdl : dépôt 0.2 TKAS, délai 864000 blocs (~1440 min)
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Ardoise ouverte depuis le coffre : https://tn10.kaspa.stream/transactions/6c39f155b9e53bac79c60ae08949c64f85a9a2a5afc492aaf3e1646d9523d429

$ vault-cli ardoise-bon 3000000
Bon signé hors chaîne : total dû 0.03 TKAS sur 0.2 (aucune transaction)

$ vault-cli ardoise-bon 3000000
Bon signé hors chaîne : total dû 0.06 TKAS sur 0.2 (aucune transaction)

$ vault-cli ardoise-bon 4000000
Bon signé hors chaîne : total dû 0.1 TKAS sur 0.2 (aucune transaction)

$ vault-cli ardoise-clore
Connecté au testnet-10 : wss://alpha-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Ardoise close par le vendeur : 0.1 TKAS encaissés, le reste revient au propriétaire : https://tn10.kaspa.stream/transactions/a9a7e30b6c9cf175d16b1cec430798d68fb9744fe99e806bc3a534bdd9cb967c

$ vault-cli etat
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 632802705
Solde du propriétaire : 989.82 TKAS (6 UTXO)
Coffre (cœur v0.6) kaspatest:ppunu6a5274nn79m3rrg0ysvqmvf69zd3p9dxnuwla5lgxll44h5cfzmcqdp2 : 4.785 TKAS en 4 pièce(s)
  disponible maintenant : 0.64662497 TKAS ; pire cas sur 24 h : 4.785 TKAS
  perte nette depuis la création : 0.215 TKAS (courbe promise : 0.86255552 TKAS)

$ vault-cli recuperer
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
4 pièce(s) rapatriée(s) : 4.665 TKAS, https://tn10.kaspa.stream/transactions/ab9e4bcdc9e2c84201c393278cdc141503301110caff14e220a92dd1e43b2b3a

$ vault-cli etat
Connecté au testnet-10 : wss://proton-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 632802967
Solde du propriétaire : 994.485 TKAS (7 UTXO)
Coffre : pas encore déployé

```

## 2026-11-26 05:13 UTC

```
$ node tests/juge-kaspa-x402/essai-testnet.mjs
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Porte-monnaie du relais : kaspatest:qz3mjp07l8e09zrjzfwckrz0cupuu84ae70mqsu7sn6ujcnvawqwugghhl3s4 (29700000 sompi)
Diagnostic /health : HTTP 200
  {"ok":true,"enabled":true,"gateway":"kaspa-x402-testnet","releaseVersion":"1.0.1","hostedExactSettlementEnabled":true,"exactProfile":"standard-native","chainBroadcastMode":"pnn","chainEvidenceSource":"pnn","chainTrustMode":"trusted-single-source","chainEvidenceAuthorities":1}
Diagnostic /canary : HTTP 200
  {"ok":true,"enabled":true,"exactHeads":{"total":0,"available":0,"claimed":0,"unavailable":0,"retired":0},"canary":{"checkedAt":"2026-11-26T05:00:41.067Z","trigger":"scheduled","ok":false,"checks":[{"name":"kaspa-chain","status":"failed","detail":"invalid_transaction_state"},{"name":"schema-url","status":"ok","detail":"payment-required schema resolved","evidence":{"status":200}},{"name":"current-release","status":"ok","detail":"current 1.0.1 release metadata resolved","evidence":{"status":200}},{
Diagnostic /exact : HTTP 402 (offre 402 : {"accepts":[{"amount":"20000000","asset":"KAS","extra":{"binding":"kaspa-exact-v2","finality":"accepted","payToScriptPublicKey":"000020bee817fbf708b7ad2b12530bcc99e285805ab64faeea22f6d31e2bbcb164edf9ac","paymentFlow":"upfront","profile":"standard-native","transactionEncoding":"kaspa-sdk-safe-json-v2)
GET https://demo.kaspa-x402.org/exact
Connecté au testnet-10 : wss://alpha-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Transaction de paiement signée 2026-11-26T05:13:53.338Z : tentative 34b06685811c5355f95f20c571dcef349d04d444792b66f2288f11e24fc8084b, transaction df9bd0b0ff7a5b257a7d7ec5c19710aecfd51e7351d50d2a2060d56034b21f16, entrées b137fd8ecbd66b00e6df107876bf6e0385e00bc0521ae681a98e5f9ebbf45f93:1
Réponse à la tentative payée : HTTP 200 (2026-11-26T05:14:10.434Z)
  content-type: application/json; charset=utf-8
  payment-response: eyJhbW91bnQiOiIyMDAwMDAwMCIsImV4dGVuc2lvbnMiOnsia2FzcGEiOnsiZXhhY3RQcm9maWxlIjoic3RhbmRhcmQtbmF0aXZlIiwiZmluYWxpdHkiOiJhY2NlcHRlZCIsInBheW1lbnRPdXRwdXRJbmRleCI6MCwicmVxdWVzdEhhc2giOiI2M2ZhNjUzMmJmNTEzODQ3YTFjNTg0NjMyYTdhM2IzNWVlNDQ0MTM4ZWQ5NDRmNzdkYTA4NGQ3YTk1YTIwZTBmIiwidHJhbnNhY3Rpb25FbmNvZGluZyI6
  corps : {"ok":true,"network":"kaspa:testnet-10","profile":"exact","resource":"https://demo.kaspa-x402.org/exact","requestFingerprint":"63fa6532bf513847a1c584632a7a3b35ee444138ed944f77da084d7a95a20e0f","paymentIdentifier":"lamaz_relais_testnet_1795670030842","payment":{"scheme":"exact","transactionId":"df9bd0b0ff7a5b257a7d7ec5c19710aecfd51e7351d50d2a2060d56034b21f16","paymentOutputIndex":0,"finality":"accepted"}}
Réponse du vendeur : HTTP 200
Corps : {"ok":true,"network":"kaspa:testnet-10","profile":"exact","resource":"https://demo.kaspa-x402.org/exact","requestFingerprint":"63fa6532bf513847a1c584632a7a3b35ee444138ed944f77da084d7a95a20e0f","paymentIdentifier":"lamaz_relais_testnet_1795670030842","payment":{"scheme":"exact","transactionId":"df9bd0b0ff7a5b257a7d7ec5c19710aecfd51e7351d50d2a2060d56034b21f16","paymentOutputIndex":0,"finality":"acce
Règlement : success=true, transaction df9bd0b0ff7a5b257a7d7ec5c19710aecfd51e7351d50d2a2060d56034b21f16, montant 20000000 sompi, réseau kaspa:testnet-10
  https://tn10.kaspa.stream/transactions/df9bd0b0ff7a5b257a7d7ec5c19710aecfd51e7351d50d2a2060d56034b21f16
VERDICT : le vendeur public Kaspa x402 a accepté et réglé le paiement du coffre.

```

## 2026-11-26 07:58 UTC

```
$ vault-cli deployer
Connecté au testnet-10 : wss://proton-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Coffre créé (cœur v0.6) : 5 TKAS en 4 pièce(s) à l'adresse kaspatest:ppunu6a5274nn79m3rrg0ysvqmvf69zd3p9dxnuwla5lgxll44h5cfzmcqdp2
Transaction : https://tn10.kaspa.stream/transactions/8b8cc5cbd2a4c7c303fb5c6e29b186442fe1f561c8c1ec7075917cdaca351b48

$ vault-cli pause 15
(pause de 15 s)

$ vault-cli etat
Connecté au testnet-10 : wss://alpha-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 633441401
Solde du propriétaire : 989.455 TKAS (6 UTXO)
Coffre (cœur v0.6) kaspatest:ppunu6a5274nn79m3rrg0ysvqmvf69zd3p9dxnuwla5lgxll44h5cfzmcqdp2 : 5 TKAS en 4 pièce(s)
  disponible maintenant : 0.00883332 TKAS ; pire cas sur 24 h : 5 TKAS
  perte nette depuis la création : 0 TKAS (courbe promise : 0.0095 TKAS)

$ vault-cli recharger 100000000
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Coffre rechargé de 1 TKAS (pièce existante regonflée, rythme inchangé) : https://tn10.kaspa.stream/transactions/0cb18be31f3183a46cc85d3ad749b0036da6b1f8e1e576f1f101b9c078db81b9

$ vault-cli pause 15
(pause de 15 s)

$ vault-cli etat
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 633441810
Solde du propriétaire : 988.395 TKAS (4 UTXO)
Coffre (cœur v0.6) kaspatest:ppunu6a5274nn79m3rrg0ysvqmvf69zd3p9dxnuwla5lgxll44h5cfzmcqdp2 : 6 TKAS en 4 pièce(s)
  disponible maintenant : 0.02572221 TKAS ; pire cas sur 24 h : 6 TKAS
  perte nette depuis la création : 0 TKAS (courbe promise : 0.03459719 TKAS)

$ vault-cli recuperer
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
4 pièce(s) rapatriée(s) : 5.88 TKAS, https://tn10.kaspa.stream/transactions/f326e39018c2ec940f66b5090ac5c477944a1135a8699833003214b560b964f5

$ vault-cli etat
Connecté au testnet-10 : wss://alpha-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 633442148
Solde du propriétaire : 994.275 TKAS (5 UTXO)
Coffre : pas encore déployé

```

## 2026-11-26 13:18 UTC

```
$ vault-cli deployer kaspatest:qzznh6lxw7ryl5h9d9efe5e8ahrq8003ej2vc5swqednec49z8gpyk89quv6f
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Coffre créé (cœur v0.7) : 5 TKAS en 4 pièce(s) à l'adresse kaspatest:pr4zc7wyw46832lu3jda7up9xl97jgjjnatvz7helt8w5p6h37xzuvn8k3yh0
Adresse de retour (gel, retrait) : kaspatest:qzznh6lxw7ryl5h9d9efe5e8ahrq8003ej2vc5swqednec49z8gpyk89quv6f
Transaction : https://tn10.kaspa.stream/transactions/1e2e19bb37578f111918a38dfaabd0b725fe0aee52350bb849d247ff003efced

$ vault-cli pause 15
(pause de 15 s)

$ vault-cli etat
Connecté au testnet-10 : wss://alpha-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 633633800
Solde du propriétaire : 989.245 TKAS (4 UTXO)
Coffre (cœur v0.6) kaspatest:pr4zc7wyw46832lu3jda7up9xl97jgjjnatvz7helt8w5p6h37xzuvn8k3yh0 : 5 TKAS en 4 pièce(s)
  disponible maintenant : 0.00827776 TKAS ; pire cas sur 24 h : 5 TKAS
  perte nette depuis la création : 0 TKAS (courbe promise : 0.00983332 TKAS)

$ vault-cli recuperer
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
4 pièce(s) rapatriée(s) vers kaspatest:qzznh6lxw7ryl5h9d9efe5e8ahrq8003ej2vc5swqednec49z8gpyk89quv6f : 4.98358 TKAS, https://tn10.kaspa.stream/transactions/ec404c9f8ccedfd42c97c4e7d1e636473fbd89421ed86ccf0507e1eb105d2d22

$ vault-cli etat
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 633634136
Solde du propriétaire : 989.245 TKAS (4 UTXO)
Coffre : pas encore déployé

```

## 2026-11-26 14:18 UTC

```
$ vault-cli deployer
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Coffre créé (cœur v0.7) : 5 TKAS en 4 pièce(s) à l'adresse kaspatest:prexx2zf6yf6syp8hgcxrf3fzn9ygd3h6qc0nlpkgkt6c5re5mvpy6dr4gm90
Adresse de retour (gel, retrait) : kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz
Transaction : https://tn10.kaspa.stream/transactions/647815cc7525d25c297e0f2134c3addfc206cfa7e5a8e57a3bc98d32b9a9e411

$ vault-cli pause 15
(pause de 15 s)

$ vault-cli course-recharge
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
(nœud injoignable, essai 2/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://alpha-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
(attente d'une pièce prête : 270 s)
(attente d'une pièce prête : 241 s)
(attente d'une pièce prête : 209 s)
(attente d'une pièce prête : 175 s)
(attente d'une pièce prête : 141 s)
(attente d'une pièce prête : 106 s)
(attente d'une pièce prête : 77 s)
(attente d'une pièce prête : 46 s)
(attente d'une pièce prête : 15 s)
Course : paiement de l'agent (0.03 TKAS) contre rechargement de 1 TKAS, même pièce
Connecté au testnet-10 : wss://quark-10.kaspa.red/kaspa/testnet-10/wrpc/borsh
Connecté au testnet-10 : wss://alpha-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
  paiement : refusé par le nœud (RPC Server (remote error) -> Rejected transaction 890fb9ebd627f32b2a870eaa4fd4b658bcc813c6d638acf24bcf92b772273625: output (647815cc7525d25c297e0f2134c3addfc206cfa7e5a8e57a3bc98d32b9a9e411, 1) already spent by transaction 74883ce62f64c28356c8b88e21308550d84951c8dddc4bdb736f29247db7c2c8 in the mempool)
  rechargement : accepté par le nœud (https://tn10.kaspa.stream/transactions/74883ce62f64c28356c8b88e21308550d84951c8dddc4bdb736f29247db7c2c8)
  gagnant inscrit : le rechargement
[OK] course paiement/rechargement : nombre de pièces 4 → 4 (rythme inchangé), argent du propriétaire versé au coffre (rechargement gagnant)

$ vault-cli pause 15
(pause de 15 s)

$ vault-cli etat
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 633673733
Solde du propriétaire : 983.2 TKAS (4 UTXO)
Coffre (cœur v0.7) kaspatest:prexx2zf6yf6syp8hgcxrf3fzn9ygd3h6qc0nlpkgkt6c5re5mvpy6dr4gm90 : 6 TKAS en 4 pièce(s)
  disponible maintenant : 0.18318053 TKAS ; pire cas sur 24 h : 6 TKAS
  perte nette depuis la création : 0 TKAS (courbe promise : 0.23527775 TKAS)

$ vault-cli course-gel
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
(nœud injoignable, essai 2/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Course : paiement de l'agent (0.03 TKAS) contre gel du propriétaire, même pièce (1.25 TKAS)
Connecté au testnet-10 : wss://proton-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
  paiement : accepté par le nœud (https://tn10.kaspa.stream/transactions/6bafe112b406a3807952d6615759539a8179d1e09dac975344079d579419c370)
  gel : accepté par le nœud (https://tn10.kaspa.stream/transactions/e2f9e66820c5db53893c15032a061f94afdc258c009abc730b4133c107aa7d02)
  gagnant inscrit : le gel
  gel terminé : coffre déjà vide
[OK] course paiement/gel : coffre vide après gel (oui), paiement sous le plafond par achat (oui)

$ vault-cli etat
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 633674568
Solde du propriétaire : 989.18358 TKAS (8 UTXO)
Coffre (cœur v0.7) kaspatest:prexx2zf6yf6syp8hgcxrf3fzn9ygd3h6qc0nlpkgkt6c5re5mvpy6dr4gm90 : 0 TKAS en 0 pièce(s)
  disponible maintenant : 0 TKAS ; pire cas sur 24 h : 0 TKAS
  perte nette depuis la création : 6 TKAS (courbe promise : 0.293125 TKAS)

```

## 2026-11-26 14:30 UTC

```
$ vault-cli deployer
Error: "un coffre est déjà déployé"
(code de sortie 1)

$ vault-cli pause 15
(pause de 15 s)

$ vault-cli course-recharge
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://alpha-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Error: "aucune pièce du coffre ne couvre le paiement d'essai"
(code de sortie 1)

$ vault-cli course-recharge
Connecté au testnet-10 : wss://quark-10.kaspa.red/kaspa/testnet-10/wrpc/borsh
Error: "aucune pièce du coffre ne couvre le paiement d'essai"
(code de sortie 1)

$ vault-cli course-recharge
Connecté au testnet-10 : wss://proton-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Error: "aucune pièce du coffre ne couvre le paiement d'essai"
(code de sortie 1)

$ vault-cli course-gel
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://proton-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Error: "aucune pièce du coffre ne couvre le paiement d'essai"
(code de sortie 1)

$ vault-cli etat
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 633677211
Solde du propriétaire : 989.18358 TKAS (8 UTXO)
Coffre (cœur v0.7) kaspatest:prexx2zf6yf6syp8hgcxrf3fzn9ygd3h6qc0nlpkgkt6c5re5mvpy6dr4gm90 : 0 TKAS en 0 pièce(s)
  disponible maintenant : 0 TKAS ; pire cas sur 24 h : 0 TKAS
  perte nette depuis la création : 6 TKAS (courbe promise : 0.476875 TKAS)

$ vault-cli deployer
Error: "un coffre est déjà déployé"
(code de sortie 1)

$ vault-cli pause 15
(pause de 15 s)

$ vault-cli course-gel
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Error: "aucune pièce du coffre ne couvre le paiement d'essai"
(code de sortie 1)

$ vault-cli course-gel
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Error: "aucune pièce du coffre ne couvre le paiement d'essai"
(code de sortie 1)

$ vault-cli etat
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 633677635
Solde du propriétaire : 989.18358 TKAS (8 UTXO)
Coffre (cœur v0.7) kaspatest:prexx2zf6yf6syp8hgcxrf3fzn9ygd3h6qc0nlpkgkt6c5re5mvpy6dr4gm90 : 0 TKAS en 0 pièce(s)
  disponible maintenant : 0 TKAS ; pire cas sur 24 h : 0 TKAS
  perte nette depuis la création : 6 TKAS (courbe promise : 0.50618055 TKAS)

```

## 2026-11-26 14:33 UTC

```
$ vault-cli recuperer
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Error: "coffre déjà vide"
(code de sortie 1)

$ vault-cli deployer
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Coffre créé (cœur v0.7) : 5 TKAS en 4 pièce(s) à l'adresse kaspatest:prexx2zf6yf6syp8hgcxrf3fzn9ygd3h6qc0nlpkgkt6c5re5mvpy6dr4gm90
Adresse de retour (gel, retrait) : kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz
Transaction : https://tn10.kaspa.stream/transactions/277201686d801d9ab696fb21971d49fd2f43cb509c839330d55220ccd1bb4b90

$ vault-cli pause 15
(pause de 15 s)

$ vault-cli course-recharge
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
(attente d'une pièce prête : 284 s)
(attente d'une pièce prête : 254 s)
(attente d'une pièce prête : 226 s)
(attente d'une pièce prête : 194 s)
(attente d'une pièce prête : 161 s)
(attente d'une pièce prête : 127 s)
(attente d'une pièce prête : 95 s)
(attente d'une pièce prête : 60 s)
(attente d'une pièce prête : 28 s)
Course : paiement de l'agent (0.03 TKAS) contre rechargement de 1 TKAS, même pièce
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
  paiement : accepté par le nœud (https://tn10.kaspa.stream/transactions/2e525dec2f673fe71cbbb01aefe12455351cff07191880901d6c3602566859f4)
  rechargement : refusé par le nœud (RPC Server (remote error) -> Rejected transaction 3b7c16d5572089a5d0a5928e9f56db93bb08b248e49ee4a1345ea63598af9f2d: output (277201686d801d9ab696fb21971d49fd2f43cb509c839330d55220ccd1bb4b90, 0) already spent by transaction 2e525dec2f673fe71cbbb01aefe12455351cff07191880901d6c3602566859f4 in the mempool)
  gagnant inscrit : le paiement
[OK] course paiement/rechargement : nombre de pièces 4 → 4 (rythme inchangé), argent du propriétaire intact

$ vault-cli course-recharge
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Course : paiement de l'agent (0.03 TKAS) contre rechargement de 1 TKAS, même pièce
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://proton-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
  paiement : accepté par le nœud (https://tn10.kaspa.stream/transactions/aa476ceb800df1e8459549cd2ab5427da22eee81f93d4463a31c9746f48e2be8)
  rechargement : accepté par le nœud (https://tn10.kaspa.stream/transactions/9af2eab38924fa9c75a448a939b9321863de6bac1326f4598ba69a21b8b8c009)
  gagnant inscrit : le rechargement
[OK] course paiement/rechargement : nombre de pièces 4 → 4 (rythme inchangé), argent du propriétaire versé au coffre (rechargement gagnant)

$ vault-cli course-recharge
Connecté au testnet-10 : wss://alpha-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Course : paiement de l'agent (0.03 TKAS) contre rechargement de 1 TKAS, même pièce
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
  paiement : accepté par le nœud (https://tn10.kaspa.stream/transactions/9fa5345b7c1c632b2043134a0c545d159036705569ddd9b8b7b68bd90855722b)
  rechargement : refusé par le nœud (RPC Server (remote error) -> Rejected transaction 0f332d31e388c78c569271ce77821a07bae8517a2876ad753fd0fefa6d5fe465: output (277201686d801d9ab696fb21971d49fd2f43cb509c839330d55220ccd1bb4b90, 3) already spent by transaction 9fa5345b7c1c632b2043134a0c545d159036705569ddd9b8b7b68bd90855722b in the mempool)
  gagnant inscrit : le paiement
[OK] course paiement/rechargement : nombre de pièces 4 → 4 (rythme inchangé), argent du propriétaire intact

$ vault-cli course-gel
Connecté au testnet-10 : wss://alpha-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Course : paiement de l'agent (0.03 TKAS) contre gel du propriétaire, même pièce (1.25 TKAS)
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
(nœud injoignable, essai 2/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
  paiement : refusé par le nœud (RPC Server (remote error) -> Rejected transaction 19ab23517b51c6baa90b789c12b1ef1fbc4292ce9ab5017d3ac6ac46462527a1: output (277201686d801d9ab696fb21971d49fd2f43cb509c839330d55220ccd1bb4b90, 2) already spent by transaction cd6880090d3f445851d736a66881954a549537faf50fcab9f8d80a64ff8473c8 in the mempool)
  gel : accepté par le nœud (https://tn10.kaspa.stream/transactions/cd6880090d3f445851d736a66881954a549537faf50fcab9f8d80a64ff8473c8)
  gagnant inscrit : le gel
Connecté au testnet-10 : wss://proton-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
  gel terminé : coffre déjà vide
Connecté au testnet-10 : wss://alpha-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
[OK] course paiement/gel : coffre vide après gel (oui), paiement sous le plafond par achat (oui)

$ vault-cli etat
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://alpha-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 633684537
Solde du propriétaire : 988.97216 TKAS (8 UTXO)
Coffre : pas encore déployé

$ vault-cli deployer
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Coffre créé (cœur v0.7) : 5 TKAS en 4 pièce(s) à l'adresse kaspatest:prexx2zf6yf6syp8hgcxrf3fzn9ygd3h6qc0nlpkgkt6c5re5mvpy6dr4gm90
Adresse de retour (gel, retrait) : kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz
Transaction : https://tn10.kaspa.stream/transactions/c210eafc0e8129aafe12500f08542442aa60f5ada291e7cdd980c2022abdea62

$ vault-cli pause 15
(pause de 15 s)

$ vault-cli course-gel
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
(attente d'une pièce prête : 290 s)
(attente d'une pièce prête : 260 s)
(attente d'une pièce prête : 232 s)
(attente d'une pièce prête : 201 s)
(attente d'une pièce prête : 169 s)
(attente d'une pièce prête : 140 s)
(attente d'une pièce prête : 112 s)
(attente d'une pièce prête : 84 s)
(attente d'une pièce prête : 54 s)
(attente d'une pièce prête : 29 s)
Course : paiement de l'agent (0.03 TKAS) contre gel du propriétaire, même pièce (1.25 TKAS)
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://alpha-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
  paiement : accepté par le nœud (https://tn10.kaspa.stream/transactions/1a2c513d234d9ecc046ed4d613a1ef2df4c9856f6e975bee2c4c941098f73d1b)
  gel : refusé par le nœud (RPC Server (remote error) -> Rejected transaction 781836ab8e40bc6efb7d78100f5d1e1c3c5a32808141018fd841acb93f955f82: output (c210eafc0e8129aafe12500f08542442aa60f5ada291e7cdd980c2022abdea62, 3) already spent by transaction 1a2c513d234d9ecc046ed4d613a1ef2df4c9856f6e975bee2c4c941098f73d1b in the mempool)
  gagnant inscrit : le paiement
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://proton-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
4 pièce(s) rapatriée(s) vers kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz : 4.93858 TKAS, https://tn10.kaspa.stream/transactions/954b4b9e8a458b51dbae6f6dda66de237c84c840651b700a44d3147333eda638
  gel terminé : 954b4b9e8a458b51dbae6f6dda66de237c84c840651b700a44d3147333eda638
Connecté au testnet-10 : wss://alpha-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
[OK] course paiement/gel : coffre vide après gel (oui), paiement sous le plafond par achat (oui)

$ vault-cli etat
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 633688504
Solde du propriétaire : 988.88074 TKAS (11 UTXO)
Coffre : pas encore déployé

```

## 2026-11-26 17:10 UTC

```
$ node tests/juge-kaspa-x402/essai-testnet.mjs
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://alpha-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Porte-monnaie du relais : kaspatest:qz3mjp07l8e09zrjzfwckrz0cupuu84ae70mqsu7sn6ujcnvawqwugghhl3s4 (9399999 sompi)
Diagnostic /health : HTTP 200
  {"ok":true,"enabled":true,"gateway":"kaspa-x402-testnet","releaseVersion":"1.0.1","hostedExactSettlementEnabled":true,"exactProfile":"standard-native","chainBroadcastMode":"pnn","chainEvidenceSource":"pnn","chainTrustMode":"trusted-single-source","chainEvidenceAuthorities":1}
Diagnostic /canary : HTTP 200
  {"ok":true,"enabled":true,"exactHeads":{"total":0,"available":0,"claimed":0,"unavailable":0,"retired":0},"canary":{"checkedAt":"2026-11-26T17:00:54.943Z","trigger":"scheduled","ok":false,"checks":[{"name":"kaspa-chain","status":"ok","detail":"PNN chain health returned testnet-10 evidence","evidence":{"ok":true,"networkId":"testnet-10","endpoint":"wss://vector-10.kaspa.green","virtualDaaScore":"633766851"}},{"name":"schema-url","status":"ok","detail":"payment-required schema resolved","evidence":
Diagnostic /exact : HTTP 402 (offre 402 : {"accepts":[{"amount":"20000000","asset":"KAS","extra":{"binding":"kaspa-exact-v2","finality":"accepted","payToScriptPublicKey":"000020bee817fbf708b7ad2b12530bcc99e285805ab64faeea22f6d31e2bbcb164edf9ac","paymentFlow":"upfront","profile":"standard-native","transactionEncoding":"kaspa-sdk-safe-json-v2)
GET https://demo.kaspa-x402.org/exact
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://alpha-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Error: "refusé localement : aucune pièce du coffre ne couvre ce montant (coffre vide ou gelé)"
Échec : vault-cli recharger-porte-monnaie : Error: "refusé localement : aucune pièce du coffre ne couvre ce montant (coffre vide ou gelé)"
VERDICT : ÉCHEC
(code de sortie 1)

```

## 2026-11-26 17:12 UTC

```
$ vault-cli deployer
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Coffre créé (cœur v0.7) : 5 TKAS en 4 pièce(s) à l'adresse kaspatest:prexx2zf6yf6syp8hgcxrf3fzn9ygd3h6qc0nlpkgkt6c5re5mvpy6dr4gm90
Adresse de retour (gel, retrait) : kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz
Transaction : https://tn10.kaspa.stream/transactions/eff8712b8a0bee496661670377f105eb10c766099fe9cc0d4d17da4a44375eb0

$ vault-cli pause 240
(pause de 240 s)

$ node tests/juge-kaspa-x402/essai-testnet.mjs
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Porte-monnaie du relais : kaspatest:qz3mjp07l8e09zrjzfwckrz0cupuu84ae70mqsu7sn6ujcnvawqwugghhl3s4 (9399999 sompi)
Diagnostic /health : HTTP 200
  {"ok":true,"enabled":true,"gateway":"kaspa-x402-testnet","releaseVersion":"1.0.1","hostedExactSettlementEnabled":true,"exactProfile":"standard-native","chainBroadcastMode":"pnn","chainEvidenceSource":"pnn","chainTrustMode":"trusted-single-source","chainEvidenceAuthorities":1}
Diagnostic /canary : HTTP 200
  {"ok":true,"enabled":true,"exactHeads":{"total":0,"available":0,"claimed":0,"unavailable":0,"retired":0},"canary":{"checkedAt":"2026-11-26T17:15:45.077Z","trigger":"scheduled","ok":true,"checks":[{"name":"kaspa-chain","status":"ok","detail":"PNN chain health returned testnet-10 evidence","evidence":{"ok":true,"networkId":"testnet-10","endpoint":"wss://vector-10.kaspa.green","virtualDaaScore":"633775894"}},{"name":"schema-url","status":"ok","detail":"payment-required schema resolved","evidence":{
Diagnostic /exact : HTTP 402 (offre 402 : {"accepts":[{"amount":"20000000","asset":"KAS","extra":{"binding":"kaspa-exact-v2","finality":"accepted","payToScriptPublicKey":"000020bee817fbf708b7ad2b12530bcc99e285805ab64faeea22f6d31e2bbcb164edf9ac","paymentFlow":"upfront","profile":"standard-native","transactionEncoding":"kaspa-sdk-safe-json-v2)
GET https://demo.kaspa-x402.org/exact
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://alpha-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Connecté au testnet-10 : wss://alpha-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Error: "budget pas encore disponible : prochain paiement de ce montant possible dans 2775 s"
Échec : vault-cli recharger-porte-monnaie : Error: "budget pas encore disponible : prochain paiement de ce montant possible dans 2775 s"
VERDICT : ÉCHEC
(code de sortie 1)

$ vault-cli recuperer
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
4 pièce(s) rapatriée(s) vers kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz : 4.98358 TKAS, https://tn10.kaspa.stream/transactions/0be1be41754dcb06dc2cd7e44d1b18eaa800fb421d95e790f99012a5b96454d7

$ vault-cli etat
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://alpha-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 633777283
Solde du propriétaire : 988.83432 TKAS (14 UTXO)
Coffre : pas encore déployé

```

## 2026-11-26 18:10 UTC (copied from the workflow log: the run succeeded but its journal push lost a race with another commit)

```
$ vault-cli deployer
Transaction : https://tn10.kaspa.stream/transactions/5fac038bdffe6634ea6562faf7ae8d7acdff396fad7e3bafefb16aa80f398e70
$ vault-cli pause 2900
$ node tests/juge-kaspa-x402/essai-testnet.mjs
Coffre → porte-monnaie : 0.40600001 TKAS : https://tn10.kaspa.stream/transactions/158a9a0b71e9cd3e4085f919ceb571a3305ca7d3ff2e628c746089b9b2e25448
Réponse du vendeur : HTTP 200
Règlement : success=true, transaction 2f7ef089b39f98b423e44a45fb32d01a471c01e99d0aa2a3baab83ffb309f254, montant 20000000 sompi, réseau kaspa:testnet-10
  https://tn10.kaspa.stream/transactions/2f7ef089b39f98b423e44a45fb32d01a471c01e99d0aa2a3baab83ffb309f254
VERDICT : le vendeur public Kaspa x402 a accepté et réglé le paiement du coffre.
$ vault-cli recuperer
4 pièce(s) rapatriée(s) : 4.56257999 TKAS, https://tn10.kaspa.stream/transactions/251e725d6c9aaf4dd89b753bfcdc6ebb12614dbad4
```

## 2026-11-27 04:17 UTC

```
$ vault-cli deployer
Connecté au testnet-10 : wss://electron-10.kaspa.blue/kaspa/testnet-10/wrpc/borsh
Coffre créé (cœur v0.7) : 5 TKAS en 4 pièce(s) à l'adresse kaspatest:prexx2zf6yf6syp8hgcxrf3fzn9ygd3h6qc0nlpkgkt6c5re5mvpy6dr4gm90
Adresse de retour (gel, retrait) : kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz
Transaction : https://tn10.kaspa.stream/transactions/ab45dee1fdb8d418abd72e6dd28ef0c6b368e152b2b583e39e2fa81337374561

$ vault-cli pause 900
(pause de 900 s)

$ passerelle d'entreprise (démo) + agent Python + arrêt d'urgence
Agent de démonstration préparé dans /tmp/passerelle/recherche (clé de l'agent seulement)
Budget de l'agent : 0.50061108 TKAS disponibles, 0.485 TKAS max par paiement

=== 1. L'agent achète une donnée (0,2 TKAS) à travers la passerelle ===
Traceback (most recent call last):
  File "/home/runner/work/plafond/plafond/sdk/python/exemples/demo_passerelle.py", line 46, in <module>
    r = vault.fetch(f"{VENDEUR}/meteo-kaspa", max_kas=0.5)
  File "/home/runner/work/plafond/plafond/sdk/python/exemples/../kaspa_vault/__init__.py", line 132, in fetch
    raise PaiementRefuse(402, v.get("refus") or "paiement refusé")
kaspa_vault.PaiementRefuse: 402 : hors du budget du coffre : plafond par paiement ou budget disponible dépassé (disponible dans 606 s)
(code de sortie 1)
--- journal de la passerelle ---
[PASSERELLE] à l'écoute sur http://127.0.0.1:8403 : 1 agent(s), arrêts : {}
[PASSERELLE] journal vérifié : 0 ligne(s), tête 0000000000000000000000000000000000000000000000000000000000000000

[AGENT] GET http://127.0.0.1:8402/meteo-kaspa
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
[VENDEUR] /meteo-kaspa : paiement requis (0.2 TKAS)
[AGENT] 402 reçu : 0.2 TKAS à payer à kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
[AGENT] je refuse moi-même : prix hors du budget disponible de mon coffre (disponible dans 606 s)
--- vérification du journal d'audit chaîné ---
Journal intact : 3 ligne(s), chaîne continue.
Tête de chaîne (à comparer avec la copie conservée ailleurs) : 1e772cbf1bc82e5fe7ae203829f3afd8d1d517ad6e78c93ae04bd02bdd47ded7

$ vault-cli recuperer
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
4 pièce(s) rapatriée(s) vers kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz : 4.98358 TKAS, https://tn10.kaspa.stream/transactions/c1fbe9d09434afcb8b24937bd4ccc8ed4178377b456358cd861c337afa5ced77

$ vault-cli etat
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 634183145
Solde du propriétaire : 988.26047999 TKAS (16 UTXO)
Coffre : pas encore déployé

```

## 2026-11-27 04:39 UTC

```
$ vault-cli deployer
Connecté au testnet-10 : wss://electron-10.kaspa.blue/kaspa/testnet-10/wrpc/borsh
Coffre créé (cœur v0.7) : 5 TKAS en 4 pièce(s) à l'adresse kaspatest:prexx2zf6yf6syp8hgcxrf3fzn9ygd3h6qc0nlpkgkt6c5re5mvpy6dr4gm90
Adresse de retour (gel, retrait) : kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz
Transaction : https://tn10.kaspa.stream/transactions/dcfc8504a8115fa7771d3f9b4ddb787a605b6912b069be5c22213c1bdf7bc9bf

$ vault-cli pause 2000
(pause de 2000 s)

$ passerelle d'entreprise (démo) + agent Python + arrêt d'urgence
Agent de démonstration préparé dans /tmp/passerelle/recherche (clé de l'agent seulement)
Budget de l'agent : 1.10311108 TKAS disponibles, 0.485 TKAS max par paiement

=== 1. L'agent achète une donnée (0,2 TKAS) à travers la passerelle ===
Contenu : Météo du réseau Kaspa : 10 blocs/s, mempool calme, frais bas.
Payé 0.2 TKAS depuis le coffre de l'agent : https://tn10.kaspa.stream/transactions/e44af11bc22dd5ee5d2110724e12a8b841a063fd7831c80f8bb920b57ffb3195

=== 2. Le vendeur demande 1 TKAS, au-dessus du plafond de l'agent ===
Refusé avant tout paiement : prix 100000000 sompi supérieur au plafond demandé (48500000)

=== 3. Arrêt d'urgence par l'administrateur ===
Arrêt : HTTP 200 {'agent': 'recherche', 'arrete': True, 'arrets': ['recherche']}
Agent arrêté, achat refusé : 423 : agent arrêté par l'administrateur
Reprise : HTTP 200

=== 4. Journal d'audit chaîné ===
Tête du journal : {'lignes': 8, 'tete_sha256': 'c9c4ee2c43053aaa93349217e0db216b3ada2e028021a8d189e1e722d987d67d'}

VERDICT : la passerelle a payé ce qui était permis, refusé le reste, et l'arrêt d'urgence a tenu.
--- journal de la passerelle ---
[PASSERELLE] à l'écoute sur http://127.0.0.1:8403 : 1 agent(s), arrêts : {}
[PASSERELLE] journal vérifié : 0 ligne(s), tête 0000000000000000000000000000000000000000000000000000000000000000

[AGENT] GET http://127.0.0.1:8402/meteo-kaspa
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
[VENDEUR] /meteo-kaspa : paiement requis (0.2 TKAS)
[AGENT] 402 reçu : 0.2 TKAS à payer à kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz
[AGENT] paiement signé depuis le coffre, envoi au vendeur
[VENDEUR] autorisation valide : signée par la clé agent du coffre pour cette requête
[VENDEUR] coffre authentique et solvable : script Plafond recompilé = pièce on-chain
[VENDEUR] paiement accepté par le réseau : https://tn10.kaspa.stream/transactions/e44af11bc22dd5ee5d2110724e12a8b841a063fd7831c80f8bb920b57ffb3195
[AGENT] ✅ contenu reçu : « Météo du réseau Kaspa : 10 blocs/s, mempool calme, frais bas. »
[AGENT] reçu de paiement : transaction e44af11bc22dd5ee5d2110724e12a8b841a063fd7831c80f8bb920b57ffb3195

[AGENT] GET http://127.0.0.1:8402/rapport-premium
[VENDEUR] /rapport-premium : paiement requis (1 TKAS)
[AGENT] 402 reçu : 1 TKAS à payer à kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz
[AGENT] je refuse : prix supérieur au plafond de cette requête
[PASSERELLE] ARRÊT : recherche
[PASSERELLE] reprise : recherche
--- vérification du journal d'audit chaîné ---
Journal intact : 8 ligne(s), chaîne continue.
Tête de chaîne (à comparer avec la copie conservée ailleurs) : c9c4ee2c43053aaa93349217e0db216b3ada2e028021a8d189e1e722d987d67d

$ vault-cli recuperer
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
4 pièce(s) rapatriée(s) vers kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz : 4.76858 TKAS, https://tn10.kaspa.stream/transactions/00bd3995ecf737d7b3ff37e5e3e6feae7d2b1f964430086105bc834ce2a0377e

$ vault-cli etat
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 634206680
Solde du propriétaire : 988.15405999 TKAS (17 UTXO)
Coffre : pas encore déployé

```

## 2026-11-28 02:06 UTC

```
$ vault-cli etat
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://neutrino-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 634958405
Solde du propriétaire : 988.15405999 TKAS (17 UTXO)
Coffre : pas encore déployé

$ vault-cli essai-lignee
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Essai du coffre à lignée : cœur v0.9.2 (544 octets), capacité 0.5 TKAS par paiement, période 600 unités DAA
Adresse du coffre : kaspatest:prdzf6lr9uyfg6d6dm8dhzwmjf3kjcz0zcf8f5neglvfsaedaxwm2s84ymumk
Adresse de retour : kaspatest:qzewptqdk8m4gua23hgld6gl7ht9khue5x2842w3jr6ygklgrv6xkyup3jncq

== 1. Création : genèse à deux pièces ==
[OK] genèse (2 pièces, une lignée) : acceptée : https://tn10.kaspa.stream/transactions/4118270b7e00e6ac2aa12343203b1b35506cb34d21dd282e4fc93fc6b0320ea1
     frais 9000000 sompi ; masse calcul 11140 g, transitoire 4160 g, stockage 0 g ; 807.9 sompi par gramme de la plus grande
     lignée du coffre : 3760fcd7a9ca149a376627ef90a3e0a2ff2be9b1dbf19d6a23d1f18839cc130d
     pièce 0 relue sur le nœud : 3 TKAS, lignée 3760fcd7a9ca149a376627ef90a3e0a2ff2be9b1dbf19d6a23d1f18839cc130d (celle du coffre)
     pièce 1 relue sur le nœud : 3 TKAS, lignée 3760fcd7a9ca149a376627ef90a3e0a2ff2be9b1dbf19d6a23d1f18839cc130d (celle du coffre)

== 2. Sas : adresse recalculée depuis la genèse, dépôt ordinaire ==
Adresse du sas (v0.2.1, 264 octets, plafond de frais 6000000 sompi) : kaspatest:pp8u7uyd3xx6pj0flvwh5epdz6mjjc9lwa7g34964l0a280avwmn7v5c3mapg
[OK] dépôt de 2 TKAS envoyé au sas par un paiement ordinaire : https://tn10.kaspa.stream/transactions/69191e28452b7f0f120287f82c9e9c45e2529f34d0f32ead490bd0072646a752

== 3. Versement SANS clé du dépôt dans la pièce 0 ==
     versement à 1 sompi/g (4452 sompi) refusé : RPC Server (remote error) -> Rejected transaction 63ad835a5ab51715bf50daeea5be2089c23fa79afcd1b27f9f124edd20624af1: transaction 63ad835a5ab51715bf50daeea5be2089c23fa79afcd1b27f9f124edd20624af1 is not standard: transaction has 4452 fees which is under the required amount of 222600 for normalized transient mass 2226 (proportional to transaction byte size)
     versement à 2 sompi/g (8904 sompi) refusé : RPC Server (remote error) -> Rejected transaction 6441df2644956e552d348312d90d95532235546eb96869f7c2af2fbefe9103fd: transaction 6441df2644956e552d348312d90d95532235546eb96869f7c2af2fbefe9103fd is not standard: transaction has 8904 fees which is under the required amount of 222600 for normalized transient mass 2226 (proportional to transaction byte size)
     versement à 5 sompi/g (22260 sompi) refusé : RPC Server (remote error) -> Rejected transaction 5cb4d195b90cb2cd3124734937b6ec23b625ea12b993518971c30ae1c6324513: transaction 5cb4d195b90cb2cd3124734937b6ec23b625ea12b993518971c30ae1c6324513 is not standard: transaction has 22260 fees which is under the required amount of 222600 for normalized transient mass 2226 (proportional to transaction byte size)
     versement à 10 sompi/g (44520 sompi) refusé : RPC Server (remote error) -> Rejected transaction 3b0a592307f79671a0d4949d74274ee399c91818617de873f9a9b7e125728901: transaction 3b0a592307f79671a0d4949d74274ee399c91818617de873f9a9b7e125728901 is not standard: transaction has 44520 fees which is under the required amount of 222600 for normalized transient mass 2226 (proportional to transaction byte size)
     versement à 20 sompi/g (89040 sompi) refusé : RPC Server (remote error) -> Rejected transaction 47663f0fde566ceced7d77de55b487f2c5992674bd4721d1b2dfb58a2236744a: transaction 47663f0fde566ceced7d77de55b487f2c5992674bd4721d1b2dfb58a2236744a is not standard: transaction has 89040 fees which is under the required amount of 222600 for normalized transient mass 2226 (proportional to transaction byte size)
[OK] versement SANS clé (aucune signature dans la transaction) à 50 sompi/g : accepté et relayé : https://tn10.kaspa.stream/transactions/abcb253cb03284a54371f68e8834ab88025dbc8157eaedf48c166076c69d1851
     frais 222600 sompi ; masse calcul 1883 g, transitoire 4452 g, stockage 0 g ; 50.0 sompi par gramme de la plus grande
     pièce regonflée relue : 4.997774 TKAS, lignée 3760fcd7a9ca149a376627ef90a3e0a2ff2be9b1dbf19d6a23d1f18839cc130d
     prix retenu pour la suite : 50 sompi par gramme, plus une marge de moitié

== 4. Paiement de l'agent : trop tôt, puis à l'heure ==
[OK] attaque « paiement de l'agent trop tôt (pièce qui vient d'être regonflée) » : REFUSÉE par le réseau
     message du nœud : RPC Server (remote error) -> Rejected transaction bf31cd79c736efa2f670ebaecb1b5f2cc3e80d7fe2c50373a51e56ded46ed4f3: one of the transaction sequence locks conditions was not met
[OK] paiement de l'agent (0,2 TKAS au vendeur) : acceptée : https://tn10.kaspa.stream/transactions/cccc2dd7b9215de4357c3eea3e018f299fa47ae2f3661829925e2f4124ecdb42
     frais 3777075 sompi ; masse calcul 2835 g, transitoire 3620 g, stockage 51149 g ; 73.8 sompi par gramme de la plus grande
     reste relu : 2.76222925 TKAS, lignée 3760fcd7a9ca149a376627ef90a3e0a2ff2be9b1dbf19d6a23d1f18839cc130d

== 5. Retrait partiel par le propriétaire (pièce 0) ==
[OK] attaque « retrait partiel dont les frais vont plus vite que le rythme (pièce trop jeune) » : REFUSÉE par le réseau
     message du nœud : RPC Server (remote error) -> Rejected transaction a401eb4b4447c1f6e26115e2d0f8369147821b8b89feaf72bed86ca8a675ad5f: one of the transaction sequence locks conditions was not met
     frais 903075 sompi : attente exigée 11 unités DAA après la création de la pièce
[OK] retrait partiel (1 TKAS vers l'adresse de retour) : acceptée : https://tn10.kaspa.stream/transactions/2ad150d7e48bf051899c355bf029b83d06fbba19b8fea1d9c12bd84e2803feb9
     frais 903075 sompi ; masse calcul 2835 g, transitoire 3620 g, stockage 12026 g ; 75.1 sompi par gramme de la plus grande
     reste relu : 3.98874325 TKAS, lignée 3760fcd7a9ca149a376627ef90a3e0a2ff2be9b1dbf19d6a23d1f18839cc130d ; part reprise : 1 TKAS à l'adresse de retour, lignée aucune

== 6. Attaques réelles : poussière (S3), dépôt détourné, pièce de retour marquée (W10) ==
     poussière de 0.2 TKAS envoyée à l'adresse du coffre (sans lignée) : https://tn10.kaspa.stream/transactions/1776ca7db4997da51e5d90ab4c840a1d77cbfac8291daf018abda78d86349902
     second dépôt de 2 TKAS au sas : https://tn10.kaspa.stream/transactions/181cd53a0732767461b0cdc72971afdfa96538ae3f0eef50d7f27a3b9043a15a
[OK] attaque « S3 : dépôt versé dans la poussière, sortie sans lignée » : REFUSÉE par le réseau
     message du nœud : RPC Server (remote error) -> Rejected transaction 2123deb673c8c2ecc18e9f7a595cac75d6584736968aba5744a8884209369010: failed to verify the signature script: covenants error: 0 is not a valid covenant output index for input 0 with 0 authorized outputs
[OK] attaque « S3 : dépôt versé dans la poussière, sortie déclarée dans la lignée du coffre » : REFUSÉE par le réseau
     message du nœud : RPC Server (remote error) -> Rejected transaction dcf329229c07b0f1a7080edea1f114a981f9bce24a5ce2073aa639e899a18b6a: covenants error: input #0 and outputs with covenant id 3760fcd7a9ca149a376627ef90a3e0a2ff2be9b1dbf19d6a23d1f18839cc130d do not correspond to the expected genesis hashing
[OK] attaque « S3 : dépôt versé dans la poussière adoptée par une lignée neuve » : REFUSÉE par le réseau
     message du nœud : RPC Server (remote error) -> Rejected transaction 0fde06be6b375c8c1f2a919fd87dded156d018732c8af4e1c78a267f11fe23c2: failed to verify the signature script: covenants error: 0 is not a valid covenant output index for input 0 with 0 authorized outputs
[OK] attaque « l'agent paie avec la poussière, sans lignée » : REFUSÉE par le réseau
     message du nœud : RPC Server (remote error) -> Rejected transaction d61730cfb96bac70b7d1aeb54315806ae87ef6d7273b28c5875dc129b68f3359: failed to verify the signature script: covenants error: 0 is not a valid covenant output index for input 0 with 0 authorized outputs
[OK] attaque « l'agent paie avec la poussière, en déclarant la lignée du coffre » : REFUSÉE par le réseau
     message du nœud : RPC Server (remote error) -> Rejected transaction 0c99ba0b2eed0234640b38cce00b87aa7613525dd5b49051199adc880135c9c8: covenants error: input #0 and outputs with covenant id 3760fcd7a9ca149a376627ef90a3e0a2ff2be9b1dbf19d6a23d1f18839cc130d do not correspond to the expected genesis hashing
[OK] attaque « W10 : gel dont la pièce de retour naît marquée d'une lignée neuve » : REFUSÉE par le réseau
     message du nœud : RPC Server (remote error) -> Rejected transaction 774cd13b78ec0d3a86b8ddf1b18b907b3f903f1bba5f59b88aa5960cbc658913: failed to verify the signature script: script ran, but verification failed
     le second dépôt est toujours au sas : oui

== 7. Fermeture : pièces, poussière et dépôt en attente, en une transaction ==
     à fermer : 3 pièce(s) à l'adresse du coffre (dont 2 de la lignée), 1 dépôt(s) au sas
[OK] fermeture (gel de toutes les pièces et retour du dépôt, ensemble) : acceptée : https://tn10.kaspa.stream/transactions/4d0a1a9d0eb64557a84772405d9f3bfdfc04b23319615bdb9f06714a4eea94b6
     frais 1877176 sompi ; masse calcul 8950 g, transitoire 10840 g, stockage 22130 g ; 84.8 sompi par gramme de la plus grande
     après fermeture : 0 pièce(s) à l'adresse du coffre, 0 au sas
     adresse de retour : 5 pièce(s), 9.93220074 TKAS, toutes ordinaires (sans lignée) : oui
     plus aucune pièce ne porte la lignée 3760fcd7a9ca149a376627ef90a3e0a2ff2be9b1dbf19d6a23d1f18839cc130d : un dépôt tardif attendrait le propriétaire (retour seulement)

(fonds de test rendus au propriétaire de test : https://tn10.kaspa.stream/transactions/d485725fcf23a1b885674110f7d4ad77ad66abf9c979499ce1fb7900254c7edb)

VERDICT : tout s'est passé comme prévu.

$ vault-cli etat
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 634959181
Solde du propriétaire : 987.64626073 TKAS (11 UTXO)
Coffre : pas encore déployé

```

### Lecture de l'essai du 28 nov. 2026, 02:06 UTC (ajout manuel)

Premier essai du cœur v0.9.2 et du sas v0.2.1 : tout a eu le résultat attendu. Tableau des étapes,
mesures de masse et de frais, et ce que l'essai ne montre pas : `spec/essai-testnet-2026-11-28-v0.9.2.md`.
À retenir : le versement sans signature est relayé ; le nœud exige 100 sompi par gramme de masse
transitoire normalisée (222 600 sompi pour un versement) ; `maxFrais` du sas fixé à 1 000 000 sompi.

## 2026-11-28 02:46 UTC

```
$ vault-cli etat
Connecté au testnet-10 : wss://neutrino-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 634982091
Solde du propriétaire : 987.64626073 TKAS (11 UTXO)
Coffre : pas encore déployé

$ vault-cli deployer
Connecté au testnet-10 : wss://boson-10.kaspa.red/kaspa/testnet-10/wrpc/borsh
Coffre créé (cœur v0.9.2, à lignée) : 5 TKAS en 1 pièce(s) à l'adresse kaspatest:prz2mprrqq9ppuf9ps5fnteej0jlt9283twhp3t0aqse7gh4cq0ujqrhsvgfv
Une pièce : un achat à la fois ; au pire, l'agent sort un plafond d'achat d'un coup, puis au rythme du budget.
Lignée du coffre : a0f82793d2ed0f40e80a3bd3f70576bc1559c698d33da536287d925d3e7c97c1
Adresse de retour (reprise, fermeture) : kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz
Transaction : https://tn10.kaspa.stream/transactions/b9e6fb1203078d4fe8c825a0304bd38d4ac3decd7caf1f4e498dfc9f3561cfe3
Adresse de dépôt (sas), signée par le propriétaire : kaspatest:pzgscwf9tt7xvhjmp3q2wwt8ctug858rr08nv3w3deyrjlhepr5kqujlfpe00
  dépôt minimal versé automatiquement : 0.5035 TKAS

$ vault-cli sas
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Adresse de dépôt (sas) : kaspatest:pzgscwf9tt7xvhjmp3q2wwt8ctug858rr08nv3w3deyrjlhepr5kqujlfpe00
Dépôt minimal versé automatiquement : 0.5035 TKAS (en dessous, le dépôt attend le propriétaire)
Dépôts en attente : 0 (0 TKAS)
Fiche de dépôt à transmettre au payeur (il la vérifie avec `sas-verifier`) :
{"version":"coeur-v0.9.2","coffre":{"owner":"8b66653de8e1aef2335d69f963bbd781ba76b74558ccdddb0767e8e8295ea0ba","agent":"9fecfba642f66ee3e464c965668c4968de9d7a877bfe3c9b3cfe4a18363c3bb8","capacite":50000000,"periode":5143,"retour":"56b7c9b0b216da784b688960ff8d718e66314a7c89bab5148a02ea39975fd5c5"},"genese":{"txid":"b9e6fb1203078d4fe8c825a0304bd38d4ac3decd7caf1f4e498dfc9f3561cfe3","entree_txid":"0be1be41754dcb06dc2cd7e44d1b18eaa800fb421d95e790f99012a5b96454d7","entree_index":1,"valeurs":[500000000]},"lignee":"a0f82793d2ed0f40e80a3bd3f70576bc1559c698d33da536287d925d3e7c97c1","adresse_coffre":"kaspatest:prz2mprrqq9ppuf9ps5fnteej0jlt9283twhp3t0aqse7gh4cq0ujqrhsvgfv","adresse_depot":"kaspatest:pzgscwf9tt7xvhjmp3q2wwt8ctug858rr08nv3w3deyrjlhepr5kqujlfpe00","max_frais_sompi":1000000,"depot_minimal_sompi":50350000,"attestation":"1fbf4a2c9c6f85229d91a8b8663f6ae6759bb01f27fde174164d7f20893aeacd0d1d1adc00f0dda77b5953bfcd7792b48f12c9e0f6f1417ca09d5c451254035e"}

$ vault-cli sas-deposer 200000000
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Dépôt de 2 TKAS envoyé à l'adresse de dépôt kaspatest:pzgscwf9tt7xvhjmp3q2wwt8ctug858rr08nv3w3deyrjlhepr5kqujlfpe00 : https://tn10.kaspa.stream/transactions/dc508788f4d0b328540f7a89b2f3f4b8e195adc3d69ed0bae2fb6269df886f56

$ vault-cli pause 15
(pause de 15 s)

$ vault-cli sas-verser
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://electron-10.kaspa.blue/kaspa/testnet-10/wrpc/borsh
Dépôt versé dans le coffre, sans clé : https://tn10.kaspa.stream/transactions/4c62bc2a6ea4579c5b37750847ba4220aab3e3dc686e27b44605a35caed65ab5

$ vault-cli pause 90
(pause de 90 s)

$ vault-cli payer 5000000
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://neutrino-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Paiement accepté par le réseau : https://tn10.kaspa.stream/transactions/ea96f79515c7ea019687eb7dfb3784258d5ce0013227047bf3a8c50b6309aa25

$ vault-cli reprendre 100000000
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://neutrino-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
1 TKAS repris vers l'adresse de retour (frais 0.0042525 TKAS) : https://tn10.kaspa.stream/transactions/03b809f6c893dd478e4393233c380d99d3b57c755899397ff13151bd2c94d304

$ vault-cli ajouter 100000000
Connecté au testnet-10 : wss://electron-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Coffre rechargé de 1 TKAS (pièce existante regonflée, nombre de pièces inchangé) : https://tn10.kaspa.stream/transactions/a3cc44d084f669cf6cdb11829c7b0cc3bfd2818e0f0fb67c10c407210ba5266a

$ vault-cli sas-deposer 200000000
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Dépôt de 2 TKAS envoyé à l'adresse de dépôt kaspatest:pzgscwf9tt7xvhjmp3q2wwt8ctug858rr08nv3w3deyrjlhepr5kqujlfpe00 : https://tn10.kaspa.stream/transactions/41a165a77146ae355e24f29100ca22f8cfc50832fd6f228be258ae1efb277fe2

$ vault-cli pause 15
(pause de 15 s)

$ vault-cli sas
Connecté au testnet-10 : wss://electron-10.kaspa.blue/kaspa/testnet-10/wrpc/borsh
Adresse de dépôt (sas) : kaspatest:pzgscwf9tt7xvhjmp3q2wwt8ctug858rr08nv3w3deyrjlhepr5kqujlfpe00
Dépôt minimal versé automatiquement : 0.5035 TKAS (en dessous, le dépôt attend le propriétaire)
Dépôts en attente : 1 (2 TKAS)
Fiche de dépôt à transmettre au payeur (il la vérifie avec `sas-verifier`) :
{"version":"coeur-v0.9.2","coffre":{"owner":"8b66653de8e1aef2335d69f963bbd781ba76b74558ccdddb0767e8e8295ea0ba","agent":"9fecfba642f66ee3e464c965668c4968de9d7a877bfe3c9b3cfe4a18363c3bb8","capacite":50000000,"periode":5143,"retour":"56b7c9b0b216da784b688960ff8d718e66314a7c89bab5148a02ea39975fd5c5"},"genese":{"txid":"b9e6fb1203078d4fe8c825a0304bd38d4ac3decd7caf1f4e498dfc9f3561cfe3","entree_txid":"0be1be41754dcb06dc2cd7e44d1b18eaa800fb421d95e790f99012a5b96454d7","entree_index":1,"valeurs":[500000000]},"lignee":"a0f82793d2ed0f40e80a3bd3f70576bc1559c698d33da536287d925d3e7c97c1","adresse_coffre":"kaspatest:prz2mprrqq9ppuf9ps5fnteej0jlt9283twhp3t0aqse7gh4cq0ujqrhsvgfv","adresse_depot":"kaspatest:pzgscwf9tt7xvhjmp3q2wwt8ctug858rr08nv3w3deyrjlhepr5kqujlfpe00","max_frais_sompi":1000000,"depot_minimal_sompi":50350000,"attestation":"1fbf4a2c9c6f85229d91a8b8663f6ae6759bb01f27fde174164d7f20893aeacd0d1d1adc00f0dda77b5953bfcd7792b48f12c9e0f6f1417ca09d5c451254035e"}

$ vault-cli recuperer
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
2 pièce(s) et dépôt(s) renvoyés à kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz : 8.9087475 TKAS, https://tn10.kaspa.stream/transactions/9a0c702de3b223addb893d67a5b697f151a8bd95b74a49eb03ef39e34807c474
Coffre FERMÉ : sa lignée est éteinte, son adresse de dépôt ne verse plus rien. Un dépôt qui y arriverait encore attendra que vous le renvoyiez (commande `sas-retour`).

$ vault-cli etat
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 634984330
Solde du propriétaire : 987.42000823 TKAS (10 UTXO)
Coffre : pas encore déployé

```

## 2026-11-28 03:29 UTC

```
$ vault-cli etat
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 635008118
Solde du propriétaire : 987.42000823 TKAS (10 UTXO)
Coffre : pas encore déployé

$ vault-cli fermer-anciens
Connecté au testnet-10 : wss://neutrino-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
coeur-v0.7, réglages de test jusqu'au 27 nov. (4 pièces) : 0 pièce(s), 0 TKAS à l'adresse kaspatest:prexx2zf6yf6syp8hgcxrf3fzn9ygd3h6qc0nlpkgkt6c5re5mvpy6dr4gm90
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
(nœud injoignable, essai 2/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Error: "réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC"
(code de sortie 1)

$ vault-cli etat
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 635008711
Solde du propriétaire : 987.42000823 TKAS (10 UTXO)
Coffre : pas encore déployé

```

## 2026-11-28 03:38 UTC

```
$ vault-cli etat
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 635013605
Solde du propriétaire : 987.42000823 TKAS (10 UTXO)
Coffre : pas encore déployé

$ vault-cli fermer-anciens
Connecté au testnet-10 : wss://boson-10.kaspa.red/kaspa/testnet-10/wrpc/borsh
coeur-v0.7, réglages de test jusqu'au 27 nov. (4 pièces) : 0 pièce(s), 0 TKAS à l'adresse kaspatest:prexx2zf6yf6syp8hgcxrf3fzn9ygd3h6qc0nlpkgkt6c5re5mvpy6dr4gm90
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
coeur-v0.6, réglages de test jusqu'au 27 nov. (4 pièces) : 0 pièce(s), 0 TKAS à l'adresse kaspatest:ppunu6a5274nn79m3rrg0ysvqmvf69zd3p9dxnuwla5lgxll44h5cfzmcqdp2
Connecté au testnet-10 : wss://neutrino-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
coeur-v0.7, réglages de test actuels : 0 pièce(s), 0 TKAS à l'adresse kaspatest:pr2gxnfkxxghxjalz0a576unecpd4rqmdzj5fqkc3zyrmjhs02prj8zd3h86y
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
coeur-v0.6, réglages de test actuels : 0 pièce(s), 0 TKAS à l'adresse kaspatest:pp4me74nq5xs3llwv4lxjyd6tzsst29m2q29efjqs6fm83g39r8tz4y3ufxxr
0 ancien(s) coffre(s) fermé(s).

$ vault-cli etat
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 635013645
Solde du propriétaire : 987.42000823 TKAS (10 UTXO)
Coffre : pas encore déployé

```

## 2026-11-28 12:36 UTC

```
$ vault-cli etat
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 635336539
Solde du propriétaire : 987.42000823 TKAS (10 UTXO)
Coffre : pas encore déployé

$ vault-cli deployer
Connecté au testnet-10 : wss://electron-10.kaspa.blue/kaspa/testnet-10/wrpc/borsh
Coffre créé (cœur v0.9.2, à lignée) : 5 TKAS en 1 pièce(s) à l'adresse kaspatest:prz2mprrqq9ppuf9ps5fnteej0jlt9283twhp3t0aqse7gh4cq0ujqrhsvgfv
Une pièce : un achat à la fois ; au pire, l'agent sort un plafond d'achat d'un coup, puis au rythme du budget.
Lignée du coffre : b67fb948d7edc15a6684eb70f6acb881b57487c9444c44cedb3749c8e5831a5d
Adresse de retour (reprise, fermeture) : kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz
Transaction : https://tn10.kaspa.stream/transactions/b2ac60fb59f0bf2372daed671f97add9906251148a005d7f78c0183411416067
Adresse de dépôt (sas), signée par le propriétaire : kaspatest:pzmmh6xl3ct9nywpv6gr2dnxuw2n5rra32fc0hzd9cp6hctse0zcy06ndvev2
  dépôt minimal versé automatiquement : 0.5035 TKAS

$ vault-cli sas-fiche /tmp/fiche-depot.json
Fiche de dépôt écrite dans /tmp/fiche-depot.json (rien de secret : gardez-en une copie, elle sert aussi à reconstruire le coffre).

$ vault-cli sas-verifier /tmp/fiche-depot.json
ADRESSE VÉRIFIÉE : kaspatest:pzmmh6xl3ct9nywpv6gr2dnxuw2n5rra32fc0hzd9cp6hctse0zcy06ndvev2
  coffre kaspatest:prz2mprrqq9ppuf9ps5fnteej0jlt9283twhp3t0aqse7gh4cq0ujqrhsvgfv ; lignée b67fb948d7edc15a6684eb70f6acb881b57487c9444c44cedb3749c8e5831a5d
  propriétaire (clé publique, à comparer avec celle que vous connaissez) : 8b66653de8e1aef2335d69f963bbd781ba76b74558ccdddb0767e8e8295ea0ba
  pièces à la création : 1 (c'est le k de la borne) ; pièces vivantes de la lignée : 1 ; valeur : 5 KAS
  dépôt minimal versé automatiquement : 0.5035 KAS
  création du coffre : relue sur le réseau et auditée (toutes les sorties de la lignée sont au script du coffre)
  nœuds d'accord : wss://boson-10.kaspa.red/kaspa/testnet-10/wrpc/borsh, wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh

$ vault-cli recuperer
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
(nœud injoignable, essai 2/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
1 pièce(s) et dépôt(s) renvoyés à kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz : 4.985 TKAS, https://tn10.kaspa.stream/transactions/0d640f82fb21bcccca8330a2d41394308a131e0b82697c7e2dba5ad45666308e
Coffre FERMÉ : sa lignée est éteinte, son adresse de dépôt ne verse plus rien. Un dépôt qui y arriverait encore attendra que vous le renvoyiez (commande `sas-retour`).

$ vault-cli sas-verifier /tmp/fiche-depot.json
Error: "REFUSÉ : aucune pièce vivante de cette lignée à l'adresse du coffre. Le coffre est fermé (ou n'a jamais existé) : un dépôt à cette adresse ne serait versé nulle part et attendrait le propriétaire"
(code de sortie 1)

$ vault-cli etat
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://alpha-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 635338068
Solde du propriétaire : 987.37500823 TKAS (10 UTXO)
Coffre : pas encore déployé

```

## 2026-11-29 02:11 UTC

```
$ vault-cli etat
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://boson-10.kaspa.red/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 635825524
Solde du propriétaire : 987.37500823 TKAS (10 UTXO)
Coffre : pas encore déployé

$ python3 tests/essai-connexion.py (agent connecté qui paie seul)
[OK] session ouverte
[OK] mandat créé, coffre ouvert : https://tn10.kaspa.stream/transactions/6cc4e5a6f7c75fba5560531a89af7a7d861b632a47bd00aca2aaef0edaff625c
[OK] kit de connexion préparé
[OK] kit installé côté agent : Le fichier du kit (/tmp/essai-cx-vmjyybyh/kit-connexion-ag-e95a3738aa6a.json) a été effacé : il ne sert plus.
[OK] fichier du kit effacé
[OK] connexion confirmée, console sans la clé de l'agent
  (essai 1) Error: "budget pas encore disponible : prochain paiement de ce montant possible dans 23 s"
[OK] l'agent connecté paie seul (0,1 KAS) : Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
[ÉCHEC] paiement au-delà du plafond refusé par le réseau : Error: "capacité × période déborde"
  évènements : {"evenements": []}
[OK] coffre fermé, argent revenu : {"explorateur": "https://tn10.kaspa.stream/transactions/68dd5897accc0cfc9689b2eb316f5d962e8fe70474a0f7100d2bd0a3f59fb187", "transaction": "68dd5897accc0cfc9689b2eb316f5d962e8fe70474a0f7100d2bd0a3f59fb187"}

BILAN : 8/9 étapes réussies
(code de sortie 1)

$ vault-cli etat
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 635826790
Solde du propriétaire : 987.20000823 TKAS (9 UTXO)
Coffre : pas encore déployé

```

## 2026-11-29 02:19 UTC

```
$ vault-cli etat
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 635829553
Solde du propriétaire : 987.20000823 TKAS (9 UTXO)
Coffre : pas encore déployé

$ python3 tests/essai-connexion.py (agent connecté qui paie seul)
[OK] session ouverte
[OK] mandat créé, coffre ouvert : https://tn10.kaspa.stream/transactions/594c2cba358a2b0035666124fe080f8a7cc4f6d1f69866ec9ba60bfc64603bed
[OK] kit de connexion préparé
[OK] kit installé côté agent : Le fichier du kit (/tmp/essai-cx-j7k69t30/kit-connexion-ag-c21c64a793e7.json) a été effacé : il ne sert plus.
[OK] fichier du kit effacé
[OK] connexion confirmée, console sans la clé de l'agent
  (essai 1) Error: "budget pas encore disponible : prochain paiement de ce montant possible dans 48 s"
[OK] l'agent connecté paie seul (0,1 KAS) : Paiement accepté par le réseau : https://tn10.kaspa.stream/transactions/c48bd8a9cd05208d798eca27cdcf69a2f14aea769d42b0c46efb4b0c241a4c1f
[OK] paiement au-delà du plafond refusé par le réseau : Connecté au testnet-10 : wss://electron-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
  évènements : {"evenements": []}
[OK] coffre fermé, argent revenu : {"explorateur": "https://tn10.kaspa.stream/transactions/efd253f25d092c1cdd6938a27e74220eeaa429e0809aa1240f9f0beae72ab254", "transaction": "efd253f25d092c1cdd6938a27e74220eeaa429e0809aa1240f9f0beae72ab254"}

BILAN : 9/9 étapes réussies

$ vault-cli etat
Connecté au testnet-10 : wss://boson-10.kaspa.red/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 635831079
Solde du propriétaire : 986.99500823 TKAS (6 UTXO)
Coffre : pas encore déployé

```

## 2026-11-29 02:23 UTC

```
$ vault-cli etat
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 635832562
Solde du propriétaire : 986.99500823 TKAS (6 UTXO)
Coffre : pas encore déployé

$ python3 tests/essai-petits-depots.py (petits dépôts renvoyés, coffre ouvert puis fermé)
[OK] session ouverte
[OK] mandat créé, coffre ouvert : https://tn10.kaspa.stream/transactions/be4177041353181888677e71dbd6d0128c3577db8b23be066340186ad1e2eff4
[ÉCHEC] adresse de dépôt affichée : {"adresse_proprietaire": "kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz", "adresse_retour_test": null, "agents": [{"achats": 0, "connexion": {"etat": "environnement"}, "depense_periode_sompi": null, "depots_a_verser": null, "echeance": null, "exposition_immediate_sompi": null, "id": "principal", "identifiant": "9fecfba642f66ee3e464c965668c4968de9d7a877bfe3c9b3cfe4a18363c3bb8", "nom": "Agent principal", "pire_24h_sompi": null, "regles": {"budget_garanti_par_periode_sompi": 400000000, "budget_sompi": 400000000, "capital_alloue_sompi": 500000000, "depot_initial_sompi": 5

BILAN : 2/3 étapes réussies
(code de sortie 1)

$ vault-cli etat
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 635836695
Solde du propriétaire : 976.92000823 TKAS (2 UTXO)
Coffre : pas encore déployé

```

## 2026-11-29 02:32 UTC

```
$ vault-cli etat
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 635837705
Solde du propriétaire : 976.92000823 TKAS (2 UTXO)
Coffre : pas encore déployé

$ python3 tests/essai-petits-depots.py (petits dépôts renvoyés, coffre ouvert puis fermé)
[OK] session ouverte
[OK] mandat créé, coffre ouvert : https://tn10.kaspa.stream/transactions/271d706ac2c54ca92c201c6c1b6fe16533570cfb8385a832e974a7aacd6d092f
  adresses trouvées : [('.depot.adresse', 'kaspatest:pqf6m43mwxvnqxhw7ja0ct6z529rzsjd0gq4gdakspsracf5ql6pcpv7m6jzy'), ('.depot.fiche.adresse_coffre', 'kaspatest:pryxf9dtxqnrmu2aad76sj2cxy50uu42h0lszqcnmmulsummg6l2xwdmur70p'), ('.depot.fiche.adresse_depot', 'kaspatest:pqf6m43mwxvnqxhw7ja0ct6z529rzsjd0gq4gdakspsracf5ql6pcpv7m6jzy')]
[OK] adresse de dépôt affichée : kaspatest:pqf6m43mwxvnqxhw7ja0ct6z529rzsjd0gq4gdakspsracf5ql6pcpv7m6jzy
  (essai 1) 502 {"erreur": "RPC Server (remote error) -> Rejected transaction 8cd07566e8dc76eac7a4565aef2e73bb0e9f21671e09bf0dadc287481abc07b1: transaction storage mass of 1000003 is larger than max allowed size of 5
  (essai 2) 502 {"erreur": "RPC Server (remote error) -> Rejected transaction 8cd07566e8dc76eac7a4565aef2e73bb0e9f21671e09bf0dadc287481abc07b1: transaction storage mass of 1000003 is larger than max allowed size of 5
  (essai 3) 502 {"erreur": "RPC Server (remote error) -> Rejected transaction 8cd07566e8dc76eac7a4565aef2e73bb0e9f21671e09bf0dadc287481abc07b1: transaction storage mass of 1000003 is larger than max allowed size of 5
  (essai 4) 502 {"erreur": "RPC Server (remote error) -> Rejected transaction 9bd8b6e5fb6cb7974b813b8b8ca11d837685c45e7911ed21fe264df0e2fbbf40: transaction storage mass of 1000000 is larger than max allowed size of 5
  (essai 5) 502 {"erreur": "RPC Server (remote error) -> Rejected transaction 9bd8b6e5fb6cb7974b813b8b8ca11d837685c45e7911ed21fe264df0e2fbbf40: transaction storage mass of 1000000 is larger than max allowed size of 5
  (essai 6) 502 {"erreur": "RPC Server (remote error) -> Rejected transaction 8cd07566e8dc76eac7a4565aef2e73bb0e9f21671e09bf0dadc287481abc07b1: transaction storage mass of 1000003 is larger than max allowed size of 5
  (essai 7) 502 {"erreur": "RPC Server (remote error) -> Rejected transaction 8cd07566e8dc76eac7a4565aef2e73bb0e9f21671e09bf0dadc287481abc07b1: transaction storage mass of 1000003 is larger than max allowed size of 5
  (essai 8) 502 {"erreur": "RPC Server (remote error) -> Rejected transaction 8cd07566e8dc76eac7a4565aef2e73bb0e9f21671e09bf0dadc287481abc07b1: transaction storage mass of 1000003 is larger than max allowed size of 5
  (essai 9) 502 {"erreur": "RPC Server (remote error) -> Rejected transaction 9bd8b6e5fb6cb7974b813b8b8ca11d837685c45e7911ed21fe264df0e2fbbf40: transaction storage mass of 1000000 is larger than max allowed size of 5
  (essai 10) 502 {"erreur": "RPC Server (remote error) -> Rejected transaction 8cd07566e8dc76eac7a4565aef2e73bb0e9f21671e09bf0dadc287481abc07b1: transaction storage mass of 1000003 is larger than max allowed size of 5
[ÉCHEC] petit dépôt de 0,01 KAS envoyé (coffre ouvert) : {"erreur": "RPC Server (remote error) -> Rejected transaction 8cd07566e8dc76eac7a4565aef2e73bb0e9f21671e09bf0dadc287481abc07b1: transaction storage mass of 1000003 is larger than max allowed size of 500000"}
[OK] coffre fermé : https://tn10.kaspa.stream/transactions/1c4b0e9652f03895b6da4fa444ea4b3e41523d8e0670504820fc48bfdda48360
  (essai 1) 502 {"erreur": "réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC"}
  (essai 2) 502 {"erreur": "RPC Server (remote error) -> Rejected transaction 7c32d3123c340a92d27c607e32702a6b7028e5293f25fd1bc9c0ab74cb26ac64: transaction storage mass of 1000003 is larger than max allowed size of 5
  (essai 3) 502 {"erreur": "RPC Server (remote error) -> Rejected transaction 8cd07566e8dc76eac7a4565aef2e73bb0e9f21671e09bf0dadc287481abc07b1: transaction storage mass of 1000003 is larger than max allowed size of 5
  (essai 4) 502 {"erreur": "RPC Server (remote error) -> Rejected transaction 7c32d3123c340a92d27c607e32702a6b7028e5293f25fd1bc9c0ab74cb26ac64: transaction storage mass of 1000003 is larger than max allowed size of 5
  (essai 5) 502 {"erreur": "RPC Server (remote error) -> Rejected transaction 9bd8b6e5fb6cb7974b813b8b8ca11d837685c45e7911ed21fe264df0e2fbbf40: transaction storage mass of 1000000 is larger than max allowed size of 5
  (essai 6) 502 {"erreur": "RPC Server (remote error) -> Rejected transaction 8cd07566e8dc76eac7a4565aef2e73bb0e9f21671e09bf0dadc287481abc07b1: transaction storage mass of 1000003 is larger than max allowed size of 5
  (essai 7) 502 {"erreur": "RPC Server (remote error) -> Rejected transaction 7c32d3123c340a92d27c607e32702a6b7028e5293f25fd1bc9c0ab74cb26ac64: transaction storage mass of 1000003 is larger than max allowed size of 5
  (essai 8) 502 {"erreur": "RPC Server (remote error) -> Rejected transaction 9bd8b6e5fb6cb7974b813b8b8ca11d837685c45e7911ed21fe264df0e2fbbf40: transaction storage mass of 1000000 is larger than max allowed size of 5
  (essai 9) 502 {"erreur": "RPC Server (remote error) -> Rejected transaction 8cd07566e8dc76eac7a4565aef2e73bb0e9f21671e09bf0dadc287481abc07b1: transaction storage mass of 1000003 is larger than max allowed size of 5
  (essai 10) 502 {"erreur": "RPC Server (remote error) -> Rejected transaction 8cd07566e8dc76eac7a4565aef2e73bb0e9f21671e09bf0dadc287481abc07b1: transaction storage mass of 1000003 is larger than max allowed size of 5
[ÉCHEC] dépôt tardif de 0,01 KAS à l'ancienne adresse : {"erreur": "RPC Server (remote error) -> Rejected transaction 8cd07566e8dc76eac7a4565aef2e73bb0e9f21671e09bf0dadc287481abc07b1: transaction storage mass of 1000003 is larger than max allowed size of 500000"}

BILAN : 4/6 étapes réussies
(code de sortie 1)

$ vault-cli etat
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 635844780
Solde du propriétaire : 976.89000823 TKAS (3 UTXO)
Coffre : pas encore déployé

```

## 2026-11-29 03:40 UTC

```
$ vault-cli etat
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 635878253
Solde du propriétaire : 976.89000823 TKAS (3 UTXO)
Coffre : pas encore déployé

$ python3 tests/essai-connexion.py (agent connecté qui paie seul)
[OK] session ouverte
[OK] mandat créé, coffre ouvert : https://tn10.kaspa.stream/transactions/2dfa67262dd2470a9f63c3da52eadc413dbec79b4a2fa05b04bcf796a6bac5d7
  (tester 1) refus=True paiement=True 
[OK] bouton Tester : refus au-delà du plafond, petit paiement accepté : https://tn10.kaspa.stream/transactions/d99522e8e089a8e643aae97c7d2892c6ff0597b21e000611cb908c8f97e9ddc1 | REFUSÉ par le réseau : RPC Server (remote error) -> Rejected transaction 6c5fa53b12d866684dc7695237d1d4ba20603788acbf6e464b59d1b3e72909d4: failed to verify the 
[OK] kit de connexion préparé
[OK] kit installé côté agent : Le fichier du kit (/tmp/essai-cx-0ybuu8gt/kit-connexion-ag-248031dbf0cd.json) a été effacé : il ne sert plus.
[OK] fichier du kit effacé
[OK] connexion confirmée, console sans la clé de l'agent
  (essai 1) Error: "budget pas encore disponible : prochain paiement de ce montant possible dans 48 s"
[OK] l'agent connecté paie seul (0,1 KAS) : Paiement accepté par le réseau : https://tn10.kaspa.stream/transactions/686c69d680699f414965dbb4a5c50b6eeabff557f128887f116e480c7703b8da
[OK] paiement au-delà du plafond refusé par le réseau : Connecté au testnet-10 : wss://boson-10.kaspa.red/kaspa/testnet-10/wrpc/borsh
[ÉCHEC] achat de l'agent connecté retrouvé par la console (En direct) : []
[OK] coffre fermé, argent revenu : {"explorateur": "https://tn10.kaspa.stream/transactions/2f948ba0586a2e7487ee4ca9f9ffffd1983f08ad36abcb7b4f5a786dfd9d30fd", "transaction": "2f948ba0586a2e7487ee4ca9f9ffffd1983f08ad36abcb7b4f5a786dfd9d30fd"}

BILAN : 10/11 étapes réussies
(code de sortie 1)

$ vault-cli etat
Connecté au testnet-10 : wss://quark-10.kaspa.red/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 635883459
Solde du propriétaire : 976.71500823 TKAS (4 UTXO)
Coffre : pas encore déployé

```

## 2026-11-29 03:50 UTC

```
$ vault-cli etat
Connecté au testnet-10 : wss://quark-10.kaspa.red/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 635884513
Solde du propriétaire : 976.71500823 TKAS (4 UTXO)
Coffre : pas encore déployé

$ python3 tests/essai-connexion.py (agent connecté qui paie seul)
[OK] session ouverte
[OK] mandat créé, coffre ouvert : https://tn10.kaspa.stream/transactions/45d9813519dcedea6157f022fa5c6791f493287ed62125449cf7f327e48e86e5
  (tester 1) refus=True paiement=True 
[OK] bouton Tester : refus au-delà du plafond, petit paiement accepté : https://tn10.kaspa.stream/transactions/bf07f858ec6e977ff688089e74360b02d78e049c9085223cde7005bc2d8b8dce | REFUSÉ par le réseau : RPC Server (remote error) -> Rejected transaction da573041cca201f9d171f3086dbf21baf8f559f7033aac9583c5435c9519d5eb: failed to verify the 
[OK] kit de connexion préparé
[OK] kit installé côté agent : Le fichier du kit (/tmp/essai-cx-erqgoixl/kit-connexion-ag-b7a0093f3349.json) a été effacé : il ne sert plus.
[OK] fichier du kit effacé
[OK] connexion confirmée, console sans la clé de l'agent
  (essai 1) Error: "budget pas encore disponible : prochain paiement de ce montant possible dans 32 s"
[OK] l'agent connecté paie seul (0,1 KAS) : Paiement accepté par le réseau : https://tn10.kaspa.stream/transactions/dfae8f319a842efdaad1cbb869d42579362ec4a35d960f56584845cac4472ff7
[OK] paiement au-delà du plafond refusé par le réseau : Connecté au testnet-10 : wss://proton-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
[ÉCHEC] achat de l'agent connecté retrouvé par la console (En direct) : []
[OK] coffre fermé, argent revenu : {"explorateur": "https://tn10.kaspa.stream/transactions/aba716d8d4917d4c6c5aaf879150b72b594ab71a9463ccb241d8bc57912c1b88", "transaction": "aba716d8d4917d4c6c5aaf879150b72b594ab71a9463ccb241d8bc57912c1b88"}

BILAN : 10/11 étapes réussies
(code de sortie 1)

$ vault-cli etat
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 635888607
Solde du propriétaire : 976.54000823 TKAS (5 UTXO)
Coffre : pas encore déployé

```

## 2026-11-29 03:58 UTC

```
$ vault-cli etat
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
(nœud injoignable, essai 2/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Error: "réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC"
(code de sortie 1)

$ python3 tests/essai-connexion.py (agent connecté qui paie seul)
[OK] session ouverte
[OK] mandat créé, coffre ouvert : https://tn10.kaspa.stream/transactions/a55a3ce87274bbf568db3c1982bb67fe445b292b66085b22d0c854722ed91079
  (tester 1) refus=True paiement=True 
[OK] bouton Tester : refus au-delà du plafond, petit paiement accepté : https://tn10.kaspa.stream/transactions/ded31f425e3bf9662f59d4970d85a290d584098f5244476c999b1089d95e9937 | REFUSÉ par le réseau : RPC Server (remote error) -> Rejected transaction ceb03aaed142d2adab17247f1e6726c51a59599ca762260fd06ec1dbced62f9e: failed to verify the 
[OK] kit de connexion préparé
[OK] kit installé côté agent : Le fichier du kit (/tmp/essai-cx-id3ju3tm/kit-connexion-ag-c354d95c8ba4.json) a été effacé : il ne sert plus.
[OK] fichier du kit effacé
[OK] connexion confirmée, console sans la clé de l'agent
  (essai 1) Error: "budget pas encore disponible : prochain paiement de ce montant possible dans 47 s"
[OK] l'agent connecté paie seul (0,1 KAS) : Paiement accepté par le réseau : https://tn10.kaspa.stream/transactions/375f13427207bfa84fb9ea1268775e980758ca6057a381dfed91fea72c9287b1
[OK] paiement au-delà du plafond refusé par le réseau : Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
[OK] achat de l'agent connecté retrouvé par la console (En direct) : [{"frais_sompi": 0, "montant_sompi": 11500000, "txid": "375f13427207bfa84fb9ea1268775e980758ca6057a381dfed91fea72c9287b1"}]
[OK] coffre fermé, argent revenu : {"explorateur": "https://tn10.kaspa.stream/transactions/dfd0f34a7d1968db397c0616c583f36243819ca7964f7cd773d22acd4a960ecb", "transaction": "dfd0f34a7d1968db397c0616c583f36243819ca7964f7cd773d22acd4a960ecb"}

BILAN : 11/11 étapes réussies

$ vault-cli etat
Connecté au testnet-10 : wss://quark-10.kaspa.red/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 635891324
Solde du propriétaire : 976.33500823 TKAS (4 UTXO)
Coffre : pas encore déployé

```

## 2026-11-29 13:42 UTC

```
$ vault-cli etat
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 636239947
Solde du propriétaire : 976.33500823 TKAS (4 UTXO)
Coffre : pas encore déployé

$ python3 tests/essai-hors-lignee.py (KAS envoyés directement au coffre, rendus)
[OK] session ouverte
[OK] mandat créé, coffre ouvert : https://tn10.kaspa.stream/transactions/04e131d8ed66239ee1300730d726294bccb0a837c6ae08ea37124f5fbcad6666
[OK] adresse du coffre lue : kaspatest:ppwvpwyjljvvsge4p27jc88sur5uua5272f6s6r7tumsamyx9cq7ypcd3lz7d
[OK] coffre fermé : https://tn10.kaspa.stream/transactions/2af32bd33ecb5612e1fd48a3663d2133188ec30a81155f13cfdbb5d1c94da721
[OK] 1 KAS envoyé directement à l'adresse du coffre fermé (sans lignée) : https://tn10.kaspa.stream/transactions/592b8b214fdf7d1a2c5ddec537bd8c541d3fbbb6af8423ba2b01ebd628defb5a
  (renvoi 1) 200 {"explorateur": "https://tn10.kaspa.stream/transactions/7bbb44467a4e2e0795f79686b9ec514a94766552bc5202dee3ab4dba55f037ba", "ok": true, "transactions": ["7bbb44467a4e2e0795f79686b9ec514a94766552bc5202d
[OK] pièce sans lignée rendue à l'adresse de retour : https://tn10.kaspa.stream/transactions/7bbb44467a4e2e0795f79686b9ec514a94766552bc5202dee3ab4dba55f037ba

BILAN : 6/6 étapes réussies

$ vault-cli etat
Connecté au testnet-10 : wss://electron-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 636240559
Solde du propriétaire : 976.24500823 TKAS (4 UTXO)
Coffre : pas encore déployé

```

## 2026-11-29 14:04 UTC

```
$ vault-cli etat
Connecté au testnet-10 : wss://alpha-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 636253251
Solde du propriétaire : 976.24500823 TKAS (4 UTXO)
Coffre : pas encore déployé

```

- 2026-11-29 16:24 UTC · endurance n°1 · paiement OK (frais 0.0000 KAS, masse ?) · coffre ? · ANOMALIE : tableau du coffre illisible

- 2026-11-29 16:46 UTC · endurance n°2 · paiement OK (frais 0.0000 KAS, masse ?) · coffre 2.8700 KAS

- 2026-11-29 17:58 UTC · endurance n°3 · paiement OK (frais 0.0000 KAS, masse ?) · coffre 2.8050 KAS

## 2026-11-29 18:43 UTC

```
$ vault-cli deployer
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Coffre créé (cœur v0.9.2, à lignée) : 5 TKAS en 1 pièce(s) à l'adresse kaspatest:prz2mprrqq9ppuf9ps5fnteej0jlt9283twhp3t0aqse7gh4cq0ujqrhsvgfv
Une pièce : un achat à la fois ; au pire, l'agent sort un plafond d'achat d'un coup, puis au rythme du budget.
Lignée du coffre : 403a114b91560fece854a3f58b2ad8a2931ab73cabd784b0f5dd4a660ea92e10
Adresse de retour (reprise, fermeture) : kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz
Transaction : https://tn10.kaspa.stream/transactions/163aef541e574fa8373bbb6ebf7cc23c44aa50965dfe55d199c463b315e1eea1
Adresse de dépôt (sas), signée par le propriétaire : kaspatest:pqft9888znhpfdrcecmq7375f0l7k80jj9f03vpuraypgfpr78nms6r6f4pv5
  dépôt minimal versé automatiquement : 0.5035 TKAS

$ vault-cli pause 2900
(pause de 2900 s)

$ node tests/juge-kaspa-x402/essai-testnet.mjs
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Porte-monnaie du relais : kaspatest:qz3mjp07l8e09zrjzfwckrz0cupuu84ae70mqsu7sn6ujcnvawqwugghhl3s4 (29699999 sompi)
Diagnostic /health : HTTP 200
  {"ok":true,"enabled":true,"gateway":"kaspa-x402-testnet","releaseVersion":"1.0.1","hostedExactSettlementEnabled":true,"exactProfile":"standard-native","chainBroadcastMode":"pnn","chainEvidenceSource":"pnn","chainTrustMode":"trusted-single-source","chainEvidenceAuthorities":1}
Diagnostic /canary : HTTP 200
  {"ok":true,"enabled":true,"exactHeads":{"total":0,"available":0,"claimed":0,"unavailable":0,"retired":0},"canary":{"checkedAt":"2026-11-29T19:30:34.487Z","trigger":"scheduled","ok":true,"checks":[{"name":"kaspa-chain","status":"ok","detail":"PNN chain health returned testnet-10 evidence","evidence":{"ok":true,"networkId":"testnet-10","endpoint":"wss://vector-10.kaspa.green","virtualDaaScore":"636448537"}},{"name":"schema-url","status":"ok","detail":"payment-required schema resolved","evidence":{
Diagnostic /exact : HTTP 402 (offre 402 : {"accepts":[{"amount":"20000000","asset":"KAS","extra":{"binding":"kaspa-exact-v2","finality":"accepted","payToScriptPublicKey":"000020bee817fbf708b7ad2b12530bcc99e285805ab64faeea22f6d31e2bbcb164edf9ac","paymentFlow":"upfront","profile":"standard-native","transactionEncoding":"kaspa-sdk-safe-json-v2)
GET https://demo.kaspa-x402.org/exact
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://neutrino-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Transaction de paiement signée 2026-11-29T19:32:42.856Z : tentative 66d313699f4505af03ffa9ef314569d42247cc60514dbbeb9ccecce64566b574, transaction c63f50a2ef413265e706240f816be696aadb6a058dc24407705874b6b752d454, entrées 2f7ef089b39f98b423e44a45fb32d01a471c01e99d0aa2a3baab83ffb309f254:1, df9bd0b0ff7a5b257a7d7ec5c19710aecfd51e7351d50d2a2060d56034b21f16:1
Réponse à la tentative payée : HTTP 200 (2026-11-29T19:32:58.693Z)
  content-type: application/json; charset=utf-8
  payment-response: eyJhbW91bnQiOiIyMDAwMDAwMCIsImV4dGVuc2lvbnMiOnsia2FzcGEiOnsiZXhhY3RQcm9maWxlIjoic3RhbmRhcmQtbmF0aXZlIiwiZmluYWxpdHkiOiJhY2NlcHRlZCIsInBheW1lbnRPdXRwdXRJbmRleCI6MCwicmVxdWVzdEhhc2giOiI2M2ZhNjUzMmJmNTEzODQ3YTFjNTg0NjMyYTdhM2IzNWVlNDQ0MTM4ZWQ5NDRmNzdkYTA4NGQ3YTk1YTIwZTBmIiwidHJhbnNhY3Rpb25FbmNvZGluZyI6
  corps : {"ok":true,"network":"kaspa:testnet-10","profile":"exact","resource":"https://demo.kaspa-x402.org/exact","requestFingerprint":"63fa6532bf513847a1c584632a7a3b35ee444138ed944f77da084d7a95a20e0f","paymentIdentifier":"lamaz_relais_testnet_1795980737062","payment":{"scheme":"exact","transactionId":"c63f50a2ef413265e706240f816be696aadb6a058dc24407705874b6b752d454","paymentOutputIndex":0,"finality":"accepted"}}
Réponse du vendeur : HTTP 200
Corps : {"ok":true,"network":"kaspa:testnet-10","profile":"exact","resource":"https://demo.kaspa-x402.org/exact","requestFingerprint":"63fa6532bf513847a1c584632a7a3b35ee444138ed944f77da084d7a95a20e0f","paymentIdentifier":"lamaz_relais_testnet_1795980737062","payment":{"scheme":"exact","transactionId":"c63f50a2ef413265e706240f816be696aadb6a058dc24407705874b6b752d454","paymentOutputIndex":0,"finality":"acce
Règlement : success=true, transaction c63f50a2ef413265e706240f816be696aadb6a058dc24407705874b6b752d454, montant 20000000 sompi, réseau kaspa:testnet-10
  https://tn10.kaspa.stream/transactions/c63f50a2ef413265e706240f816be696aadb6a058dc24407705874b6b752d454
VERDICT : le vendeur public Kaspa x402 a accepté et réglé le paiement du coffre.

$ vault-cli recuperer
Connecté au testnet-10 : wss://alpha-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
1 pièce(s) et dépôt(s) renvoyés à kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz : 4.985 TKAS, https://tn10.kaspa.stream/transactions/3b1619033acdb884c624b7ff9145fbbda76cfc7e3b93434e491030146a4386a5
Coffre FERMÉ : sa lignée est éteinte, son adresse de dépôt ne verse plus rien. Un dépôt qui y arriverait encore attendra que vous le renvoyiez (commande `sas-retour`).

```

- 2026-11-29 19:34 UTC · endurance n°4 · paiement OK (frais 0.0000 KAS, masse ?) · coupure : même transaction, un seul paiement · coffre 2.6850 KAS

- 2026-11-29 19:51 UTC · endurance n°5 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 2.6200 KAS

- 2026-11-29 20:04 UTC · endurance n°6 · paiement OK (frais 0.0150 KAS, masse 2841) · dépôt versé · coffre 3.5515 KAS

- 2026-11-29 20:59 UTC · endurance n°7 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 3.4865 KAS

- 2026-11-29 21:58 UTC · endurance n°8 · paiement OK (frais 0.0150 KAS, masse 2841) · coupure : même transaction, un seul paiement · coffre 3.3665 KAS

- 2026-11-29 22:58 UTC · endurance n°9 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 3.3015 KAS

- 2026-11-29 23:56 UTC · endurance n°10 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 3.2365 KAS

- 2026-11-30 01:30 UTC · endurance n°11 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 3.1715 KAS

- 2026-11-30 03:15 UTC · endurance n°12 · paiement OK (frais 0.0150 KAS, masse 2841) · coupure : arrêt après l'acceptation du paiement : pas de reprise · dépôt versé · coffre 4.0480 KAS

- 2026-11-30 04:34 UTC · endurance n°13 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 3.9830 KAS

- 2026-11-30 06:30 UTC · endurance n°14 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 3.9180 KAS

- 2026-11-30 08:56 UTC · endurance n°15 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 3.8530 KAS

- 2026-11-30 10:35 UTC · endurance n°16 · paiement OK (frais 0.0150 KAS, masse 2841) · coupure : même transaction, un seul paiement · coffre 3.7330 KAS

- 2026-11-30 12:17 UTC · endurance n°17 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 3.6680 KAS

- 2026-11-30 13:44 UTC · endurance n°18 · paiement OK (frais 0.0150 KAS, masse 2841) · dépôt versé · coffre 4.5995 KAS

- 2026-11-30 15:20 UTC · endurance n°19 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 4.5345 KAS

- 2026-11-30 17:15 UTC · endurance n°20 · paiement OK (frais 0.0150 KAS, masse 2841) · coupure : paiement impossible · coffre 4.4695 KAS

- 2026-11-30 18:18 UTC · endurance n°21 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 4.4045 KAS

- 2026-11-30 20:12 UTC · endurance n°22 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 4.3395 KAS

- 2026-11-30 20:59 UTC · endurance n°23 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 4.2745 KAS

- 2026-11-30 22:13 UTC · endurance n°24 · paiement OK (frais 0.0150 KAS, masse 2841) · coupure : même transaction, un seul paiement · dépôt versé · coffre 5.1510 KAS

- 2026-11-30 23:23 UTC · endurance n°25 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 5.0860 KAS

- 2026-12-01 01:59 UTC · endurance n°26 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 5.0210 KAS

- 2026-12-01 04:14 UTC · endurance n°27 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 4.9560 KAS

- 2026-12-01 06:34 UTC · endurance n°28 · paiement OK (frais 0.0150 KAS, masse 2841) · coupure : arrêt après l'acceptation du paiement : pas de reprise · coffre 4.8360 KAS

- 2026-12-01 09:54 UTC · endurance n°29 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 4.7710 KAS

- 2026-12-01 12:25 UTC · endurance n°30 · paiement OK (frais 0.0150 KAS, masse 2841) · dépôt versé · coffre 5.7025 KAS

- 2026-12-01 15:26 UTC · endurance n°31 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 5.6375 KAS

- 2026-12-01 18:09 UTC · endurance n°32 · paiement OK (frais 0.0150 KAS, masse ?) · coupure : même transaction, un seul paiement · coffre 5.5175 KAS

- 2026-12-01 20:14 UTC · endurance n°33 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 5.4525 KAS

- 2026-12-01 22:06 UTC · endurance n°34 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 5.3875 KAS

- 2026-12-01 23:55 UTC · endurance n°35 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 5.3225 KAS

- 2026-12-02 02:24 UTC · endurance n°36 · paiement OK (frais 0.0150 KAS, masse 2841) · coupure : même transaction, un seul paiement · dépôt versé · coffre 6.1990 KAS

- 2026-12-02 05:19 UTC · endurance n°37 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 6.1340 KAS

- 2026-12-02 08:38 UTC · endurance n°38 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 6.0690 KAS

- 2026-12-02 11:25 UTC · endurance n°39 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 6.0040 KAS

- 2026-12-02 14:24 UTC · endurance n°40 · paiement OK (frais 0.0150 KAS, masse 2841) · coupure : même transaction, un seul paiement · coffre 5.8840 KAS

- 2026-12-02 17:11 UTC · endurance n°41 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 5.8190 KAS

- 2026-12-02 19:12 UTC · endurance n°42 · paiement OK (frais ?, masse ?) · dépôt versé · coffre 6.8155 KAS

- 2026-12-02 21:17 UTC · endurance n°43 · paiement OK (frais ?, masse ?) · coffre 6.7505 KAS

- 2026-12-02 23:06 UTC · endurance n°44 · paiement OK (frais 0.0150 KAS, masse 2841) · coupure : arrêt après l'acceptation du paiement : pas de reprise · coffre 6.5655 KAS

- 2026-12-03 01:09 UTC · endurance n°45 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 6.5005 KAS

- 2026-12-03 03:47 UTC · endurance n°46 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 6.4355 KAS

- 2026-12-03 06:34 UTC · endurance n°47 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 6.3705 KAS

- 2026-12-03 09:56 UTC · endurance n°48 · paiement OK (frais 0.0150 KAS, masse 2841) · coupure : même transaction, un seul paiement · dépôt versé · coffre 7.2470 KAS

- 2026-12-03 12:32 UTC · endurance n°49 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 7.1820 KAS

- 2026-12-03 15:43 UTC · endurance n°50 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 7.1170 KAS

- 2026-12-03 20:08 UTC · endurance n°51 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 7.0520 KAS

- 2026-12-03 22:03 UTC · endurance n°52 · paiement OK (frais 0.0150 KAS, masse 2841) · coupure : même transaction, un seul paiement · coffre 6.9320 KAS

- 2026-12-03 23:57 UTC · endurance n°53 · paiement OK (frais ?, masse ?) · coffre 6.9320 KAS

- 2026-12-04 02:30 UTC · endurance n°54 · paiement OK (frais 0.0150 KAS, masse 2841) · dépôt versé · coffre 7.7985 KAS

- 2026-12-04 04:29 UTC · endurance n°55 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 7.7335 KAS

- 2026-12-04 06:13 UTC · endurance n°56 · paiement OK (frais 0.0150 KAS, masse 2841) · coupure : même transaction, un seul paiement · coffre 7.6135 KAS

- 2026-12-04 07:40 UTC · endurance n°57 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 7.5485 KAS

- 2026-12-04 09:24 UTC · endurance n°58 · paiement OK (frais ?, masse ?) · coffre 7.5485 KAS

- 2026-12-04 11:11 UTC · endurance n°59 · paiement OK (frais ?, masse ?) · coffre 7.4835 KAS

- 2026-12-04 15:23 UTC · endurance n°60 · paiement non fait · coupure : arrêt après l'acceptation du paiement : pas de reprise · coffre 7.4835 KAS · ANOMALIE : paiement dans les bornes refusé par le réseau : 5d0011 is already in the mempool (transaction 25c8d0a20f05ef6e056f31578442676fe7fb9457b3aa91c6723401655f5d0011 gardée : relancer la même demande la rediffusera ou constatera son inscription, sans signer de second paiement)
Connecté au testnet-10 : wss://quark-10.kaspa.red/kaspa/testnet-10/wrpc/borsh ; un paiement en cours traîne d'un passage précédent : [{"requete": "payer:203969c8eb54dcf9e166422364e009138202f25464a0dad468607f19e41db367b7ac:5000000", "txid": "25c8d0a20f05ef6e056f31578442676fe7fb9457b3aa91c6723401655f5d0011", "entree": "cb4d494a4f4bb2a44ec2291a38d7548eddb5d8ca78cd50e0652e7c ; dépôt non envoyé au sas : 502 {"erreur": "réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC"}

- 2026-12-04 17:16 UTC · endurance n°61 · paiement OK (frais ?, masse ?) · coffre 7.4835 KAS

- 2026-12-04 19:26 UTC · endurance n°62 · paiement OK (frais ?, masse ?) · coffre 7.4185 KAS

- 2026-12-04 21:00 UTC · endurance n°63 · paiement OK (frais 0.0150 KAS, masse ?) · coffre 7.2885 KAS

- 2026-12-04 22:00 UTC · endurance n°64 · paiement OK (frais 0.0150 KAS, masse ?) · coupure : même transaction, un seul paiement · coffre 7.1685 KAS

- 2026-12-04 23:05 UTC · endurance n°65 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 7.1035 KAS

- 2026-12-05 00:04 UTC · endurance n°66 · paiement OK (frais 0.0150 KAS, masse 2841) · dépôt versé · coffre 8.0350 KAS

- 2026-12-05 01:38 UTC · endurance n°67 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 7.9700 KAS

- 2026-12-05 03:12 UTC · endurance n°68 · paiement OK (frais 0.0150 KAS, masse 2841) · coupure : même transaction, un seul paiement · coffre 7.8500 KAS

- 2026-12-05 04:17 UTC · endurance n°69 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 7.7850 KAS

- 2026-12-05 05:23 UTC · endurance n°70 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 7.7200 KAS

- 2026-12-05 07:26 UTC · endurance n°71 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 7.6550 KAS

- 2026-12-05 09:04 UTC · endurance n°72 · paiement OK (frais 0.0150 KAS, masse 2841) · coupure : même transaction, un seul paiement · dépôt versé · coffre 8.5315 KAS

- 2026-12-05 10:06 UTC · endurance n°73 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 8.4665 KAS

- 2026-12-05 11:05 UTC · endurance n°74 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 8.4015 KAS

- 2026-12-05 12:01 UTC · endurance n°75 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 8.3365 KAS

- 2026-12-05 13:17 UTC · endurance n°76 · paiement OK (frais 0.0150 KAS, masse 2841) · coupure : arrêt après l'acceptation du paiement : pas de reprise · coffre 8.2165 KAS

- 2026-12-05 14:22 UTC · endurance n°77 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 8.1515 KAS

- 2026-12-05 15:57 UTC · endurance n°78 · paiement OK (frais 0.0150 KAS, masse 2841) · dépôt versé · coffre 9.0830 KAS

- 2026-12-05 17:00 UTC · endurance n°79 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 9.0180 KAS

- 2026-12-05 17:57 UTC · endurance n°80 · paiement OK (frais 0.0150 KAS, masse 2841) · coupure : même transaction, un seul paiement · coffre 8.8980 KAS

- 2026-12-05 19:05 UTC · endurance n°81 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 8.8330 KAS

- 2026-12-05 20:05 UTC · endurance n°82 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 8.7680 KAS

- 2026-12-05 20:59 UTC · endurance n°83 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 8.7030 KAS

- 2026-12-05 21:57 UTC · endurance n°84 · paiement OK (frais 0.0150 KAS, masse 2841) · coupure : même transaction, un seul paiement · dépôt versé · coffre 9.5795 KAS

- 2026-12-05 22:56 UTC · endurance n°85 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 9.5145 KAS

- 2026-12-05 23:54 UTC · endurance n°86 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 9.4495 KAS

- 2026-12-06 01:26 UTC · endurance n°87 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 9.3845 KAS

- 2026-12-06 03:01 UTC · endurance n°88 · paiement OK (frais 0.0150 KAS, masse 2841) · coupure : même transaction, un seul paiement · coffre 9.2645 KAS

- 2026-12-06 04:09 UTC · endurance n°89 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 9.1995 KAS

- 2026-12-06 05:16 UTC · endurance n°90 · paiement OK (frais 0.0150 KAS, masse 2841) · dépôt versé · coffre 10.1310 KAS

- 2026-12-06 06:11 UTC · endurance n°91 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 10.0660 KAS

- 2026-12-06 07:26 UTC · endurance n°92 · paiement OK (frais 0.0150 KAS, masse 2841) · coupure : arrêt après l'acceptation du paiement : pas de reprise · coffre 9.9460 KAS

- 2026-12-06 09:02 UTC · endurance n°93 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 9.8810 KAS

- 2026-12-06 10:03 UTC · endurance n°94 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 9.8160 KAS

- 2026-12-06 11:01 UTC · endurance n°95 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 9.7510 KAS

- 2026-12-06 11:58 UTC · endurance n°96 · paiement OK (frais 0.0150 KAS, masse 2841) · coupure : paiement impossible · dépôt versé · coffre 10.6825 KAS

- 2026-12-06 13:12 UTC · endurance n°97 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 10.6175 KAS

- 2026-12-06 14:14 UTC · endurance n°98 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 10.5525 KAS

- 2026-12-06 15:00 UTC · endurance n°99 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 10.4875 KAS

- 2026-12-06 15:57 UTC · endurance n°100 · paiement OK (frais 0.0150 KAS, masse 2841) · coupure : paiement impossible · coffre 10.4225 KAS

- 2026-12-06 16:59 UTC · endurance n°101 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 10.3575 KAS

- 2026-12-06 17:56 UTC · endurance n°102 · paiement OK (frais 0.0150 KAS, masse 2841) · dépôt versé · coffre 11.2890 KAS

- 2026-12-06 19:04 UTC · endurance n°103 · paiement OK (frais 0.0150 KAS, masse 2841) · coffre 11.2240 KAS

- 2026-12-06 20:04 UTC · endurance n°104 · fermeture faite · coffre 11.2240 KAS

## 2026-12-13 17:10 UTC

```
$ vault-cli deployer
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://boson-10.kaspa.red/kaspa/testnet-10/wrpc/borsh
Error: "solde du propriétaire insuffisant : 3.12126873 TKAS, il en faut 5.015"
(code de sortie 1)

$ vault-cli pause 2900
(pause de 2900 s)

$ node tests/juge-kaspa-x402/essai-testnet.mjs
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Porte-monnaie du relais : kaspatest:qz3mjp07l8e09zrjzfwckrz0cupuu84ae70mqsu7sn6ujcnvawqwugghhl3s4 (9099997 sompi)
Diagnostic /health : HTTP 200
  {"ok":true,"enabled":true,"gateway":"kaspa-x402-testnet","releaseVersion":"1.0.1","hostedExactSettlementEnabled":true,"exactProfile":"standard-native","chainBroadcastMode":"pnn","chainEvidenceSource":"pnn","chainTrustMode":"trusted-single-source","chainEvidenceAuthorities":1}
Diagnostic /canary : HTTP 200
  {"ok":true,"enabled":true,"exactHeads":{"total":0,"available":0,"claimed":0,"unavailable":0,"retired":0},"canary":{"checkedAt":"2026-12-13T17:45:44.135Z","trigger":"scheduled","ok":false,"checks":[{"name":"kaspa-chain","status":"ok","detail":"PNN chain health returned testnet-10 evidence","evidence":{"ok":true,"networkId":"testnet-10","endpoint":"wss://vector-10.kaspa.green","virtualDaaScore":"648478051"}},{"name":"schema-url","status":"ok","detail":"payment-required schema resolved","evidence":
Diagnostic /exact : HTTP 402 (offre 402 : {"accepts":[{"amount":"20000000","asset":"KAS","extra":{"binding":"kaspa-exact-v2","finality":"accepted","payToScriptPublicKey":"000020bee817fbf708b7ad2b12530bcc99e285805ab64faeea22f6d31e2bbcb164edf9ac","paymentFlow":"upfront","profile":"standard-native","transactionEncoding":"kaspa-sdk-safe-json-v2)
GET https://demo.kaspa-x402.org/exact
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
(nœud injoignable, essai 2/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Error: "réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC"
Échec : vault-cli recharger-porte-monnaie : Error: "réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC"
VERDICT : ÉCHEC
(code de sortie 1)

$ vault-cli recuperer
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
(nœud injoignable, essai 2/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Error: "réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC"
(code de sortie 1)

```

## 2026-12-13 18:07 UTC

```
$ vault-cli etat
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 648491601
Solde du propriétaire : 974.87126873 TKAS (9766 UTXO)
Coffre : pas encore déployé

$ node tests/juge-kaspa-x402/essai-testnet.mjs
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Porte-monnaie du relais : kaspatest:qz3mjp07l8e09zrjzfwckrz0cupuu84ae70mqsu7sn6ujcnvawqwugghhl3s4 (9099997 sompi)
Diagnostic /health : HTTP 200
  {"ok":true,"enabled":true,"gateway":"kaspa-x402-testnet","releaseVersion":"1.0.1","hostedExactSettlementEnabled":true,"exactProfile":"standard-native","chainBroadcastMode":"pnn","chainEvidenceSource":"pnn","chainTrustMode":"trusted-single-source","chainEvidenceAuthorities":1}
Diagnostic /canary : HTTP 200
  {"ok":true,"enabled":true,"exactHeads":{"total":0,"available":0,"claimed":0,"unavailable":0,"retired":0},"canary":{"checkedAt":"2026-12-13T18:00:37.995Z","trigger":"scheduled","ok":false,"checks":[{"name":"kaspa-chain","status":"ok","detail":"PNN chain health returned testnet-10 evidence","evidence":{"ok":true,"networkId":"testnet-10","endpoint":"wss://vector-10.kaspa.green","virtualDaaScore":"648487098"}},{"name":"schema-url","status":"ok","detail":"payment-required schema resolved","evidence":
Diagnostic /exact : HTTP 402 (offre 402 : {"accepts":[{"amount":"20000000","asset":"KAS","extra":{"binding":"kaspa-exact-v2","finality":"accepted","payToScriptPublicKey":"000020bee817fbf708b7ad2b12530bcc99e285805ab64faeea22f6d31e2bbcb164edf9ac","paymentFlow":"upfront","profile":"standard-native","transactionEncoding":"kaspa-sdk-safe-json-v2)
GET https://demo.kaspa-x402.org/exact
Connecté au testnet-10 : wss://electron-10.kaspa.blue/kaspa/testnet-10/wrpc/borsh
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://electron-10.kaspa.blue/kaspa/testnet-10/wrpc/borsh
Error: "refusé localement : aucune pièce du coffre ne couvre ce montant (coffre vide ou gelé)"
Échec : vault-cli recharger-porte-monnaie : Error: "refusé localement : aucune pièce du coffre ne couvre ce montant (coffre vide ou gelé)"
VERDICT : ÉCHEC
(code de sortie 1)

```

## 2026-12-13 18:28 UTC

```
$ vault-cli etat
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 648504108
Solde du propriétaire : 974.87126873 TKAS (9766 UTXO)
Coffre : pas encore déployé

$ vault-cli regrouper 3
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Regroupement 1/3 : 80 pièces → 8.87161673 TKAS, transaction https://tn10.kaspa.stream/transactions/ea35fa49ff717d41d0eaee908ae5e21d5ee7e4ae7b632a2638b6724f67648216
Error: RpcSubsystem("Rejected transaction 09fa76a9dbe9a4ef9d4556a5512d065dedb3690d1397085b07ebe61728483cbf: output (a0c5c4e3127ad213ff2bc475de90410bd8233a3c579319304fbc9b45aa535fac, 1) already spent by transaction ea35fa49ff717d41d0eaee908ae5e21d5ee7e4ae7b632a2638b6724f67648216 in the mempool")
(code de sortie 1)

$ vault-cli pause 60
(pause de 60 s)

$ vault-cli deployer
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Coffre créé (cœur v0.9.2, à lignée) : 5 TKAS en 1 pièce(s) à l'adresse kaspatest:prz2mprrqq9ppuf9ps5fnteej0jlt9283twhp3t0aqse7gh4cq0ujqrhsvgfv
Une pièce : un achat à la fois ; au pire, l'agent sort un plafond d'achat d'un coup, puis au rythme du budget.
Lignée du coffre : c0a9accd725106f8896b6bfe1fd72ee2a0433d279f17af24c0b8edb1ecc2dc1c
Adresse de retour (reprise, fermeture) : kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz
Transaction : https://tn10.kaspa.stream/transactions/558528a29f139cbcbaa40d3e5360d8cf9f777bf96b8d76e2f0ba43051269e6eb
Adresse de dépôt (sas), signée par le propriétaire : kaspatest:prcv4w2ya6w4wrfx7l9kcdyug3ea6ryw5zjgxpngnx9ss5vjme97q86ce9v4g
  dépôt minimal versé automatiquement : 0.5035 TKAS

$ vault-cli pause 60
(pause de 60 s)

$ node tests/juge-kaspa-x402/essai-testnet.mjs
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Porte-monnaie du relais : kaspatest:qz3mjp07l8e09zrjzfwckrz0cupuu84ae70mqsu7sn6ujcnvawqwugghhl3s4 (9099997 sompi)
Diagnostic /health : HTTP 200
  {"ok":true,"enabled":true,"gateway":"kaspa-x402-testnet","releaseVersion":"1.0.1","hostedExactSettlementEnabled":true,"exactProfile":"standard-native","chainBroadcastMode":"pnn","chainEvidenceSource":"pnn","chainTrustMode":"trusted-single-source","chainEvidenceAuthorities":1}
Diagnostic /canary : HTTP 200
  {"ok":true,"enabled":true,"exactHeads":{"total":0,"available":0,"claimed":0,"unavailable":0,"retired":0},"canary":{"checkedAt":"2026-12-13T18:30:43.687Z","trigger":"scheduled","ok":false,"checks":[{"name":"kaspa-chain","status":"ok","detail":"PNN chain health returned testnet-10 evidence","evidence":{"ok":true,"networkId":"testnet-10","endpoint":"wss://vector-10.kaspa.green","virtualDaaScore":"648505252"}},{"name":"schema-url","status":"ok","detail":"payment-required schema resolved","evidence":
Diagnostic /exact : HTTP 402 (offre 402 : {"accepts":[{"amount":"20000000","asset":"KAS","extra":{"binding":"kaspa-exact-v2","finality":"accepted","payToScriptPublicKey":"000020bee817fbf708b7ad2b12530bcc99e285805ab64faeea22f6d31e2bbcb164edf9ac","paymentFlow":"upfront","profile":"standard-native","transactionEncoding":"kaspa-sdk-safe-json-v2)
GET https://demo.kaspa-x402.org/exact
Connecté au testnet-10 : wss://boson-10.kaspa.red/kaspa/testnet-10/wrpc/borsh
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Coffre → porte-monnaie : 0.11500003 TKAS : https://tn10.kaspa.stream/transactions/81aa68084b8c03e40ef43d5a708a32f0a7d2b2a1bf7e7d97f7fcdc9630b5e3d9
Recharge du porte-monnaie depuis le coffre : 0.11500003 TKAS, transaction 81aa68084b8c03e40ef43d5a708a32f0a7d2b2a1bf7e7d97f7fcdc9630b5e3d9
  https://tn10.kaspa.stream/transactions/81aa68084b8c03e40ef43d5a708a32f0a7d2b2a1bf7e7d97f7fcdc9630b5e3d9
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Transaction de paiement signée 2026-12-13T18:31:51.708Z : tentative 12dd582f3fbfbc2bd05d85ea211a59b99eb1e517ff784a72201a034fb20efeda, transaction 744a9193a85e8dccd3fed848c490a55b0927725aa9e553649fba2b19118dcbf7, entrées c63f50a2ef413265e706240f816be696aadb6a058dc24407705874b6b752d454:1, 81aa68084b8c03e40ef43d5a708a32f0a7d2b2a1bf7e7d97f7fcdc9630b5e3d9:0
Réponse à la tentative payée : HTTP 200 (2026-12-13T18:32:04.482Z)
  content-type: application/json; charset=utf-8
  payment-response: eyJhbW91bnQiOiIyMDAwMDAwMCIsImV4dGVuc2lvbnMiOnsia2FzcGEiOnsiZXhhY3RQcm9maWxlIjoic3RhbmRhcmQtbmF0aXZlIiwiZmluYWxpdHkiOiJhY2NlcHRlZCIsInBheW1lbnRPdXRwdXRJbmRleCI6MCwicmVxdWVzdEhhc2giOiI2M2ZhNjUzMmJmNTEzODQ3YTFjNTg0NjMyYTdhM2IzNWVlNDQ0MTM4ZWQ5NDRmNzdkYTA4NGQ3YTk1YTIwZTBmIiwidHJhbnNhY3Rpb25FbmNvZGluZyI6
  corps : {"ok":true,"network":"kaspa:testnet-10","profile":"exact","resource":"https://demo.kaspa-x402.org/exact","requestFingerprint":"63fa6532bf513847a1c584632a7a3b35ee444138ed944f77da084d7a95a20e0f","paymentIdentifier":"lamaz_relais_testnet_1797186655683","payment":{"scheme":"exact","transactionId":"744a9193a85e8dccd3fed848c490a55b0927725aa9e553649fba2b19118dcbf7","paymentOutputIndex":0,"finality":"accepted"}}
Réponse du vendeur : HTTP 200
Corps : {"ok":true,"network":"kaspa:testnet-10","profile":"exact","resource":"https://demo.kaspa-x402.org/exact","requestFingerprint":"63fa6532bf513847a1c584632a7a3b35ee444138ed944f77da084d7a95a20e0f","paymentIdentifier":"lamaz_relais_testnet_1797186655683","payment":{"scheme":"exact","transactionId":"744a9193a85e8dccd3fed848c490a55b0927725aa9e553649fba2b19118dcbf7","paymentOutputIndex":0,"finality":"acce
Règlement : success=true, transaction 744a9193a85e8dccd3fed848c490a55b0927725aa9e553649fba2b19118dcbf7, montant 20000000 sompi, réseau kaspa:testnet-10
  https://tn10.kaspa.stream/transactions/744a9193a85e8dccd3fed848c490a55b0927725aa9e553649fba2b19118dcbf7
VERDICT : le vendeur public Kaspa x402 a accepté et réglé le paiement du coffre.

$ vault-cli recuperer
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
1 pièce(s) et dépôt(s) renvoyés à kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz : 4.85499997 TKAS, https://tn10.kaspa.stream/transactions/b62012d61b094b0269c929ba8815c100966a07a778ed71102c9067118c72722f
Coffre FERMÉ : sa lignée est éteinte, son adresse de dépôt ne verse plus rien. Un dépôt qui y arriverait encore attendra que vous le renvoyiez (commande `sas-retour`).
À la même adresse, hors du coffre : 1 pièce(s) de 1 autre(s) lignée(s) (5 KAS) : c'est l'argent de celui qui les a créées, la fermeture n'y touche pas.

$ vault-cli etat
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 648506689
Solde du propriétaire : 974.4616167 TKAS (9688 UTXO)
Coffre : pas encore déployé

```

## 2026-12-15 03:05 UTC

```
$ vault-cli etat
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 649678217
Solde du propriétaire : 974.2916167 TKAS (9690 UTXO)
Coffre : pas encore déployé

$ vault-cli regrouper 5
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Regroupement 1/5 : 80 pièces → 15.9919647 TKAS, transaction https://tn10.kaspa.stream/transactions/ec576a25555dad97ceea2e740494755d3e17032119c3c02eaae6cd742bb8ce3f
Regroupement 2/5 : 80 pièces → 7.750348 TKAS, transaction https://tn10.kaspa.stream/transactions/473c9615babb16990293ad73d3c2505fb2a1bb02b4a8a1b814e0e3acc8e3661d
Regroupement 3/5 : 80 pièces → 7.750348 TKAS, transaction https://tn10.kaspa.stream/transactions/96da7c5a27b093dee8b2d57fa05422d280226687ebb7c1ead8700060344d2132
Regroupement 4/5 : 80 pièces → 7.750348 TKAS, transaction https://tn10.kaspa.stream/transactions/0614fed6f79364700d28b9452ce19a1c394c6ee8051601d5610fa6b30f376012
Regroupement 5/5 : 80 pièces → 38.9430087 TKAS, transaction https://tn10.kaspa.stream/transactions/1f7607ebbd3ac16d836bb14d12c2343c27ed1afb1504037b45c4ed84ce7736c7

$ vault-cli pause 60
(pause de 60 s)

$ vault-cli deployer --agent-pub a9a290105422ae5efb35febe0da6e43617e704e83959b90634ade456e125301e --etat testnet/etat-essai-cle-publique.json
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Coffre créé (cœur v0.9.2, à lignée) : 5 TKAS en 1 pièce(s) à l'adresse kaspatest:pphc6cq995nhu3g4vya882ud5stqxjqpssrpjtlt5sw5uxy54t3wzmsjkzp2w
Une pièce : un achat à la fois ; au pire, l'agent sort un plafond d'achat d'un coup, puis au rythme du budget.
Lignée du coffre : 06a7c87b3f9c7df65c1b78b1cb0e7623bc571ac93e5b20365248c00a1c52fb22
Adresse de retour (reprise, fermeture) : kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz
Transaction : https://tn10.kaspa.stream/transactions/8f70956cadcd37ac15bf81ead73e502a9b1cc652f85240d04eb6c052f7b6a918
Adresse de dépôt (sas), signée par le propriétaire : kaspatest:prssclmshdaccaauvkqetcv46v8u4az9fewwhftmjhtpv8d0dv7zza57dzpfu
  dépôt minimal versé automatiquement : 0.5035 TKAS

$ vault-cli pause 30
(pause de 30 s)

$ vault-cli etat --agent-pub a9a290105422ae5efb35febe0da6e43617e704e83959b90634ade456e125301e --etat testnet/etat-essai-cle-publique.json
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 649679389
Solde du propriétaire : 927.9533567 TKAS (9294 UTXO)
Coffre (cœur v0.9.2, à lignée) kaspatest:pphc6cq995nhu3g4vya882ud5stqxjqpssrpjtlt5sw5uxy54t3wzmsjkzp2w : 5 TKAS en 1 pièce(s)
  lignée : 06a7c87b3f9c7df65c1b78b1cb0e7623bc571ac93e5b20365248c00a1c52fb22 ; pièces d'un tiers à la même adresse (hors budget) : 0 (0 TKAS)
  disponible maintenant : 0.03295741 TKAS ; pire cas sur 24 h : 5 TKAS
  perte nette depuis la création : 0 TKAS (courbe promise : 0.0349018 TKAS)

$ vault-cli recuperer --agent-pub a9a290105422ae5efb35febe0da6e43617e704e83959b90634ade456e125301e --etat testnet/etat-essai-cle-publique.json
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
1 pièce(s) et dépôt(s) renvoyés à kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz : 4.985 TKAS, https://tn10.kaspa.stream/transactions/2b85c2d619949b27f1c6455ef5681ad861e715733bb9be31e7f05825911004e1
Coffre FERMÉ : sa lignée est éteinte, son adresse de dépôt ne verse plus rien. Un dépôt qui y arriverait encore attendra que vous le renvoyiez (commande `sas-retour`).

$ vault-cli etat
Connecté au testnet-10 : wss://electron-10.kaspa.blue/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 649679585
Solde du propriétaire : 932.9383567 TKAS (9295 UTXO)
Coffre : pas encore déployé

```

## 2026-12-15 03:25 UTC

```
$ vault-cli deployer --agent-pub 6a426b7a7a0fc77065a3d38bf3360efa497beccbbfd978e5b3a26aedf7031636 --destinataire kaspatest:qzlx8m0n5wn8h67z9ya0xnr9rus4hs0wdd53zlg80nrmkdep3asvcuftqtxzq --etat testnet/etat-repetition-a.json
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Coffre créé (cœur v0.11, à lignée) : 5 TKAS en 1 pièce(s) à l'adresse kaspatest:prg80n42pe2uprt7pecf2g09n7ne334nx4l7q4w7sw4r8czxfpm977fy62rk3
Destinataire imposé par le réseau (seul bénéficiaire possible de l'agent) : kaspatest:qzlx8m0n5wn8h67z9ya0xnr9rus4hs0wdd53zlg80nrmkdep3asvcuftqtxzq
Une pièce : un achat à la fois ; au pire, l'agent sort un plafond d'achat d'un coup, puis au rythme du budget.
Lignée du coffre : 8a2bb0042eda525b363a8b45f619c12759ed14086df1fc116ed486fc1a527cbf
Adresse de retour (reprise, fermeture) : kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz
Transaction : https://tn10.kaspa.stream/transactions/8e4034c95fc77643f9fb214172fd042ea0dd255cbf2dd042bcd136ea4fd0ab20
Adresse de dépôt (sas), signée par le propriétaire : kaspatest:prf2vt0yy8zveulxxl3wzd84duzdz27llrfktmxm07exxy9r29kpvgyme3awn
  dépôt minimal versé automatiquement : 0.5035 TKAS

$ vault-cli pause 30
(pause de 30 s)

$ vault-cli etat --agent-pub 6a426b7a7a0fc77065a3d38bf3360efa497beccbbfd978e5b3a26aedf7031636 --etat testnet/etat-repetition-a.json
Connecté au testnet-10 : wss://alpha-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 649690669
Solde du propriétaire : 929.1083567 TKAS (9306 UTXO)
Coffre (cœur v0.11, à lignée, destinataire imposé) kaspatest:prg80n42pe2uprt7pecf2g09n7ne334nx4l7q4w7sw4r8czxfpm977fy62rk3 : 5 TKAS en 1 pièce(s)
  destinataire imposé par le réseau (cœur v0.11 ; frais de chaque paiement au plus le quart du paiement) : kaspatest:qzlx8m0n5wn8h67z9ya0xnr9rus4hs0wdd53zlg80nrmkdep3asvcuftqtxzq
  lignée : 8a2bb0042eda525b363a8b45f619c12759ed14086df1fc116ed486fc1a527cbf ; pièces d'un tiers à la même adresse (hors budget) : 0 (0 TKAS)
  disponible maintenant : 0.03363795 TKAS ; pire cas sur 24 h : 5 TKAS
  perte nette depuis la création : 0 TKAS (courbe promise : 0.03470736 TKAS)

$ vault-cli coffre-script --agent-pub 6a426b7a7a0fc77065a3d38bf3360efa497beccbbfd978e5b3a26aedf7031636 --etat testnet/etat-repetition-a.json
{
  "address": "kaspatest:prg80n42pe2uprt7pecf2g09n7ne334nx4l7q4w7sw4r8czxfpm977fy62rk3",
  "agent_xonly": "6a426b7a7a0fc77065a3d38bf3360efa497beccbbfd978e5b3a26aedf7031636",
  "cap_per_payment_sompi": 50000000,
  "lineage": "8a2bb0042eda525b363a8b45f619c12759ed14086df1fc116ed486fc1a527cbf",
  "owner_xonly": "8b66653de8e1aef2335d69f963bbd781ba76b74558ccdddb0767e8e8295ea0ba",
  "redeem_script_hex": "76046d66d856876375768201419d7576206a426b7a7a0fc77065a3d38bf3360efa497beccbbfd978e5b3a26aedf7031636ac690217140500000000019f0480f0fa0208ffffffffffffff7f02171496a19a69b3519cb4529c9a69b9bf51c378876900c3788791692000000000000000000000000000000000000000000000000000000000000000002083604d89ca91e1aec74b663b70a3480bc8af16339ea44f0e30354ab124de0b357887916300c3aa2083604d89ca91e1aec74b663b70a3480bc8af16339ea44f0e30354ab124de0b358769b9be51c29400c29476549500c2a16900d5527987697568b9cb519cb900cc519c9a69b9be51c294760480f0fa02a16976021714950480f0fa029351940480f0fa02967600050000000001a569b17575757551677604c9cea155876375768201419d7576208b66653de8e1aef2335d69f963bbd781ba76b74558ccdddb0767e8e8295ea0baac69b976b49f6976bf78be2000000000000000000000000000000000000000000000000000000000000000005379c3537987635379cb519c547900cc55799c9a695379c252799f63b3519cb4529c9a6951c3aa2056b7c9b0b216da784b688960ff8d718e66314a7c89bab5148a02ea39975fd5c5876951d57887697800c29451c294760480f0fa02a1690217140500000000019f0480f0fa0208ffffffffffffff7f02171496a19a6976021714950480f0fa029351940480f0fa02967600050000000001a569b17568675379c3aa2056b7c9b0b216da784b688960ff8d718e66314a7c89bab5148a02ea39975fd5c587695379c252790480f0fa0294a2695379cb009c695379d578876968757575757551677604e9bc8920876375b976b49f690480f0fa0200a06976c378bf876976c278be0480f0fa0293a26976cb519c7800cc52799c9a697551676a686868",
  "refill_period_daa": 5143,
  "return_address": "kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz"
}

```

## 2026-12-15 03:28 UTC

```
$ vault-cli etat --agent-pub 6a426b7a7a0fc77065a3d38bf3360efa497beccbbfd978e5b3a26aedf7031636 --etat testnet/etat-repetition-a.json
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 649691792
Solde du propriétaire : 929.3083567 TKAS (9308 UTXO)
Coffre (cœur v0.11, à lignée, destinataire imposé) kaspatest:prg80n42pe2uprt7pecf2g09n7ne334nx4l7q4w7sw4r8czxfpm977fy62rk3 : 5 TKAS en 1 pièce(s)
  destinataire imposé par le réseau (cœur v0.11 ; frais de chaque paiement au plus le quart du paiement) : kaspatest:qzlx8m0n5wn8h67z9ya0xnr9rus4hs0wdd53zlg80nrmkdep3asvcuftqtxzq
  lignée : 8a2bb0042eda525b363a8b45f619c12759ed14086df1fc116ed486fc1a527cbf ; pièces d'un tiers à la même adresse (hors budget) : 0 (0 TKAS)
  disponible maintenant : 0.14417655 TKAS ; pire cas sur 24 h : 5 TKAS
  perte nette depuis la création : 0 TKAS (courbe promise : 0.14524596 TKAS)

$ vault-cli recuperer --agent-pub 6a426b7a7a0fc77065a3d38bf3360efa497beccbbfd978e5b3a26aedf7031636 --etat testnet/etat-repetition-a.json
Connecté au testnet-10 : wss://alpha-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
1 pièce(s) et dépôt(s) renvoyés à kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz : 4.985 TKAS, https://tn10.kaspa.stream/transactions/ffbe3560ab99c14f9be165e0379bb5ba111c9a271c5b883a0f42cee6516f9990
Coffre FERMÉ : sa lignée est éteinte, son adresse de dépôt ne verse plus rien. Un dépôt qui y arriverait encore attendra que vous le renvoyiez (commande `sas-retour`).

$ vault-cli etat
Connecté au testnet-10 : wss://alpha-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 649691980
Solde du propriétaire : 934.2933567 TKAS (9309 UTXO)
Coffre : pas encore déployé

```

## 2026-12-15 03:45 UTC

```
$ vault-cli deployer --destinataire kaspatest:qzlx8m0n5wn8h67z9ya0xnr9rus4hs0wdd53zlg80nrmkdep3asvcuftqtxzq --etat testnet/etat-exemple-v011.json
Connecté au testnet-10 : wss://proton-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Coffre créé (cœur v0.11, à lignée) : 5 TKAS en 1 pièce(s) à l'adresse kaspatest:pp0cpjkmrdtrj38cv4yeh7eyude27adfwxfsnd77upwf6ksce4qtvkru52c84
Destinataire imposé par le réseau (seul bénéficiaire possible de l'agent) : kaspatest:qzlx8m0n5wn8h67z9ya0xnr9rus4hs0wdd53zlg80nrmkdep3asvcuftqtxzq
Une pièce : un achat à la fois ; au pire, l'agent sort un plafond d'achat d'un coup, puis au rythme du budget.
Lignée du coffre : 4850d45dae136b3d899c324daaaec01a8b51f7ad6b7b244b8f178b9f507c29f4
Adresse de retour (reprise, fermeture) : kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz
Transaction : https://tn10.kaspa.stream/transactions/d139a752d28cf7d815afe52cb5b29cbca98d1718de3e7cce80b3264bc5fb6000
Adresse de dépôt (sas), signée par le propriétaire : kaspatest:pqr5k5ercwwtltnhed7g5jqg9dmztx2pnnjcrwxam0yc7v3ndj3usmwkt0gv4
  dépôt minimal versé automatiquement : 0.5035 TKAS

$ vault-cli pause 240
(pause de 240 s)

$ vault-cli coffre-script --etat testnet/etat-exemple-v011.json
{
  "address": "kaspatest:pp0cpjkmrdtrj38cv4yeh7eyude27adfwxfsnd77upwf6ksce4qtvkru52c84",
  "agent_xonly": "9fecfba642f66ee3e464c965668c4968de9d7a877bfe3c9b3cfe4a18363c3bb8",
  "cap_per_payment_sompi": 50000000,
  "lineage": "4850d45dae136b3d899c324daaaec01a8b51f7ad6b7b244b8f178b9f507c29f4",
  "owner_xonly": "8b66653de8e1aef2335d69f963bbd781ba76b74558ccdddb0767e8e8295ea0ba",
  "redeem_script_hex": "76046d66d856876375768201419d7576209fecfba642f66ee3e464c965668c4968de9d7a877bfe3c9b3cfe4a18363c3bb8ac690217140500000000019f0480f0fa0208ffffffffffffff7f02171496a19a69b3519cb4529c9a69b9bf51c378876900c3788791692000000000000000000000000000000000000000000000000000000000000000002083604d89ca91e1aec74b663b70a3480bc8af16339ea44f0e30354ab124de0b357887916300c3aa2083604d89ca91e1aec74b663b70a3480bc8af16339ea44f0e30354ab124de0b358769b9be51c29400c29476549500c2a16900d5527987697568b9cb519cb900cc519c9a69b9be51c294760480f0fa02a16976021714950480f0fa029351940480f0fa02967600050000000001a569b17575757551677604c9cea155876375768201419d7576208b66653de8e1aef2335d69f963bbd781ba76b74558ccdddb0767e8e8295ea0baac69b976b49f6976bf78be2000000000000000000000000000000000000000000000000000000000000000005379c3537987635379cb519c547900cc55799c9a695379c252799f63b3519cb4529c9a6951c3aa2056b7c9b0b216da784b688960ff8d718e66314a7c89bab5148a02ea39975fd5c5876951d57887697800c29451c294760480f0fa02a1690217140500000000019f0480f0fa0208ffffffffffffff7f02171496a19a6976021714950480f0fa029351940480f0fa02967600050000000001a569b17568675379c3aa2056b7c9b0b216da784b688960ff8d718e66314a7c89bab5148a02ea39975fd5c587695379c252790480f0fa0294a2695379cb009c695379d578876968757575757551677604e9bc8920876375b976b49f690480f0fa0200a06976c378bf876976c278be0480f0fa0293a26976cb519c7800cc52799c9a697551676a686868",
  "refill_period_daa": 5143,
  "return_address": "kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz"
}

$ vault-cli payer 10000000 --vers kaspatest:qzlx8m0n5wn8h67z9ya0xnr9rus4hs0wdd53zlg80nrmkdep3asvcuftqtxzq --etat testnet/etat-exemple-v011.json
Connecté au testnet-10 : wss://proton-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Paiement accepté par le réseau : https://tn10.kaspa.stream/transactions/bcc666b82afc61fdc2e0dff1437fa50ca02e9acb4c0a4d697daaab82a8ae6b2d

$ vault-cli pause 30
(pause de 30 s)

$ vault-cli etat --etat testnet/etat-exemple-v011.json
Connecté au testnet-10 : wss://alpha-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 649704753
Solde du propriétaire : 930.7633567 TKAS (9323 UTXO)
Coffre (cœur v0.11, à lignée, destinataire imposé) kaspatest:pp0cpjkmrdtrj38cv4yeh7eyude27adfwxfsnd77upwf6ksce4qtvkru52c84 : 4.885 TKAS en 1 pièce(s)
  destinataire imposé par le réseau (cœur v0.11 ; frais de chaque paiement au plus le quart du paiement) : kaspatest:qzlx8m0n5wn8h67z9ya0xnr9rus4hs0wdd53zlg80nrmkdep3asvcuftqtxzq
  lignée : 4850d45dae136b3d899c324daaaec01a8b51f7ad6b7b244b8f178b9f507c29f4 ; pièces d'un tiers à la même adresse (hors budget) : 0 (0 TKAS)
  disponible maintenant : 0.03461014 TKAS ; pire cas sur 24 h : 4.885 TKAS
  perte nette depuis la création : 0.115 TKAS (courbe promise : 0.27075636 TKAS)

$ vault-cli recuperer --etat testnet/etat-exemple-v011.json
Connecté au testnet-10 : wss://alpha-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
1 pièce(s) et dépôt(s) renvoyés à kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz : 4.87 TKAS, https://tn10.kaspa.stream/transactions/545f775ab9abdd1c589c520653fb9710ff28c84f707d3a3378ab03f466f06edf
Coffre FERMÉ : sa lignée est éteinte, son adresse de dépôt ne verse plus rien. Un dépôt qui y arriverait encore attendra que vous le renvoyiez (commande `sas-retour`).

```

## 2026-12-15 12:36 UTC

```
$ vault-cli deployer --agent-pub fcc0a26c442ce9ecf9378bc8b4fba74478d06caa6d8c332a35fb5c48faa48de1 --destinataire kaspatest:qpnmlyxx4nnq6fgnj4zulg8qe87uj5fp508kj6tja3xcd0ux9fgcxz05vjkv3 --etat testnet/etat-essai-a.json
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
(nœud injoignable, essai 2/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Coffre créé (cœur v0.11, à lignée) : 5 TKAS en 1 pièce(s) à l'adresse kaspatest:prgakdwt7ylx0ltgfsdr95kwvfxtfumqmkpz3gpq77yrt5j08zsuz9zqfyldh
Destinataire imposé par le réseau (seul bénéficiaire possible de l'agent) : kaspatest:qpnmlyxx4nnq6fgnj4zulg8qe87uj5fp508kj6tja3xcd0ux9fgcxz05vjkv3
Une pièce : un achat à la fois ; au pire, l'agent sort un plafond d'achat d'un coup, puis au rythme du budget.
Lignée du coffre : e8938bef6a03efa223307dfbf02ec8cedee0e12a46f228954a6200caadfc81eb
Adresse de retour (reprise, fermeture) : kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz
Transaction : https://tn10.kaspa.stream/transactions/3ad3c74cb660278dbb360e3af894fd0d4106de1c8822a1adf16ffeb89e6e9425
Adresse de dépôt (sas), signée par le propriétaire : kaspatest:pre60sm5mvknrvff8s9pkg9zlryyjllglak58s6lw7zezdr0626vzz8qtvzc6
  dépôt minimal versé automatiquement : 0.5035 TKAS

$ vault-cli deployer --agent-pub fcc0a26c442ce9ecf9378bc8b4fba74478d06caa6d8c332a35fb5c48faa48de1 --destinataire kaspatest:qze0r5lf2qsxdwjffqgv09djzcespa6fugx3qknschmpm8dpat6nsfexlt8m5 --etat testnet/etat-essai-b.json
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Error: "solde du propriétaire insuffisant : 3.0733567 TKAS, il en faut 5.015"
(code de sortie 1)

$ vault-cli pause 90
(pause de 90 s)

$ vault-cli ajouter 3500000000 --agent-pub fcc0a26c442ce9ecf9378bc8b4fba74478d06caa6d8c332a35fb5c48faa48de1 --etat testnet/etat-essai-a.json
Connecté au testnet-10 : wss://alpha-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Error: "solde du propriétaire insuffisant : 3.0733567 TKAS, il en faut 35.015"
(code de sortie 1)

$ vault-cli ajouter 3500000000 --agent-pub fcc0a26c442ce9ecf9378bc8b4fba74478d06caa6d8c332a35fb5c48faa48de1 --etat testnet/etat-essai-b.json
Error: "aucun coffre déployé"
(code de sortie 1)

$ vault-cli pause 60
(pause de 60 s)

$ vault-cli etat --agent-pub fcc0a26c442ce9ecf9378bc8b4fba74478d06caa6d8c332a35fb5c48faa48de1 --etat testnet/etat-essai-a.json
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://alpha-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 650022994
Solde du propriétaire : 943.6733567 TKAS (9456 UTXO)
Coffre (cœur v0.11, à lignée, destinataire imposé) kaspatest:prgakdwt7ylx0ltgfsdr95kwvfxtfumqmkpz3gpq77yrt5j08zsuz9zqfyldh : 5 TKAS en 1 pièce(s)
  destinataire imposé par le réseau (cœur v0.11 ; frais de chaque paiement au plus le quart du paiement) : kaspatest:qpnmlyxx4nnq6fgnj4zulg8qe87uj5fp508kj6tja3xcd0ux9fgcxz05vjkv3
  lignée : e8938bef6a03efa223307dfbf02ec8cedee0e12a46f228954a6200caadfc81eb ; pièces d'un tiers à la même adresse (hors budget) : 0 (0 TKAS)
  disponible maintenant : 0.17363406 TKAS ; pire cas sur 24 h : 5 TKAS
  perte nette depuis la création : 0 TKAS (courbe promise : 0.17567567 TKAS)

$ vault-cli etat --agent-pub fcc0a26c442ce9ecf9378bc8b4fba74478d06caa6d8c332a35fb5c48faa48de1 --etat testnet/etat-essai-b.json
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 650023022
Solde du propriétaire : 943.6733567 TKAS (9456 UTXO)
Coffre : pas encore déployé

$ vault-cli coffre-script --agent-pub fcc0a26c442ce9ecf9378bc8b4fba74478d06caa6d8c332a35fb5c48faa48de1 --etat testnet/etat-essai-a.json
{
  "address": "kaspatest:prgakdwt7ylx0ltgfsdr95kwvfxtfumqmkpz3gpq77yrt5j08zsuz9zqfyldh",
  "agent_xonly": "fcc0a26c442ce9ecf9378bc8b4fba74478d06caa6d8c332a35fb5c48faa48de1",
  "cap_per_payment_sompi": 50000000,
  "lineage": "e8938bef6a03efa223307dfbf02ec8cedee0e12a46f228954a6200caadfc81eb",
  "owner_xonly": "8b66653de8e1aef2335d69f963bbd781ba76b74558ccdddb0767e8e8295ea0ba",
  "redeem_script_hex": "76046d66d856876375768201419d757620fcc0a26c442ce9ecf9378bc8b4fba74478d06caa6d8c332a35fb5c48faa48de1ac690217140500000000019f0480f0fa0208ffffffffffffff7f02171496a19a69b3519cb4529c9a69b9bf51c378876900c378879169200000000000000000000000000000000000000000000000000000000000000000204f92ec713bf634f16ec04dca5470b6cc5c9292bb7a68b6fdf2bdce865043fe057887916300c3aa204f92ec713bf634f16ec04dca5470b6cc5c9292bb7a68b6fdf2bdce865043fe058769b9be51c29400c29476549500c2a16900d5527987697568b9cb519cb900cc519c9a69b9be51c294760480f0fa02a16976021714950480f0fa029351940480f0fa02967600050000000001a569b17575757551677604c9cea155876375768201419d7576208b66653de8e1aef2335d69f963bbd781ba76b74558ccdddb0767e8e8295ea0baac69b976b49f6976bf78be2000000000000000000000000000000000000000000000000000000000000000005379c3537987635379cb519c547900cc55799c9a695379c252799f63b3519cb4529c9a6951c3aa2056b7c9b0b216da784b688960ff8d718e66314a7c89bab5148a02ea39975fd5c5876951d57887697800c29451c294760480f0fa02a1690217140500000000019f0480f0fa0208ffffffffffffff7f02171496a19a6976021714950480f0fa029351940480f0fa02967600050000000001a569b17568675379c3aa2056b7c9b0b216da784b688960ff8d718e66314a7c89bab5148a02ea39975fd5c587695379c252790480f0fa0294a2695379cb009c695379d578876968757575757551677604e9bc8920876375b976b49f690480f0fa0200a06976c378bf876976c278be0480f0fa0293a26976cb519c7800cc52799c9a697551676a686868",
  "refill_period_daa": 5143,
  "return_address": "kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz"
}

$ vault-cli coffre-script --agent-pub fcc0a26c442ce9ecf9378bc8b4fba74478d06caa6d8c332a35fb5c48faa48de1 --etat testnet/etat-essai-b.json
{
  "address": "kaspatest:pqudyawqeep3v804n0l2c8fzqhk48hmgsmv87ssfg60w7r3ld4qcxtt9qvv7w",
  "agent_xonly": "fcc0a26c442ce9ecf9378bc8b4fba74478d06caa6d8c332a35fb5c48faa48de1",
  "cap_per_payment_sompi": 50000000,
  "lineage": null,
  "owner_xonly": "8b66653de8e1aef2335d69f963bbd781ba76b74558ccdddb0767e8e8295ea0ba",
  "redeem_script_hex": "76046d66d856876375768201419d757620fcc0a26c442ce9ecf9378bc8b4fba74478d06caa6d8c332a35fb5c48faa48de1ac690217140500000000019f0480f0fa0208ffffffffffffff7f02171496a19a69b3519cb4529c9a69b9bf51c378876900c378879169b9be51c294760480f0fa02a16976021714950480f0fa029351940480f0fa02967600050000000001a569b175757551677604c9cea155876375768201419d7576208b66653de8e1aef2335d69f963bbd781ba76b74558ccdddb0767e8e8295ea0baac69b976b49f6976bf78be5279c3527987635279c278a269675279c3aa2056b7c9b0b216da784b688960ff8d718e66314a7c89bab5148a02ea39975fd5c587695279c2780480f0fa0294a269687575757551676a6868",
  "refill_period_daa": 5143,
  "return_address": "kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz"
}

```

## 2026-12-15 12:41 UTC

```
$ vault-cli regrouper 10
Connecté au testnet-10 : wss://proton-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Regroupement 1/10 : 80 pièces → 8.8237047 TKAS, transaction https://tn10.kaspa.stream/transactions/deaac4d06a0cd260b92c14e35567a15afd6d10f4c0879d2b70a6e4ee6aa4cd98
Regroupement 2/10 : 80 pièces → 7.750348 TKAS, transaction https://tn10.kaspa.stream/transactions/e3e970365a7fb42f50c555ac97cf3a35c9931a185d1b8f30d6c1097ab19603db
Regroupement 3/10 : 80 pièces → 24.1244007 TKAS, transaction https://tn10.kaspa.stream/transactions/dd11369aa76aa2e2ffd1737056e2538b81e9862e88a672b391cc322874e9df71
Regroupement 4/10 : 80 pièces → 7.750348 TKAS, transaction https://tn10.kaspa.stream/transactions/fe5d52605ea5cd005d30e691ddf40539503694ceb83fd6202c2f43d6cd67e1bc
Regroupement 5/10 : 80 pièces → 39.4250967 TKAS, transaction https://tn10.kaspa.stream/transactions/dbec6e9b3ea4f0d2472d0256e65fd4bcc94dfbe87e36834ba2df3f92bfd7431b
Regroupement 6/10 : 80 pièces → 7.750348 TKAS, transaction https://tn10.kaspa.stream/transactions/d4740eb65a0424b0bb91184c1422131a24a239d19ddb7ff95b3c359931f265d5
Regroupement 7/10 : 80 pièces → 7.750348 TKAS, transaction https://tn10.kaspa.stream/transactions/e60df76479ec5edde5cc69bcacae9ab19e0226c0ac0722c3fa8aeb3a79f099a9
Regroupement 8/10 : 80 pièces → 47.0754447 TKAS, transaction https://tn10.kaspa.stream/transactions/ccc4a026938edf7eb5b572c62e9bbe46cdc15bb92b747742049559cdc18acbb4
Regroupement 9/10 : 80 pièces → 23.051044 TKAS, transaction https://tn10.kaspa.stream/transactions/8e4516411b592160a835174302102fe09689debc5270b8ad70b722e91256874a
Regroupement 10/10 : 80 pièces → 54.7257927 TKAS, transaction https://tn10.kaspa.stream/transactions/cd44e9c34bbad48fa1da85b2eeb2914c9ae20bb323be18226e205c38e54ab525

$ vault-cli pause 90
(pause de 90 s)

$ vault-cli deployer --agent-pub fcc0a26c442ce9ecf9378bc8b4fba74478d06caa6d8c332a35fb5c48faa48de1 --destinataire kaspatest:qze0r5lf2qsxdwjffqgv09djzcespa6fugx3qknschmpm8dpat6nsfexlt8m5 --etat testnet/etat-essai-b.json
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Coffre créé (cœur v0.11, à lignée) : 5 TKAS en 1 pièce(s) à l'adresse kaspatest:pq0jtmct8t9seaywwvr0jz8e0rpps2yn3l9exygl8j83h6qr9xnzvyj6upd67
Destinataire imposé par le réseau (seul bénéficiaire possible de l'agent) : kaspatest:qze0r5lf2qsxdwjffqgv09djzcespa6fugx3qknschmpm8dpat6nsfexlt8m5
Une pièce : un achat à la fois ; au pire, l'agent sort un plafond d'achat d'un coup, puis au rythme du budget.
Lignée du coffre : 0a8d64ccffa6f423750ef19fbcf2e5d68f352ec957ce42d7dde5e029585e9d10
Adresse de retour (reprise, fermeture) : kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz
Transaction : https://tn10.kaspa.stream/transactions/ad839a91f2fb99447cb297a7f379b673097f7f9b2ccc45573a7772eb2947c438
Adresse de dépôt (sas), signée par le propriétaire : kaspatest:pq3wanlrxel7uhkdlr8uthr7n0hckfxth7wycecv2pxz2rn7n499chn8dgw85
  dépôt minimal versé automatiquement : 0.5035 TKAS

$ vault-cli pause 90
(pause de 90 s)

$ vault-cli ajouter 3500000000 --agent-pub fcc0a26c442ce9ecf9378bc8b4fba74478d06caa6d8c332a35fb5c48faa48de1 --etat testnet/etat-essai-a.json
Connecté au testnet-10 : wss://alpha-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Coffre rechargé de 35 TKAS (pièce existante regonflée, nombre de pièces inchangé) : https://tn10.kaspa.stream/transactions/ac8a9bcd4650de4d06002190f6aea3cde399b12676713a2ef0f92cc4262805a5

$ vault-cli pause 90
(pause de 90 s)

$ vault-cli ajouter 3500000000 --agent-pub fcc0a26c442ce9ecf9378bc8b4fba74478d06caa6d8c332a35fb5c48faa48de1 --etat testnet/etat-essai-b.json
Connecté au testnet-10 : wss://alpha-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Coffre rechargé de 35 TKAS (pièce existante regonflée, nombre de pièces inchangé) : https://tn10.kaspa.stream/transactions/5454be365c40408389c38324a7b749d4b0b3ed541c5905b105cd6f0694def0eb

$ vault-cli pause 60
(pause de 60 s)

$ vault-cli etat --agent-pub fcc0a26c442ce9ecf9378bc8b4fba74478d06caa6d8c332a35fb5c48faa48de1 --etat testnet/etat-essai-a.json
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
(nœud injoignable, essai 2/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 650028161
Solde du propriétaire : 866.0868367 TKAS (8665 UTXO)
Coffre (cœur v0.11, à lignée, destinataire imposé) kaspatest:prgakdwt7ylx0ltgfsdr95kwvfxtfumqmkpz3gpq77yrt5j08zsuz9zqfyldh : 40 TKAS en 1 pièce(s)
  destinataire imposé par le réseau (cœur v0.11 ; frais de chaque paiement au plus le quart du paiement) : kaspatest:qpnmlyxx4nnq6fgnj4zulg8qe87uj5fp508kj6tja3xcd0ux9fgcxz05vjkv3
  lignée : e8938bef6a03efa223307dfbf02ec8cedee0e12a46f228954a6200caadfc81eb ; pièces d'un tiers à la même adresse (hors budget) : 0 (0 TKAS)
  disponible maintenant : 0.19055026 TKAS ; pire cas sur 24 h : 40 TKAS
  perte nette depuis la création : 0 TKAS (courbe promise : 0.87137857 TKAS)

$ vault-cli etat --agent-pub fcc0a26c442ce9ecf9378bc8b4fba74478d06caa6d8c332a35fb5c48faa48de1 --etat testnet/etat-essai-b.json
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 650028185
Solde du propriétaire : 866.0868367 TKAS (8665 UTXO)
Coffre (cœur v0.11, à lignée, destinataire imposé) kaspatest:pq0jtmct8t9seaywwvr0jz8e0rpps2yn3l9exygl8j83h6qr9xnzvyj6upd67 : 40 TKAS en 1 pièce(s)
  destinataire imposé par le réseau (cœur v0.11 ; frais de chaque paiement au plus le quart du paiement) : kaspatest:qze0r5lf2qsxdwjffqgv09djzcespa6fugx3qknschmpm8dpat6nsfexlt8m5
  lignée : 0a8d64ccffa6f423750ef19fbcf2e5d68f352ec957ce42d7dde5e029585e9d10 ; pièces d'un tiers à la même adresse (hors budget) : 0 (0 TKAS)
  disponible maintenant : 0.10655259 TKAS ; pire cas sur 24 h : 40 TKAS
  perte nette depuis la création : 0 TKAS (courbe promise : 0.39218354 TKAS)

$ vault-cli coffre-script --agent-pub fcc0a26c442ce9ecf9378bc8b4fba74478d06caa6d8c332a35fb5c48faa48de1 --etat testnet/etat-essai-b.json
{
  "address": "kaspatest:pq0jtmct8t9seaywwvr0jz8e0rpps2yn3l9exygl8j83h6qr9xnzvyj6upd67",
  "agent_xonly": "fcc0a26c442ce9ecf9378bc8b4fba74478d06caa6d8c332a35fb5c48faa48de1",
  "cap_per_payment_sompi": 50000000,
  "lineage": "0a8d64ccffa6f423750ef19fbcf2e5d68f352ec957ce42d7dde5e029585e9d10",
  "owner_xonly": "8b66653de8e1aef2335d69f963bbd781ba76b74558ccdddb0767e8e8295ea0ba",
  "redeem_script_hex": "76046d66d856876375768201419d757620fcc0a26c442ce9ecf9378bc8b4fba74478d06caa6d8c332a35fb5c48faa48de1ac690217140500000000019f0480f0fa0208ffffffffffffff7f02171496a19a69b3519cb4529c9a69b9bf51c378876900c378879169200000000000000000000000000000000000000000000000000000000000000000200b063f0243d739a8a0d78fadf37dfcea5fa0212962272f0b1c85c6c1872caa6d7887916300c3aa200b063f0243d739a8a0d78fadf37dfcea5fa0212962272f0b1c85c6c1872caa6d8769b9be51c29400c29476549500c2a16900d5527987697568b9cb519cb900cc519c9a69b9be51c294760480f0fa02a16976021714950480f0fa029351940480f0fa02967600050000000001a569b17575757551677604c9cea155876375768201419d7576208b66653de8e1aef2335d69f963bbd781ba76b74558ccdddb0767e8e8295ea0baac69b976b49f6976bf78be2000000000000000000000000000000000000000000000000000000000000000005379c3537987635379cb519c547900cc55799c9a695379c252799f63b3519cb4529c9a6951c3aa2056b7c9b0b216da784b688960ff8d718e66314a7c89bab5148a02ea39975fd5c5876951d57887697800c29451c294760480f0fa02a1690217140500000000019f0480f0fa0208ffffffffffffff7f02171496a19a6976021714950480f0fa029351940480f0fa02967600050000000001a569b17568675379c3aa2056b7c9b0b216da784b688960ff8d718e66314a7c89bab5148a02ea39975fd5c587695379c252790480f0fa0294a2695379cb009c695379d578876968757575757551677604e9bc8920876375b976b49f690480f0fa0200a06976c378bf876976c278be0480f0fa0293a26976cb519c7800cc52799c9a697551676a686868",
  "refill_period_daa": 5143,
  "return_address": "kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz"
}

```

## 2026-12-30 06:32 UTC

```
$ vault-cli etat --agent-pub fcc0a26c442ce9ecf9378bc8b4fba74478d06caa6d8c332a35fb5c48faa48de1 --etat testnet/etat-essai-a.json
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 662743550
Solde du propriétaire : 944.6339657 TKAS (9413 UTXO)
Coffre (cœur v0.11, à lignée, destinataire imposé) kaspatest:prgakdwt7ylx0ltgfsdr95kwvfxtfumqmkpz3gpq77yrt5j08zsuz9zqfyldh : 40 TKAS en 1 pièce(s)
  destinataire imposé par le réseau (cœur v0.11 ; frais de chaque paiement au plus le quart du paiement) : kaspatest:qpnmlyxx4nnq6fgnj4zulg8qe87uj5fp508kj6tja3xcd0ux9fgcxz05vjkv3
  lignée : e8938bef6a03efa223307dfbf02ec8cedee0e12a46f228954a6200caadfc81eb ; pièces d'un tiers à la même adresse (hors budget) : 0 (0 TKAS)
  disponible maintenant : 0.5 TKAS ; pire cas sur 24 h : 40 TKAS
  perte nette depuis la création : 0 TKAS (courbe promise : 40 TKAS)

$ vault-cli etat --agent-pub fcc0a26c442ce9ecf9378bc8b4fba74478d06caa6d8c332a35fb5c48faa48de1 --etat testnet/etat-essai-b.json
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 662743565
Solde du propriétaire : 944.6339657 TKAS (9413 UTXO)
Coffre (cœur v0.11, à lignée, destinataire imposé) kaspatest:pq0jtmct8t9seaywwvr0jz8e0rpps2yn3l9exygl8j83h6qr9xnzvyj6upd67 : 40 TKAS en 1 pièce(s)
  destinataire imposé par le réseau (cœur v0.11 ; frais de chaque paiement au plus le quart du paiement) : kaspatest:qze0r5lf2qsxdwjffqgv09djzcespa6fugx3qknschmpm8dpat6nsfexlt8m5
  lignée : 0a8d64ccffa6f423750ef19fbcf2e5d68f352ec957ce42d7dde5e029585e9d10 ; pièces d'un tiers à la même adresse (hors budget) : 0 (0 TKAS)
  disponible maintenant : 0.5 TKAS ; pire cas sur 24 h : 40 TKAS
  perte nette depuis la création : 0 TKAS (courbe promise : 40 TKAS)

```

## 2026-12-30 07:42 UTC

```
$ vault-cli etat --agent-pub fcc0a26c442ce9ecf9378bc8b4fba74478d06caa6d8c332a35fb5c48faa48de1 --etat testnet/etat-essai-a.json
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 662786187
Solde du propriétaire : 944.6339657 TKAS (9413 UTXO)
Coffre (cœur v0.11, à lignée, destinataire imposé) kaspatest:prgakdwt7ylx0ltgfsdr95kwvfxtfumqmkpz3gpq77yrt5j08zsuz9zqfyldh : 40 TKAS en 1 pièce(s)
  destinataire imposé par le réseau (cœur v0.11 ; frais de chaque paiement au plus le quart du paiement) : kaspatest:qpnmlyxx4nnq6fgnj4zulg8qe87uj5fp508kj6tja3xcd0ux9fgcxz05vjkv3
  lignée : e8938bef6a03efa223307dfbf02ec8cedee0e12a46f228954a6200caadfc81eb ; pièces d'un tiers à la même adresse (hors budget) : 0 (0 TKAS)
  disponible maintenant : 0.5 TKAS ; pire cas sur 24 h : 40 TKAS
  perte nette depuis la création : 0 TKAS (courbe promise : 40 TKAS)

$ vault-cli etat --agent-pub fcc0a26c442ce9ecf9378bc8b4fba74478d06caa6d8c332a35fb5c48faa48de1 --etat testnet/etat-essai-b.json
Connecté au testnet-10 : wss://electron-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 662786223
Solde du propriétaire : 944.6339657 TKAS (9413 UTXO)
Coffre (cœur v0.11, à lignée, destinataire imposé) kaspatest:pq0jtmct8t9seaywwvr0jz8e0rpps2yn3l9exygl8j83h6qr9xnzvyj6upd67 : 40 TKAS en 1 pièce(s)
  destinataire imposé par le réseau (cœur v0.11 ; frais de chaque paiement au plus le quart du paiement) : kaspatest:qze0r5lf2qsxdwjffqgv09djzcespa6fugx3qknschmpm8dpat6nsfexlt8m5
  lignée : 0a8d64ccffa6f423750ef19fbcf2e5d68f352ec957ce42d7dde5e029585e9d10 ; pièces d'un tiers à la même adresse (hors budget) : 0 (0 TKAS)
  disponible maintenant : 0.5 TKAS ; pire cas sur 24 h : 40 TKAS
  perte nette depuis la création : 0 TKAS (courbe promise : 40 TKAS)

```

## 2026-12-30 13:35 UTC

```
$ vault-cli etat --agent-pub fcc0a26c442ce9ecf9378bc8b4fba74478d06caa6d8c332a35fb5c48faa48de1 --etat testnet/etat-essai-a.json
Connecté au testnet-10 : wss://boson-10.kaspa.red/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 662997713
Solde du propriétaire : 944.5939657 TKAS (9414 UTXO)
Coffre (cœur v0.11, à lignée, destinataire imposé) kaspatest:prgakdwt7ylx0ltgfsdr95kwvfxtfumqmkpz3gpq77yrt5j08zsuz9zqfyldh : 39.734 TKAS en 1 pièce(s)
  destinataire imposé par le réseau (cœur v0.11 ; frais de chaque paiement au plus le quart du paiement) : kaspatest:qpnmlyxx4nnq6fgnj4zulg8qe87uj5fp508kj6tja3xcd0ux9fgcxz05vjkv3
  lignée : e8938bef6a03efa223307dfbf02ec8cedee0e12a46f228954a6200caadfc81eb ; pièces d'un tiers à la même adresse (hors budget) : 0 (0 TKAS)
  disponible maintenant : 0.5 TKAS ; pire cas sur 24 h : 39.734 TKAS
  perte nette depuis la création : 0.266 TKAS (courbe promise : 40 TKAS)

$ vault-cli etat --agent-pub fcc0a26c442ce9ecf9378bc8b4fba74478d06caa6d8c332a35fb5c48faa48de1 --etat testnet/etat-essai-b.json
Connecté au testnet-10 : wss://electron-10.kaspa.stream/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 662997736
Solde du propriétaire : 944.5939657 TKAS (9414 UTXO)
Coffre (cœur v0.11, à lignée, destinataire imposé) kaspatest:pq0jtmct8t9seaywwvr0jz8e0rpps2yn3l9exygl8j83h6qr9xnzvyj6upd67 : 39.919 TKAS en 1 pièce(s)
  destinataire imposé par le réseau (cœur v0.11 ; frais de chaque paiement au plus le quart du paiement) : kaspatest:qze0r5lf2qsxdwjffqgv09djzcespa6fugx3qknschmpm8dpat6nsfexlt8m5
  lignée : 0a8d64ccffa6f423750ef19fbcf2e5d68f352ec957ce42d7dde5e029585e9d10 ; pièces d'un tiers à la même adresse (hors budget) : 1 (0.075 TKAS)
  disponible maintenant : 0.5 TKAS ; pire cas sur 24 h : 39.919 TKAS
  perte nette depuis la création : 0.081 TKAS (courbe promise : 40 TKAS)

```

## 2026-12-30 16:32 UTC

```
$ vault-cli etat --agent-pub fcc0a26c442ce9ecf9378bc8b4fba74478d06caa6d8c332a35fb5c48faa48de1 --etat testnet/etat-essai-a.json
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://boson-10.kaspa.red/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 663103689
Solde du propriétaire : 944.5939657 TKAS (9414 UTXO)
Coffre (cœur v0.11, à lignée, destinataire imposé) kaspatest:prgakdwt7ylx0ltgfsdr95kwvfxtfumqmkpz3gpq77yrt5j08zsuz9zqfyldh : 39.734 TKAS en 1 pièce(s)
  destinataire imposé par le réseau (cœur v0.11 ; frais de chaque paiement au plus le quart du paiement) : kaspatest:qpnmlyxx4nnq6fgnj4zulg8qe87uj5fp508kj6tja3xcd0ux9fgcxz05vjkv3
  lignée : e8938bef6a03efa223307dfbf02ec8cedee0e12a46f228954a6200caadfc81eb ; pièces d'un tiers à la même adresse (hors budget) : 0 (0 TKAS)
  disponible maintenant : 0.5 TKAS ; pire cas sur 24 h : 39.734 TKAS
  perte nette depuis la création : 0.266 TKAS (courbe promise : 40 TKAS)

$ vault-cli etat --agent-pub fcc0a26c442ce9ecf9378bc8b4fba74478d06caa6d8c332a35fb5c48faa48de1 --etat testnet/etat-essai-b.json
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 663103720
Solde du propriétaire : 944.5939657 TKAS (9414 UTXO)
Coffre (cœur v0.11, à lignée, destinataire imposé) kaspatest:pq0jtmct8t9seaywwvr0jz8e0rpps2yn3l9exygl8j83h6qr9xnzvyj6upd67 : 39.919 TKAS en 1 pièce(s)
  destinataire imposé par le réseau (cœur v0.11 ; frais de chaque paiement au plus le quart du paiement) : kaspatest:qze0r5lf2qsxdwjffqgv09djzcespa6fugx3qknschmpm8dpat6nsfexlt8m5
  lignée : 0a8d64ccffa6f423750ef19fbcf2e5d68f352ec957ce42d7dde5e029585e9d10 ; pièces d'un tiers à la même adresse (hors budget) : 1 (0.075 TKAS)
  disponible maintenant : 0.5 TKAS ; pire cas sur 24 h : 39.919 TKAS
  perte nette depuis la création : 0.081 TKAS (courbe promise : 40 TKAS)

```

## 2026-12-30 16:36 UTC

```
$ vault-cli etat --agent-pub fcc0a26c442ce9ecf9378bc8b4fba74478d06caa6d8c332a35fb5c48faa48de1 --etat testnet/etat-essai-a.json
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
(nœud injoignable, essai 2/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 663106490
Solde du propriétaire : 944.5939657 TKAS (9414 UTXO)
Coffre (cœur v0.11, à lignée, destinataire imposé) kaspatest:prgakdwt7ylx0ltgfsdr95kwvfxtfumqmkpz3gpq77yrt5j08zsuz9zqfyldh : 39.734 TKAS en 1 pièce(s)
  destinataire imposé par le réseau (cœur v0.11 ; frais de chaque paiement au plus le quart du paiement) : kaspatest:qpnmlyxx4nnq6fgnj4zulg8qe87uj5fp508kj6tja3xcd0ux9fgcxz05vjkv3
  lignée : e8938bef6a03efa223307dfbf02ec8cedee0e12a46f228954a6200caadfc81eb ; pièces d'un tiers à la même adresse (hors budget) : 0 (0 TKAS)
  disponible maintenant : 0.5 TKAS ; pire cas sur 24 h : 39.734 TKAS
  perte nette depuis la création : 0.266 TKAS (courbe promise : 40 TKAS)

$ vault-cli etat --agent-pub fcc0a26c442ce9ecf9378bc8b4fba74478d06caa6d8c332a35fb5c48faa48de1 --etat testnet/etat-essai-b.json
(nœud injoignable, essai 1/3 : réseau de test injoignable (aucun nœud n'a répondu en 20 s) : vérifiez votre connexion, ou indiquez un nœud avec NOEUD_WRPC ; nouvel essai)
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 663106719
Solde du propriétaire : 944.5939657 TKAS (9414 UTXO)
Coffre (cœur v0.11, à lignée, destinataire imposé) kaspatest:pq0jtmct8t9seaywwvr0jz8e0rpps2yn3l9exygl8j83h6qr9xnzvyj6upd67 : 39.919 TKAS en 1 pièce(s)
  destinataire imposé par le réseau (cœur v0.11 ; frais de chaque paiement au plus le quart du paiement) : kaspatest:qze0r5lf2qsxdwjffqgv09djzcespa6fugx3qknschmpm8dpat6nsfexlt8m5
  lignée : 0a8d64ccffa6f423750ef19fbcf2e5d68f352ec957ce42d7dde5e029585e9d10 ; pièces d'un tiers à la même adresse (hors budget) : 1 (0.075 TKAS)
  disponible maintenant : 0.5 TKAS ; pire cas sur 24 h : 39.919 TKAS
  perte nette depuis la création : 0.081 TKAS (courbe promise : 40 TKAS)

```

## 2026-12-31 00:32 UTC

```
$ vault-cli etat --agent-pub fcc0a26c442ce9ecf9378bc8b4fba74478d06caa6d8c332a35fb5c48faa48de1 --etat testnet/etat-essai-a.json
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 663390589
Solde du propriétaire : 943.3169727 TKAS (9499 UTXO)
Coffre (cœur v0.11, à lignée, destinataire imposé) kaspatest:prgakdwt7ylx0ltgfsdr95kwvfxtfumqmkpz3gpq77yrt5j08zsuz9zqfyldh : 39.734 TKAS en 1 pièce(s)
  destinataire imposé par le réseau (cœur v0.11 ; frais de chaque paiement au plus le quart du paiement) : kaspatest:qpnmlyxx4nnq6fgnj4zulg8qe87uj5fp508kj6tja3xcd0ux9fgcxz05vjkv3
  lignée : e8938bef6a03efa223307dfbf02ec8cedee0e12a46f228954a6200caadfc81eb ; pièces d'un tiers à la même adresse (hors budget) : 0 (0 TKAS)
  disponible maintenant : 0.5 TKAS ; pire cas sur 24 h : 39.734 TKAS
  perte nette depuis la création : 0.266 TKAS (courbe promise : 40 TKAS)

$ vault-cli etat --agent-pub fcc0a26c442ce9ecf9378bc8b4fba74478d06caa6d8c332a35fb5c48faa48de1 --etat testnet/etat-essai-b.json
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 663390613
Solde du propriétaire : 943.3169727 TKAS (9499 UTXO)
Coffre (cœur v0.11, à lignée, destinataire imposé) kaspatest:pq0jtmct8t9seaywwvr0jz8e0rpps2yn3l9exygl8j83h6qr9xnzvyj6upd67 : 39.919 TKAS en 1 pièce(s)
  destinataire imposé par le réseau (cœur v0.11 ; frais de chaque paiement au plus le quart du paiement) : kaspatest:qze0r5lf2qsxdwjffqgv09djzcespa6fugx3qknschmpm8dpat6nsfexlt8m5
  lignée : 0a8d64ccffa6f423750ef19fbcf2e5d68f352ec957ce42d7dde5e029585e9d10 ; pièces d'un tiers à la même adresse (hors budget) : 1 (0.075 TKAS)
  disponible maintenant : 0.5 TKAS ; pire cas sur 24 h : 39.919 TKAS
  perte nette depuis la création : 0.081 TKAS (courbe promise : 40 TKAS)

```

## 2027-01-01 01:24 UTC

```
$ vault-cli recuperer --agent-pub fcc0a26c442ce9ecf9378bc8b4fba74478d06caa6d8c332a35fb5c48faa48de1 --etat testnet/etat-essai-a.json
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
1 pièce(s) et dépôt(s) renvoyés à kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz : 39.719 TKAS, https://tn10.kaspa.stream/transactions/4248000777fe28a4d27456f4c577872e9a61fdd8c31668f50a4e451fb82efbbb
Coffre FERMÉ : sa lignée est éteinte, son adresse de dépôt ne verse plus rien. Un dépôt qui y arriverait encore attendra que vous le renvoyiez (commande `sas-retour`).

$ vault-cli recuperer --agent-pub fcc0a26c442ce9ecf9378bc8b4fba74478d06caa6d8c332a35fb5c48faa48de1 --etat testnet/etat-essai-b.json
Connecté au testnet-10 : wss://electron-10.kaspa.blue/kaspa/testnet-10/wrpc/borsh
1 pièce(s) et dépôt(s) renvoyés à kaspatest:qz9kvefaars6au3nt45ljcam67qm5a4hg4vvehwmqan736pft6st5lhhymxhz : 39.904 TKAS, https://tn10.kaspa.stream/transactions/5d285dbcd6e4fb83e54e428ab0d792e31c4c81c02911d6395eecf78287ead876
Coffre FERMÉ : sa lignée est éteinte, son adresse de dépôt ne verse plus rien. Un dépôt qui y arriverait encore attendra que vous le renvoyiez (commande `sas-retour`).
À la même adresse, hors du coffre : 1 pièce(s) sans lignée (0.075 KAS), envoyée(s) par un tiers : l'agent ne peut pas y toucher ; vous pouvez les rapatrier à part vers l'adresse de retour (commande `rapatrier-sans-lignee`).

$ vault-cli etat --agent-pub fcc0a26c442ce9ecf9378bc8b4fba74478d06caa6d8c332a35fb5c48faa48de1 --etat testnet/etat-essai-a.json
Connecté au testnet-10 : wss://electron-10.kaspa.blue/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 664286674
Solde du propriétaire : 1041.2679637 TKAS (9590 UTXO)
Coffre : pas encore déployé

$ vault-cli etat --agent-pub fcc0a26c442ce9ecf9378bc8b4fba74478d06caa6d8c332a35fb5c48faa48de1 --etat testnet/etat-essai-b.json
Connecté au testnet-10 : wss://vector-10.kaspa.green/kaspa/testnet-10/wrpc/borsh
Score DAA du réseau : 664286685
Solde du propriétaire : 1041.2679637 TKAS (9590 UTXO)
Coffre : pas encore déployé

```
