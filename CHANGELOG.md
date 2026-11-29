# Changelog

All releases are pre-releases: **testnet-10 only, not audited yet.** Binaries, checksums and
per-release notes: [Releases](https://github.com/lamaz-dev/plafond/releases).

## Unreleased
- Docs: README describes core v0.9.2 (vault = address + lineage); loss bound `k × (C + C·D/R)`, exact in KAS and in network blocks; freeze margin F4 stated; index of current and superseded specs (`spec/README.md`); register of claims (`spec/affirmations.md`).
- Verification of a vault shows `C`, `R` and the 24 h loss bound in plain figures, and flags unusual creations (coins of unequal value).
- Console: KAS price recorded when a mandate is created, drift shown and alerted beyond ±20 %; note that the rate is counted in network blocks.
- Testnet runs log to the `testnet-journal` branch; `main` only holds code and documents.
- Testnet: coins sent straight to a closed vault address are returned by the console.

## v0.9.3 — 2026-11-29
Console and tool only; contracts unchanged since v0.9.2.
- First real payment by a connected agent on testnet-10; over-cap payment refused by the network.
- "Test the agent" button (over-cap refused, small payment accepted), no terminal needed.
- Live feed shows payments found on the chain; closing shown as pending until confirmed.
- Small suggested start when the treasury does not cover a whole mandate.
- Third-party verification of a vault (genesis audit, two-node agreement, real coin count, state recovery).
- Very small deposits sent back whole to the return address, vault open or closed.
- Alert when a vault's waiting time is reset without a deposit.
- Fix: simulated compromised agent (`agent-payer --sans-verif`) reaches the network again.

## v0.9.2 — 2026-11-28
- Core v0.9.2 with KIP-20 lineage: number of vault coins fixed at creation; bound holds for the whole vault. Tried on testnet-10.
- Keyless deposit airlock v0.2.1, signed deposit address, `vault-cli sas-verifier`.
- Owner actions: Add, Take back (partial withdrawal), Close.
- Return address chosen at creation (phone wallet or Ledger, exchange account, or backup wallet).
- Funding links and Send button.

## v0.8.1 — 2026-11-26
- Core v0.7 return address: owner key can only send vault funds to the vault or the return address.
- Trial mode without password; agent keys encrypted with a key derived from the owner key.
- Testnet race tests (payment vs freeze, vs refill); review of the kaspa-x402 relay.

## v0.8.0 — 2026-11-25 · v0.7.2, v0.7.1, v0.7.0 — 2026-11-24 · v0.6.0 — 2026-11-23
Stateless core (wait in proportion to what you spend), console, gateway, demo. See the release pages.
