# Plafond covenant descriptor (core v0.9.2, deposit airlock v0.2.1)

*For wallets, explorers and indexers that want to recognise, decode or spend Plafond vaults without
our tool. 29 November 2026. Reference implementation: `cli/src/coffre092.rs`, `cli/src/lignee.rs`,
`cli/src/coeur.rs`. Security model and limits: [`audit-summary.md`](audit-summary.md).*

The shape follows the descriptor / reader / writer split discussed on Kas-Smiths ("A path towards
Universal Covenant"): what the covenant is, how to read it, how to build a valid spend.

## 1. Descriptor

| | Core (vault) | Deposit airlock (`sas`) |
|---|---|---|
| Source | [`contracts/coeur.sil`](../contracts/coeur.sil) | [`contracts/sas.sil`](../contracts/sas.sil) |
| Compiler | SilverScript `7eb04634bfbae5350c1808efc7e34c4efa7f93af` | same |
| Source fingerprint (blake2b-256) | `67d122e0…95f91d` | `cbe9d498…2b739675` |
| Size | 550 bytes | 264 bytes |
| Address | P2SH of the compiled script | P2SH of the compiled script |
| Lineage | KIP-20 covenant id, set at creation | none (bound to the vault's lineage by a parameter) |
| Mutable state | **none**: all parameters are compile-time constants | none |

Full fingerprints: [`contracts/EMPREINTES.txt`](../contracts/EMPREINTES.txt). `./verify-proof.sh`
recompiles both contracts and checks them.

**Core parameters** (in this order): `ownerKey` (x-only pubkey), `agentKey` (x-only pubkey),
`capacity` C (sompi, max spend of one payment, fees included), `period` R (DAA units to regain full
capacity), `retourSpkHash` (blake2b-256 of `version_be16 || script` of the return address).

**Airlock parameters**: `coffreSpkHash` (blake2b-256 of `version_be16 || script` of the vault's P2SH
script public key), `lignee` (the vault's covenant id), `retourSpkHash` (same as the vault),
`ownerKey`, `maxFrais` (max fee taken from a deposit, sompi; tool default 1 000 000).

## 2. Reader: recognising a vault and its worst case

1. **Find the creation.** A vault is created by one version-1 transaction: input 0 is any coin of the
   owner; outputs `0..k-1` (1 ≤ k ≤ 4) pay the vault's P2SH address and carry the covenant binding
   `{ authorizing_input: 0, covenant_id: X }`, with `X = covenant_id(outpoint of input 0, bound outputs)`
   (KIP-20). An optional last output (change) carries no binding.
2. **A vault is the pair (script, X).** Coins at the vault address **without** covenant id `X` are not
   part of it: the core cannot spend them through `pay` or `absorb`. Count only coins carrying `X`.
3. **Every spend keeps at most one heir per coin** (enforced by `OpAuthOutputCount`), so the number of
   live coins carrying `X` never exceeds `k`. Live coins: node UTXO set filtered by covenant id, or an
   indexer (KasCov already follows Plafond lineages on testnet-10, e.g. `/data/testnet-10/c/<X>.json`).
4. **Decode the parameters.** The script is P2SH: parameters are only visible once a coin is spent
   (redeem script in the signature script), or from the vault's public deposit sheet (§4). Recompile
   `coeur.sil` with the claimed parameters and check the P2SH hash before trusting them.
5. **What to show the user.** Worst case over any window of `D` DAA units:
   `k × (C + C·D/R)`, plus at most `C` per coin once if a coin is frozen. Immediate spendable amount of
   one coin of value `v` and age `a`: `min(v, C, C·a/R)`.

## 3. Writer: building valid spends

All spends are transaction **version 1** with a per-input compute budget. Signature script =
SilverScript ABI encoding of the entry and its arguments, followed by a push of the redeem script
(`vault_sigscript` in `cli/src/main.rs`). Signatures: Schnorr, `SIGHASH_ALL`.

| Spend | Inputs | Outputs | Signer | `sequence` (relative lock, DAA) | Compute budget |
|---|---|---|---|---|---|
| `pay` | exactly 1 (one vault coin of lineage X) | exactly 2: `0` = payee (not the vault script), `1` = change to the vault script, bound to X | agent | `ceil(spent × R / C)`, with `spent = input − output1 ≤ C` (payment + fee) | 12 |
| `ownerControl`, refill | coin `i` → output `i` at the vault script, bound to X, value ≥ input | free (other inputs: owner coins, extra outputs: owner change) | owner | 0 | 12 |
| `ownerControl`, partial withdrawal | exactly 1 | exactly 2: `0` = rest to the vault, bound to X; `1` = return address, **no covenant id** | owner | `ceil(fee × R / C)`, fee ≤ C | 12 |
| `ownerControl`, freeze | coin `i` → output `i` at the return address, **no covenant id**, value ≥ input − C | free | owner | 0 | 12 |
| `absorb` (keyless top-up) | coin `i` → output `i` at the vault script, bound to X, value ≥ input + C | free | none | 0 | 2 |
| airlock `recharger` (keyless pour) | exactly 2: `0` = vault coin of lineage X (spent by `absorb` or `ownerControl`), `1` = the deposit | exactly 1: the vault coin, at least `input0 + input1 − maxFrais` | none | 0 | 2 |
| airlock `retour` | deposit `i` → output `i` at the return address, **no covenant id**, value ≥ input − maxFrais | free | owner | 0 | 12 |

Notes for implementers:
- Coins sent back to the return address are **ordinary coins** (no covenant id), so any wallet
  (Ledger, Kaspium) shows and spends them normally.
- Fees of `pay` and of a partial withdrawal count inside the rate limit; the network still requires
  the usual relay fee for the transaction mass (KIP-9). The tool computes mass before signing.
- The core does not check that `pay` output 0 carries no covenant id. Vendors that verify payments
  themselves should refuse a payee output bound to a lineage (finding F2,
  [`audit-summary.md`](audit-summary.md) §4).

## 4. Deposit sheet (verifying a deposit address)

A vault publishes a JSON deposit sheet signed by the owner key (vault parameters, creation outpoint and
values, lineage, both addresses, airlock fee cap). A payer who knows the owner's public key by another
channel can recompute both addresses, re-read the creation on two independent nodes and check that the
deposit address belongs to this vault and no other. Protocol (French):
[`verification-sas.md`](verification-sas.md); command: `vault-cli sas-verifier <sheet.json>`.

## 5. Not standardised yet

- **KCC-23 metadata** (binding the mandate C, R, k and the return address hash to the covenant id at
  creation) is planned, so explorers can display the worst case without the deposit sheet.
- No KCC-1 template / argentc artifact is published: the contracts are written in SilverScript.
