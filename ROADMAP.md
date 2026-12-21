# Plafond roadmap

Plafond is an unaudited prototype on Kaspa testnet-10. This page says what is done, what comes next,
and where help is welcome. Feedback and test reports are the most useful contribution right now:
open an issue, or report vulnerabilities privately as described in [SECURITY.md](SECURITY.md).

## Done

- Core v0.7: a 289-byte stateless covenant. The agent waits in proportion to what it spends (relative lock),
  the loss over time `t` stays under `C × t / R`, and even the owner key can only send funds back to the vault
  or to a return address fixed at creation ([proof](spec/borne-de-perte-v0.6.md)).
- Enterprise gateway ([GATEWAY.md](GATEWAY.md)): one entry point for many agents, no owner key, API keys
  stored as fingerprints, persistent emergency stop, hash-chained audit log.
- Race tests on testnet-10, agent keys encrypted by the owner key, a real x402 payment through the
  kaspa-x402 relay, and a trial mode in the console (vault and return addresses in one click).
- AgentBudget v0.5.1 (covenant budget: refilling allowance, per-payment cap, fees inside the budget,
  owner kill switch) and DeliveryEscrow v0.3, with the loss bound proven and tested against the real
  Kaspa script engine ([proof](spec/borne-de-perte.md)).
- One-command demo on testnet-10 ([DEMO.md](DEMO.md)): 7 of 7 steps verified on the network, including an
  over-budget payment rejected by the network itself ([report](spec/demo-testnet-2026-11-22.md)).
- Survival mode: the owner finds and freezes a vault from a Kaspa node alone, without any indexer or server.
- Owner console (local web page): treasury, agents, API secrets encrypted per agent, emergency stop.
- Relay to Kaspa x402 `exact`: checked against the official vectors and the published validators.

## Next

- **Core v0.12, vendor list (in progress, `v0.12-dev` branch, testnet only).** The owner fixes a list of up to 256 vendors at creation (one Merkle root in the vault); the agent can pay only those, at the vault's pace. Worst-case loss unchanged, as long as the vault's rules hold. Design note: [docs/design/v0.12.md](docs/design/v0.12.md). Core v0.11 stays as is.

1. **Gateway, enterprise track** (security first):
   - pay public kaspa-x402 `exact` vendors through the gateway itself, not only through the relay;
   - anchor the head of the audit chain on Kaspa at regular intervals, so the log is tamper-evident
     without trusting any third party;
   - per-agent spending reports for finance teams, and an export for SIEM tools.
2. **Keyless refill airlock with a vault lineage** (core v0.9.2 + airlock v0.2.1, proven and tested offline against the real
   script engine, see the [proof](spec/borne-de-perte-v0.9.md) and the red-team notes on the
   [lineage](spec/red-team/lignee-2026-11-27.md), the [partial withdrawal](spec/red-team/retrait-2026-11-27.md) and
   [v0.9.2](spec/red-team/coeur-v0.9.2-2026-11-28.md)).
   The open limit S3 of core v0.8 was settled in favour of a KIP-20 lineage: the number of vault coins is fixed at
   creation, so the cap holds for the whole vault without any monitoring. Core v0.9.2 adds a partial
   withdrawal by the owner (to the return address only, fees rate-limited like an agent payment) and makes every
   coin sent to the return address a plain coin with no covenant id (also in the airlock). Decided: freezing
   closes the vault for good (the lineage ends); one coin by default, more on request (the cap is multiplied by the
   number of coins). Tried on testnet-10 on 28 Nov 2026
   from creation to closing, with real attacks (dust coin, diverted deposit, marked return coin), all refused by the
   network ([report](spec/essai-testnet-2026-11-28-v0.9.2.md)); the keyless refill is relayed like any transaction and
   the airlock fee cap is set from the measured fees (0.01 KAS). Wired into the tool: new vaults are created
   by genesis with core v0.9.2 (one coin by default, up to four on explicit request with the consequence spelled
   out), the vault is identified by address and lineage everywhere, the owner has three actions (add, take back,
   close; closing also returns pending deposits), and the deposit address is never a bare string: it is recomputed
   from the vault's public settings and its creation, signed by the owner key, and checked by the payer with
   `vault-cli sas-verifier`. Vaults already created with core v0.7 remain manageable. Not done yet: race tests and
   keyless recovery (survival mode) for lineage vaults.
   - Ecosystem conventions (no contract change): KCC-23 metadata binding the mandate (C, R, k, return
     address hash) to the vault's covenant id at creation, so explorers and wallets can show its worst case;
     an independent indexer (KasCov) as an extra witness in deposit-address verification;
     [`spec/descriptor-v0.9.2.md`](spec/descriptor-v0.9.2.md) for wallets and explorers.
3. **External testers.** Run the demo on other machines and agents; fix what breaks. English messages in the demo script.
4. **Faster console refresh** (it currently re-reads the chain for each older agent).
5. **Human security audit** of the contracts before any mainnet use.
6. **Mainnet pilot with very small amounts**, after the audit: real fees and congestion, relay of keyless
   spends (deposit airlock) and multi-coin lineages by mainnet nodes, behaviour across node upgrades.
   Caps kept tiny until the pilot has run long enough to compare the network with the local engine.
7. **Mainnet deployment** after the pilot. Covenants are already live on Kaspa mainnet (Toccata, June 30, 2026); the gate is our own audit and pilot, not the network.
8. **Covenant payer profile for Kaspa x402**: the vault pays the vendor directly (proposal to be discussed with
   the Kaspa x402 maintainers).

## After launch

1. **Ledger support for the owner key** (the key that closes a vault and takes funds back never leaves a hardware wallet).

## Research (future contract versions)

- **Token budgets (KCC-20)**: a vault that owns KCC-20 tokens, for example a stablecoin, through the KCC-2
  `covenant-id` owner scheme, so tokens move only under the vault's rules. A new contract, not a variant:
  the bound would live in the covenant state instead of the coin value, and issuer freeze powers change
  the guarantees.
- **Vendor policy through inter-covenant calls**: the vault asks a separate policy covenant ("is this payee
  allowed?") instead of growing the 550-byte core.

## On hold

- Micropayments into a vendor's additive UTXO (KIP-9 mutual transaction): Kaspa x402 `exact` already covers
  the need; see [`spec/research/micropayments-additive.md`](spec/research/micropayments-additive.md).

## Help wanted

- Builders running AI agents who want to try Plafond on testnet and tell us what is missing.
- Reviewers of the SilverScript contracts: see [BUG-BOUNTY.md](BUG-BOUNTY.md) and [SECURITY.md](SECURITY.md).
