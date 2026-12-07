<p align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/plafond-logo-transparent.png">
  <img src="docs/assets/plafond-logo-transparent-clair.png" alt="Plafond" width="360">
</picture>
</p>

<h3 align="center">Everyone sells limits. Nobody proves them. Plafond does.</h3>

<p align="center">Plafond caps what your AI agents can spend, with a limit enforced by the Kaspa network (testnet today), within the vault's rules, even if an agent's key leaks. Your company will be able to produce an attestation of its maximum exposure, and its insurer or auditor can then check the cap by itself, without going through us.<br><sub>Testnet only, not audited yet: do not use with real funds.</sub></p>

<p align="center">
<a href="https://github.com/lamaz-dev/plafond/actions/workflows/ci.yml"><img alt="Tests" src="https://github.com/lamaz-dev/plafond/actions/workflows/ci.yml/badge.svg?branch=main"></a>
<a href="https://github.com/lamaz-dev/plafond/releases"><img alt="Release" src="https://img.shields.io/github/v/release/lamaz-dev/plafond?include_prereleases&label=release"></a>
<a href="LICENSE"><img alt="License: ISC" src="https://img.shields.io/badge/license-ISC-blue"></a>
<img alt="Network: testnet-10" src="https://img.shields.io/badge/network-testnet--10-orange">
</p>

<p align="center"><a href="https://lamaz-dev.github.io/plafond/">Website</a> · <a href="https://github.com/lamaz-dev/plafond/releases">Download</a> · <a href="GATEWAY.md">Gateway</a> · <a href="DEMO.md">Run the demo</a> · <a href="ROADMAP.md">Roadmap</a> · <a href="SECURITY.md">Security</a></p>

# Plafond

Spending limits for AI agents, enforced by Kaspa covenants. *Plafond* is French for "ceiling". The project was previously called `kaspa-agent-vault`.

Agents will only be trusted with money at scale if their financial exposure is measurable, verifiable and enforced by the network. Plafond answers one question at all times, in four figures:

| | |
|---|---|
| **Maximum loss now** | what could leave if every agent turned hostile this second |
| **Maximum loss over 24 h** | the same, over the next 24 hours |
| **Enforced by the network** | what the network itself enforces |
| **Outside the limit** | what the network does not reach, said plainly |

The budgets, vaults and payment modes underneath are the means; the maximum loss, enforced by the network, is the product ([risk engine spec](spec/moteur-de-risque.md)).

**Our recommended path:** agents pay vendors directly in KAS from their vault (in progress). In KAS, the cap is held by the network all the way to the vendor's payment; with a card, it stops at the top-up.

*English · [Français](README.fr.md)*

## Try it in 3 steps (testnet, no install)

1. **Download** the file for your system from the [latest release](https://github.com/lamaz-dev/plafond/releases) and unpack it.
2. **Run** `Plafond.bat` (Windows) or `./plafond` (Linux, macOS): the console opens in your browser, with a test account and two addresses.
3. **Get free test coins** from the [testnet-10 faucet](https://faucet-tn10.kaspanet.io/) on the treasury address, then *Créer un budget* (create a budget) and *Tester l'agent* (test the agent): an over-cap payment is sent to the network with the vault's real script and must be refused by the contract, then a small payment goes through (fixed in v0.9.6; earlier releases presented another script, see the [correction](spec/campagne-tentatives.md)).

Prefer the command line or want to build from source? See [Build & Test](#build--test) and [DEMO.md](DEMO.md).

**Status**

- ✅ testnet-10
- ✅ **stateless rule since core v0.7 (archived)**: 289 bytes, 5 parameters, one rule for the agent (wait in proportion to what you spend), enforced by the network's relative lock ([contract](contracts/archive/coeur-v0.7.sil))
- ✅ **fixed payee, optional** (core v0.11, 682 bytes, what the tool creates for a vault with a payee from v0.11.0; tried on testnet-10 on 7 Dec. 2026): set at creation, it makes `pay` accept a payment to one script only, so the network bounds how much the agent spends and to whom: as long as the vault's rules hold, a stolen agent key can only pay that payee, at the vault's rate. The network enforces the payee's script, not who controls it: check the payee address at creation. Payment fees are then at most a quarter of what the payee receives, and the payee gets an ordinary coin with no covenant id. Without it, `pay` behaves as in v0.9.2 ([core v0.11](contracts/coeur.sil), bytecode [v0.10](spec/coeur-v0.10-bytecode.md) and [v0.11](spec/coeur-v0.11-bytecode.md), red-team notes [v0.10](spec/red-team/coeur-v0.10-2026-12-03.md) and [v0.11](spec/red-team/coeur-v0.11-2026-12-03.md))
- ✅ **lineage vault with a keyless refill airlock** (what the tool creates for a vault without a fixed payee; tried on testnet-10, see the [report](spec/essai-testnet-2026-11-28-v0.9.2.md)): core v0.9.2 (550 bytes) and a 264-byte airlock address. The vault is a KIP-20 lineage of coins whose count is fixed at creation and can never grow, so the cap holds for the whole vault on any window, even under active attack; money sent to the airlock can only top up a coin of that lineage or go back to the return address, and a dust coin sent to the vault address can neither receive a deposit nor be spent by the agent. v0.9.2 adds a partial withdrawal: the owner takes part of a coin back to the return address without closing the vault, and the fees of that withdrawal are rate-limited like an agent payment, so a stolen owner key cannot burn the vault in fees; and whatever goes to the return address is a plain coin that carries no covenant id at all ([core v0.9.2](contracts/archive/coeur-v0.9.2.sil), [airlock v0.2.1](contracts/sas.sil), [proof](spec/borne-de-perte-v0.9.md), red-team notes: [lineage](spec/red-team/lignee-2026-11-27.md), [partial withdrawal](spec/red-team/retrait-2026-11-27.md), [v0.9.2](spec/red-team/coeur-v0.9.2-2026-11-28.md); [core v0.9](contracts/archive/coeur-v0.9.sil), [v0.9.1](contracts/archive/coeur-v0.9.1.sil) and [airlock v0.2](contracts/archive/sas-v0.2.sil) archived unchanged; previous step without lineage: [core v0.8](contracts/archive/coeur-v0.8.sil), [note](spec/red-team/sas-2026-11-27.md))
- ✅ **return address**: even with the owner's key, vault funds can only go back to the vault or to the return address chosen at creation (by default the owner's treasury; optionally a Ledger, multisig or custodian address), except at most `C` per coin, once, when a coin is frozen: the freeze fee margin can be sent to a third party instead of miners ([F4](spec/red-team/coeur-v0.9.2-2026-11-28.md))
- ✅ **loss bound**: a vault created with `k` coins (1 to 4) loses at most `k × (C + C·D/R)` over any window of `D` DAA units (plus at most `C` per coin, once, if a coin is frozen), and about `k × C·t/R` since creation, capped at its capital, whatever the agent does; the per-coin step is also machine-checked by induction with an SMT solver ([report](spec/preuve-machine-v0.9.2.md)); proven on paper and verified by tests against the real Kaspa script engine ([proof v0.9, in French](spec/borne-de-perte-v0.9.md)). Exact in KAS and in network blocks: in euros it moves with the KAS price, and the rate speeds up if the network produces more blocks per second ([threat model R6](spec/threat-model.md))
- ✅ **one-page security summary for reviewers**: [spec/audit-summary.md](spec/audit-summary.md)
- ✅ reproducible in one command: `./verify-proof.sh`
- ✅ automated CI on every push, long fuzzing campaign every week
- ✅ **enterprise gateway**: one entry point for many agents, no owner key, API keys stored as fingerprints, persistent emergency stop, hash-chained audit log ([GATEWAY.md](GATEWAY.md))
- ⚠️ automated adversarial reviews only; no independent human audit yet
- ⚠️ no mainnet deployment; do not use with real funds

History: up to v0.5.1 the vault was a stateful token bucket with a KIP-20 lineage ([v0.5.1 proof](spec/borne-de-perte.md)); the tool can still freeze such vaults. Security advisories: [v0.4 rate-limit flaw, fixed in v0.5](spec/advisories/2026-11-20-v0.4-temps-mis-de-cote.md) · [findings of the first adversarial review (automated), fixed in v0.5.1](spec/advisories/2026-11-20-v0.5-relecture-independante.md).
Report vulnerabilities privately as described in [SECURITY.md](SECURITY.md).

## Overview

An agent pays for its services on its own (HTTP 402 / x402), but it cannot exceed the budget set by its
owner: the limit is enforced by a covenant, so the network rejects an overspend even if the agent's keys
and software are compromised.

How money moves (core v0.9.2 and deposit airlock v0.2.1):

```mermaid
flowchart LR
    T["Owner treasury"] -->|"create: k coins (1 to 4), one KIP-20 lineage"| V["Vault<br/>coeur.sil"]
    A["Agent key"] -.->|signs| V
    V -->|"pay: at most C per spend,<br/>wait ceil(s × R / C) blocks"| P["Vendor"]
    D["Anyone<br/>(card service, custodian, wallet)"] -->|deposit| S["Deposit airlock<br/>sas.sil"]
    S -->|"keyless pour, only into the vault's lineage"| V
    V -->|"owner: freeze or partial withdrawal"| R["Return address<br/>(chosen at creation)"]
    S -->|"owner: send a deposit back"| R
```

Worst case over any window of `D` blocks: `k × (C + C·D/R)`, plus at most `C` per coin once if a coin is
frozen, even if the agent key and the owner key are both stolen.

The repository contains the vault contract, payment modes and a demo tool:

- [`contracts/coeur.sil`](contracts/coeur.sil) (core v0.11, 682 bytes: core v0.9.2 plus the optional fixed payee, used for vaults with a payee; vaults without one use [core v0.9.2](contracts/archive/coeur-v0.9.2.sil), archived byte for byte): to spend `s`, a vault coin
  must be at least `ceil(s × R / C)` DAA units old, which the network checks itself (relative lock). No
  counter, no agent-supplied time. The vault is a **KIP-20 lineage** of `k` coins (1 to 4) fixed at
  creation: **the vault is identified by its address and its lineage, never by the address alone** (other
  coins can sit at the same address and are not part of it). Parameters: owner, agent, capacity `C`
  (cap per purchase), period `R`, return address, optional fixed payee. Agent: one payee per spend, single input. Owner: refill,
  partial withdrawal (fees at the contract's rate) or freeze, only to the vault or to the return address
  (freeze: at most `C` per coin, once, may go elsewhere, [F4](spec/red-team/coeur-v0.9.2-2026-11-28.md)).
  Loss bound: `k × (C + C·D/R)` over any window `D` ([proof](spec/borne-de-perte-v0.9.md)).
- [`contracts/sas.sil`](contracts/sas.sil) (deposit airlock v0.2.1, 264 bytes): a keyless deposit address
  that can only pour into its own vault lineage or go back to the return address
  ([verification](spec/verification-sas.md)).
- [`contracts/README.md`](contracts/README.md): which contract is which. [`contracts/archive/`](contracts/archive/): previous versions, kept for reference.
- [`contracts/agent_budget.sil`](contracts/agent_budget.sil) (AgentBudget v0.5.1, previous core): kept so
  existing vaults can be frozen.
- [`contracts/delivery_escrow.sil`](contracts/delivery_escrow.sil) (DeliveryEscrow v0.3): pay on delivery.
  The vendor claims with a verifier's Schnorr signature over `blake2b(requestHash ‖ resultHash ‖ escrow outpoint)`, so one proof pays one escrow; without
  it, anyone can refund the owner after a relative timeout.
- [`cli/`](cli/): deploy, pay, escrow and a demo x402 vendor on testnet-10.

The x402 payment profile used by the vendor is specified in
[`spec/kaspa-covenant-budget-v0.md`](spec/kaspa-covenant-budget-v0.md) (draft).

## Build & Test

The toolchain is pinned in `cli/rust-toolchain.toml`.

```bash
cd cli
cargo test --release --locked
```

This runs the tool tests, including stateful property-based tests (proptest) that execute every
transaction with `kaspa-txscript` and compare the result with a reference model. For a longer run:

```bash
FUZZ_CASES=5000 cargo test --release --locked coeur::
```

Contract tests run against the pinned SilverScript compiler:

```bash
git clone https://github.com/kaspanet/silverscript /tmp/silverscript
git -C /tmp/silverscript checkout 7eb04634bfbae5350c1808efc7e34c4efa7f93af
cp tests/*.rs contracts/*.sil /tmp/silverscript/silverscript-lang/tests/
cd /tmp/silverscript
cargo test --release -p silverscript-lang --test coeur_tests --test agent_budget_tests --test delivery_escrow_tests --test ardoise_tests
```

## Reproducible bytecode

```bash
cd cli
cargo build --release --locked
./target/release/vault-cli empreintes | diff - ../contracts/EMPREINTES.txt
```

CI runs this check on every push.

## Testnet-10

Commands are run by GitHub Actions from [`testnet/commande.txt`](testnet/commande.txt) and logged in
[`testnet/journal.md`](https://github.com/lamaz-dev/plafond/blob/testnet-journal/testnet/journal.md). The log includes, among others:

- payments above the per-payment cap ([L83](https://github.com/lamaz-dev/plafond/blob/testnet-journal/testnet/journal.md#L83)) and above the remaining budget
  ([L104](https://github.com/lamaz-dev/plafond/blob/testnet-journal/testnet/journal.md#L104)) rejected by script verification;
- a forged delivery proof rejected ([L292](https://github.com/lamaz-dev/plafond/blob/testnet-journal/testnet/journal.md#L292)), an early refund rejected by the
  sequence lock ([L312](https://github.com/lamaz-dev/plafond/blob/testnet-journal/testnet/journal.md#L312)) and accepted after the timeout;
- a 0.01 TKAS payment rejected with a storage mass of 1,000,055 grams, Kaspa's mass unit ([L337](https://github.com/lamaz-dev/plafond/blob/testnet-journal/testnet/journal.md#L337)),
  the value computed by `cli/src/masse.rs`. The smallest payment from a vault is about 0.02 KAS.

The CLI prints its messages in French.

## Documentation

- [spec/README.md](spec/README.md): index of current specs (start here); [spec/audit-summary.md](spec/audit-summary.md): one-page security summary.
- [spec/descriptor-v0.9.2.md](spec/descriptor-v0.9.2.md): for wallets, explorers and indexers (recognising a vault, building each spend).
- [INCIDENT-RESPONSE.md](INCIDENT-RESPONSE.md), [THIRD-PARTY.md](THIRD-PARTY.md): incident response plan, third-party components.
- [spec/threat-model.md](spec/threat-model.md): risks, mitigations and the tests covering them.
- [spec/invariants.md](spec/invariants.md): invariants and the property-based tests.
- [contracts/ardoise.sil](contracts/ardoise.sil): the tab (prototype): repeated micropayments to one vendor, signed off-chain by the agent and settled in a single transaction; contract and tests done; tool commands `ardoise-ouvrir`, `ardoise-bon`, `ardoise-clore`, `ardoise-rembourser` (testnet).
- [spec/moteur-de-risque.md](spec/moteur-de-risque.md): the risk engine (in French): maximum loss now, over 24 h, per agent and per vendor, and what the network does not cover.
- [spec/pre-audit.md](spec/pre-audit.md): scope, transaction layouts, consensus assumptions, open questions.
- [MCP.md](MCP.md): MCP server for AI agents (`vault-cli agent-mcp`) and the Python kit (`sdk/python/plafond_agent`): an agent checks and pays from its vault; the limits stay enforced by the network.
- [BUG-BOUNTY.md](BUG-BOUNTY.md): rules for the planned bounty.

## Related work

Several Kaspa projects work on the same problem: letting software pay on its own without holding
the keys to everything. Plafond started on 18 Nov 2026, after most of them; it builds on their
ideas and does not claim to be first.

- **PolicyVault** (kenshido): policy-controlled vault for agents, on mainnet since Aug 2026.
- **SompiVault** (elldeeone): covenant vault; Plafond reuses its pattern of counting refill time
  from the DAA score at which the network recorded the vault (`OpTxInputDaaScore`, threat model R34).
- **Kaspa x402** (elldeeone): the x402 payment binding for Kaspa. Plafond's profile extends it and its
  test vectors are reused under MIT (see [PROVENANCE.md](cli/vecteurs/kaspa-x402/PROVENANCE.md)).
- **k402 / kx402** (Kali123411): x402-style payments on Kaspa.
- **Warda**: spending controls for agents.

Plafond's focus: a worst case fixed when the vault is created and enforced by the covenant itself (a
compromised agent and a dishonest merchant together cannot exceed it), with a written proof
([spec/borne-de-perte-v0.9.md](spec/borne-de-perte-v0.9.md)), a machine-checked part
([spec/preuve-machine-v0.9.2.md](spec/preuve-machine-v0.9.2.md)), tests against the real script engine,
and every source, test and fingerprint public. Corrections are welcome in an issue.

## License

ISC, see [LICENSE](LICENSE).
