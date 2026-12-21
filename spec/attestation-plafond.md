# Spend-cap attestation, format v0 (`attestation-plafond-v0`)

*Open specification, 1 December 2026. Reference implementation: `cli/src/attestation.rs`
(`vault-cli attestation`, `vault-cli attestation-verifier`, console route `GET /api/attestation`).
Status: draft, testnet only. Comments welcome in the repository issues.*

## 1. Purpose

An AI agent that pays on its own can lose money: runaway loops, a stolen key, a prompt injection.
A **spend-cap attestation** states, for each budget an organisation gives its agents, the
**maximum loss** that budget can cause, in a file that the recipient (an insurer, an auditor, a
customer) checks **by itself**, without trusting the organisation that sent it or the vendor of
the tool.

The file is a convenience. The public ledger is the source of truth: a verifier re-reads every
budget on independent nodes and recomputes every figure. A figure that cannot be recomputed is
not attested.

Nothing in the file is secret, and the file grants no power: it cannot spend, freeze or move
anything.

## 2. What is bounded

Each budget is a vault whose spending rule is part of the coin's own script and is enforced by
every node of the network (see [`descriptor-v0.9.2.md`](descriptor-v0.9.2.md) and
[`borne-de-perte-v0.9.md`](borne-de-perte-v0.9.md)). For a vault with per-payment cap `C`
(fees included) and refill period `R`, each live coin can pay at most `C` at once and regains
spending power at rate `C / R`; the number of live coins never exceeds the number `k` opened at
creation.

For a budget with `n` live coins holding `V` in total, and a window of `D` time units:

| Figure | Formula | Meaning |
|---|---|---|
| `immediate` | `min(V, n × C)` | the most it can lose in one instant |
| `window` | `min(V, n × (C + C × D / R))` | the most it can lose over any window of length `D` |
| `mandate` | `V` | the most it can ever lose, unless money is added later |

These bounds do not depend on the age of the coins: they hold at every instant, so issuer and
verifier compute the same numbers whenever they look. Integer arithmetic, rounded down, at least
128-bit, saturated. Version 0 fixes `D` = 30 days (25 920 000 DAA units at 10 per second).

## 3. File format

JSON, UTF-8. Amounts are decimal **strings** in the smallest unit (sompi, 1 KAS = 10^8 sompi), so
that no parser loses precision.

```json
{
  "format": "attestation-plafond-v0",
  "emise_le": 1796140800,
  "reseau": "kaspa-testnet-10",
  "fenetre_daa": "25920000",
  "unite": "sompi (1 KAS = 100 000 000 sompi)",
  "budgets": [
    {
      "nom": "Research agent",
      "fiche": { "...": "signed deposit sheet, see §4" },
      "pieces_vivantes": 1,
      "valeur_sompi": "500000000",
      "ferme": false,
      "perte_max": { "immediate_sompi": "50000000", "fenetre_sompi": "500000000", "mandat_sompi": "500000000" }
    }
  ],
  "total": { "immediate_sompi": "50000000", "fenetre_sompi": "500000000", "mandat_sompi": "500000000" },
  "non_couvert": ["..."],
  "valeur_indicative": { "devise": "EUR", "taux": "...", "source": "...", "date": "..." }
}
```

| Field | Content | Verified? |
|---|---|---|
| `format` | `attestation-plafond-v0` | yes: unknown formats are refused |
| `emise_le` | issue time, Unix seconds | no (informative) |
| `reseau` | network of the budgets | yes, through the node connections |
| `fenetre_daa` | window `D` | yes: v0 accepts only 30 days |
| `budgets[].nom` | free label chosen by the owner | **no** |
| `budgets[].fiche` | the vault's signed deposit sheet | yes, fully (§4) |
| `budgets[].pieces_vivantes`, `valeur_sompi`, `ferme`, `perte_max` | declared state and bounds | yes: recomputed from the ledger (§5) |
| `total` | sums over the budgets | the verifier sums its own figures |
| `non_couvert` | what the attestation does not cover (§6) | — |
| `valeur_indicative` | optional fiat value | **never**: the bound is exact only in the budget's unit |

## 4. Identity of a budget: the deposit sheet

Each budget carries its existing **deposit sheet**: vault parameters (owner key, agent key, `C`,
`R`, return-address hash), creation outpoint and coin values, lineage (covenant id), vault and
deposit addresses, and a Schnorr signature of the **owner key** over (vault address, lineage,
deposit address). A verifier:

1. recompiles the published contract with these parameters and checks that it gives the vault
   address (a different contract or parameter gives a different address);
2. recomputes the lineage from the creation outpoint and outputs;
3. checks the owner's signature. A recipient who knows the organisation's public key by another
   channel compares it (`--proprietaire <key>`): this proves the budgets belong to that organisation.

Protocol details: [`verification-sas.md`](verification-sas.md).

## 5. Verification

For each budget, on **at least two independent nodes** that must agree exactly:

1. offline checks of §4;
2. re-read and audit of the creation transaction (when the node still holds it);
3. live coins at the vault address that carry the budget's lineage. Coins without the lineage are
   not part of the budget and are ignored. More live coins than created is a refusal;
4. recompute the three bounds of §2 from `n`, `V`, `C`, `R`.

Verdict per budget:

- **CONFORMING**: the recomputed bounds are at most the declared ones. They may be lower: the agent
  spent, or the owner withdrew, since issuance.
- **EXCEEDS DECLARATION**: the budget is real but can now lose more than declared (money added
  since issuance, or a false declaration). The recomputed figure is the one that counts.
- **NOT VERIFIED**: bad signature, address or lineage, nodes in disagreement, network unreachable.
  Nothing about that budget is attested.

A closed budget (no live coin of its lineage) is conforming with zero loss.

Command: `vault-cli attestation-verifier attestation.json [--proprietaire <owner key>]`.

## 6. What it does not cover

An attestation is not a statement about everything an organisation can lose. In v0 it does not cover:

- money outside the attested budgets (for instance an ordinary wallet given to an agent);
- invoices sent directly by providers (subscriptions, cloud): only payments made by the agent from
  its budget are bounded;
- a compromised **owner** key: it can send a budget's funds only to that budget's fixed return
  address, except at most `C` per coin, once, when closing;
- *who* the agent pays: the network bounds how much, not to whom;
- budgets created or refilled after issuance: verify the file when you rely on it, do not archive
  the figures;
- the fiat value of the bound.

## 7. Privacy

Budgets are public on the ledger. Sharing an attestation reveals which addresses belong to the
organisation, and the recipient can keep watching them for as long as they exist. **Sharing cannot
be revoked.** An organisation that wants to stop being followed closes the budgets and opens new ones.

## 8. Versioning and extensions

Insurers and auditors will ask for more figures than the three bounds. They go in an optional
`extensions` object, at the attestation level or per budget, keyed by a stable lowercase name
(`[a-z0-9_]+`), values as strings or JSON objects:

```json
"extensions": { "liste_blanche_destinataires": "non", "incidents_90_jours": "0" }
```

Rules: a verifier that does not know an extension shows it as **declared by the issuer, not verified**,
and never lets it change the verdict; a verifier that knows how to recompute an extension from the
ledger may verify it and say so. Unknown top-level fields are ignored the same way.

A new field that a v0 verifier can ignore keeps the format name. Any change to a formula, to the
window or to the meaning of a field changes the format name. Planned: other windows, budgets in a
token (stablecoin) unit, a delivery-escrow mode (funds already committed to a vendor count in full).
