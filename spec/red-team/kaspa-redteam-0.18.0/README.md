# kaspa-redteam 0.18.0 on core v0.9.2 + airlock v0.2.1 (3 December 2026)

Tool: kasperolabs/kaspa-redteam 0.18.0 (library 0.11.0), built from source, judge: rusty-kaspa consensus
validator 2.1.0 in process. Contracts: core v0.9.2 and airlock v0.2.1 (then `contracts/coeur.sil` and `contracts/sas.sil`; the core
v0.9.2 source is now `contracts/archive/coeur-v0.9.2.sil`, byte-identical). Core v0.11 was not run through this tool.

## Run 1 — both contracts as one project, from sources (`rapport.txt`)

`kaspa-redteam coeur.sil sas.sil -v`

| Contract | Result |
|---|---|
| core | PASSED, 0 findings. 7 attacks run, all rejected (FEE-01, IN-01, IN-02, OUT-01, OUT-02, SIG-01, SIG-02); paths `pay`, `ownerControl`, `absorb` explored |
| airlock | 0 findings, **1 path unexplored**: `recharger` (no accepted spend among 728 candidates), as the tool's author had warned. `retour` explored, SIG-01/02 rejected |

## Run 2 — with honest refill transactions as a baseline (`rapport-baseline.txt`)

The search cannot build the refill on its own (the vault coin is a partner pinned by script hash and covenant
id). `tests/sas_tests.rs::exporter_baseline_recharge` writes three honest transactions built on the pinned
compiler and accepted by every input (`recharge-baseline.json`): `absorb + recharger`, the minimal deposit, and
`ownerControl + recharger` with a small deposit (owner key listed so the tool re-signs).

`kaspa-redteam coeur.sil sas.sil --baseline recharge-baseline.json -v`

| Imported transactions | Result |
|---|---|
| 3 refill transactions | PASSED, 0 findings. FEE-01 (3 attempts), IN-01 (6), IN-02 (3), OUT-01 (6), OUT-02 (3) all rejected; OUT-04 and FEE-02: nothing left over to keep |

Limits: the baseline transactions use test keys and a test lineage, not deployed bytes. The tool notes that
they do not match the compiled sources' constructor values (expected: the tool compiles with its own values).
Still to do: the same run on real testnet transactions (`kaspa-redteam fetch <txid>`), which needs network
access to a testnet node. Not a human audit: the refill path stays flagged for manual review (audit scope §3.1).

Reproduce: `BASELINE_SORTIE=recharge-baseline.json cargo test --release --test sas_tests` on the pinned
compiler, then the command above.

## Run 3 — a real testnet-10 refill transaction (`rapport-reel.txt`, `reel.json`)

Transaction `aefab34421042b96b7e29bdd6d97b2a339f52477ab971428932641a0e05a0324` (30 Nov. 2026, endurance run):
the deposit moved from `sas.sil` into the vault coin, no key in the transaction. Fetched with
`kaspa-redteam fetch` (API responses relayed from api-tn10.kaspa.org; consensus accepts it as fetched).

`kaspa-redteam coeur.sil sas.sil --baseline reel.json -v`

| Imported transaction | Result |
|---|---|
| real refill (2 covenant inputs, 1 output) | PASSED, 0 findings. FEE-01, IN-01, IN-02, OUT-01, OUT-02, OUT-04 all rejected |

Not done: the agent payment `a83eacc6f266b0b3ce72da6204614a8931c036fd81aa06a24ce06fc6c807e0cc`. The public API
no longer serves its input sequence (it uses the relative lock), so the tool cannot rebuild it; it needs a node
that still holds the block (`--node`). The `pay` path is covered by runs 1 and 2 from sources.
