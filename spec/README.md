# Specifications: what is current

Most documents are in French; each current one is summarised here in English.

**Start here:** [`audit-summary.md`](audit-summary.md) (English) · [`synthese-audit.md`](synthese-audit.md) (français): the one-page architecture and security summary, with what is verified and the known limits.

## Current (core v0.9.2, deposit airlock v0.2.1)

| Document | What it is |
|---|---|
| [`borne-de-perte-v0.9.md`](borne-de-perte-v0.9.md) | **The loss-bound proof.** A vault created with `k` coins (1 to 4) of one KIP-20 lineage loses at most `k × (C + C·D/R)` over any window of `D` DAA units, even if both the agent key and the owner key are stolen; the owner's partial withdrawals pay fees at the same rate; a freeze may lose at most `C` per coin, once (F4). Lemmas, sabotage tests and limits. |
| [`preuve-machine-v0.9.2.md`](preuve-machine-v0.9.2.md) | **Machine-checked part of the bound** (Z3, `tools/z3/`): 64-bit arithmetic of the compiled rule (no overflow beyond the known R59 case, delay in `[0, 2^32)`, exact equivalence between the script's `ceil(spent·R/C) ≤ age` and the tool's `spent ≤ floor(C·age/R)`), and the per-coin window bound `C + C·D/R` proved by induction over all transitions; freeze adds at most `C` once. The `k`-coin step (lineage invariant) stays a written lemma. |
| [`descriptor-v0.9.2.md`](descriptor-v0.9.2.md) | **For wallets, explorers and indexers** (English): how to recognise a vault (script + KIP-20 lineage), decode its parameters, show its worst case, and build each valid spend (inputs, outputs, signer, relative lock, compute budget). |
| [`verification-sas.md`](verification-sas.md) | How a payer checks a deposit address without trusting anyone: recompute the vault and airlock scripts and the lineage id from public parameters, audit the creation transaction, require two nodes to agree. |
| [`coeur-v0.10-bytecode.md`](coeur-v0.10-bytecode.md) | **Core v0.10 (optional fixed payee, 660 bytes) compared byte by byte with v0.9.2**: `pay` is the v0.9.2 `pay` plus one 109-byte block and one `OpDrop`; `ownerControl` and `absorb` are identical. Checked by a test on every run. |
| [`coeur-bytecode-v0.9.2.md`](coeur-bytecode-v0.9.2.md) | **The compiled v0.9.2 core (550 bytes) and airlock (264 bytes) read opcode by opcode**: each of the 26 + 10 source `require`s mapped to its opcodes, none missing; the compiler adds only signature-size checks and the `[0, 2^32)` range check before each relative lock. |
| [`coeur-bytecode.md`](coeur-bytecode.md) | Earlier byte-by-byte reading (core v0.6) and version deltas. |
| [`threat-model.md`](threat-model.md) | Threat model: actors, assumptions (consensus, pinned compiler, network cadence R6), what is covered and what is not. |
| [`moteur-de-risque.md`](moteur-de-risque.md) | The risk engine: how the console computes the maximum loss now, over 24 h, per agent and per vendor. |
| [`attestation-plafond.md`](attestation-plafond.md) | **For insurers and auditors** (English): the spend-cap attestation, a file stating the maximum loss of each budget that the recipient re-checks on the ledger by itself (format, formulas, verification, what it does not cover). |
| [`kaspa-covenant-budget-v0.md`](kaspa-covenant-budget-v0.md) | The x402 `covenant-budget` payment profile (draft, in English). |
| [`pre-audit.md`](pre-audit.md) | Pre-audit file for an external auditor: scope, transaction layouts, consensus assumptions, open questions. |
| [`questions-relecteurs.md`](questions-relecteurs.md) | Open questions for reviewers. |
| [`affirmations.md`](affirmations.md) | **Register of claims**: every reassuring sentence the project repeats, where it appears, what backs it, how fragile it is. |
| [`essai-testnet-2026-11-28-v0.9.2.md`](essai-testnet-2026-11-28-v0.9.2.md) | Real runs of v0.9.2 on testnet-10 (attacks refused by the network). Raw logs: branch [`testnet-journal`](https://github.com/lamaz-dev/plafond/blob/testnet-journal/testnet/journal.md). |
| [`red-team/`](red-team/) | Red-team notes, newest first: `coeur-v0.10-2026-12-03` (fixed payee: contract holds, tool fixes T1 to T10, open limits D1 and F2), `outil-2026-11-29` (identity, verification, integration), `coeur-v0.9.2-2026-11-28` (F1 to F4), `systeme`, `genese`, `retrait`, `sas`, `lignee`. |
| [`cycles/`](cycles/) | Review cycles (black-box review of the bare contracts, economic stress of the bound). |
| [`advisories/`](advisories/) | Security advisories for past versions. |
| [`research/`](research/) | Research notes (token vault, additive micropayments, exact relay). |

## Superseded (kept for history; do not use for the current core)

| Document | Concerns |
|---|---|
| [`borne-de-perte.md`](borne-de-perte.md) | proof for AgentBudget v0.5.1 |
| [`borne-de-perte-v0.6.md`](borne-de-perte-v0.6.md) | proof for core v0.6 / v0.7 (address = identity, no lineage) |
| [`comparaison-v0.5.1-v0.6.md`](comparaison-v0.5.1-v0.6.md) | comparison of v0.5.1 and v0.6 |
| [`invariants.md`](invariants.md), [`mutations.md`](mutations.md) | invariants and mutation tests of AgentBudget v0.5.1 |
| [`essai-testnet-2026-11-24-v0.6.md`](essai-testnet-2026-11-24-v0.6.md), [`attaques-testnet-2026-11-20.md`](attaques-testnet-2026-11-20.md), [`demo-testnet-2026-11-22.md`](demo-testnet-2026-11-22.md) | testnet runs of earlier cores |
