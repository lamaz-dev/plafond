# Changelog

All releases are pre-releases: **testnet-10 only, not audited yet.** Binaries, checksums and
per-release notes: [Releases](https://github.com/lamaz-dev/plafond/releases).

## v0.11.0 — 2026-12-07
Optional fixed payee. A vault created with a fixed payee uses core v0.11; a vault without one is still created with core v0.9.2. Vaults already created keep their own script (there is no update path).
- Core v0.11 (`contracts/coeur.sil`, 682 bytes): one optional parameter set at creation, `destinataireSpkHash`. When it is set, `pay` only accepts a payment to that one script: the network bounds how much the agent spends **and** to whom, so, as long as the vault's rules hold, a stolen agent key can only pay that payee, at the vault's rate. The network enforces the payee's script, not who controls it: check the payee address at creation. Payment fees are then at most a quarter of what the payee receives (fees × 4 ≤ payee output), and the payee's coin is an ordinary coin with no covenant id. When the parameter is all zeros, `pay` behaves as in v0.9.2. `ownerControl` and `absorb` are unchanged, so the loss bound is unchanged.
- Tool: `deployer --destinataire <address>` creates a fixed-payee vault; `payer` pays that payee, and `payer --vers <other>` is refused by the tool before anything is sent. The tool never falls back to a free vault and never announces a payee the script does not enforce.
- Review: bytecode read opcode by opcode against v0.9.2 ([v0.10](spec/coeur-v0.10-bytecode.md), [v0.11](spec/coeur-v0.11-bytecode.md)), red-team notes ([v0.10](spec/red-team/coeur-v0.10-2026-12-03.md), [v0.11](spec/red-team/coeur-v0.11-2026-12-03.md)), differential fuzzing, rule sabotage and byte mutants. Core v0.9.2 and v0.10 are archived byte for byte in `contracts/archive/`.
- Tried on public testnet-10 on 7 Dec. 2026: a core v0.11 vault with a fixed payee was created (`8c0888bc…`), paid its payee (`fc1c0b98…`), refused another address in the tool, then, forced past the tool with an amount the vault's rate allowed, was refused by the network (`32564b9b…`, "script ran, but verification failed"); the vault was then closed to its return address (`0e3de595…`).

## v0.9.7 — 2026-12-07
Agent tooling only; contracts unchanged since v0.9.2 (same fingerprints as v0.9.6).
- MCP server for AI agents: `vault-cli agent-mcp` (stdio) gives an agent two tools, `plafond_status` and `plafond_pay`. It runs on the user's machine next to the agent; no key and no funds go through Plafond. Before anything reaches the network it applies a payee allow list (refuse by default), an optional server cap, testnet-only addresses, and one payment at most per idempotency key; results carry only fields written by the server, never node or vendor text, and no secret. Tried on public testnet-10 on 6 Dec. 2026 (payments `73b481c3…` and `72439411…`). See [MCP.md](MCP.md).
- Python kit: `sdk/python/plafond_agent` lets any Python agent check and pay from its vault through the local MCP server (standard library only); example in `sdk/python/exemples/agent_plafond.py`.
- Agent and relay: a vendor `payTo` address outside testnet-10 is refused before any payment.

## v0.9.6 — 2026-12-04
Tool and console only; contracts unchanged since v0.9.2.
- Fix: the forced over-cap payment ("Test the agent", public agent) now presents the vault's real script, so the network runs the contract's rules. Before, it rebuilt the script with an inflated capacity and nodes refused it as a foreign script, without running the cap rule; those refusals did not demonstrate the rule.
- Console: "Test the agent" counts a refusal as the contract's only if the node ran the vault's script and a rule failed (cap or required age).
- Overspend campaign on testnet-10: automated attempts by Plafond itself against its own vault, with a public log of every signed transaction and the node's answer ([method](spec/campagne-tentatives.md)).
- Docs: the attestation is described in the future tense; the bug bounty is planned, subject to funding.

## v0.9.5 — 2026-12-01
Console, gateway and tool only; contracts unchanged since v0.9.2.
- Console for beginners: plain wording (budgets, money set aside, discovery mode), amounts in currency first, demo card and transfer tabs removed from "Add money".
- Public testnet agent with a published private key: hourly real attack, since-creation tally (paid with the key vs. allowed by the contract), and a web loss simulator checked against the console in CI.
- Console: activity log kept in the account folder and readable by the user only (pentest P9).
- Console: only `127.0.0.1` accepted as host and origin, `localhost` refused (P11).
- Console: page script allowed by its SHA-256 hash in the Content-Security-Policy, no `'unsafe-inline'` for scripts (P12).
- Console: the encrypted key file is the only source for the two-factor requirement; refusals carry `code_requis` and the page shows the code field whenever the server asks for it (P22).
- Gateway: vault and funding reads limited to 60 a minute per agent (P14).
- Gateway and router: an idempotency key is replayed only for the same purchase; reused for another one it gets `422` and nothing is paid (P15).
- Gateway: stops replayed from the audit log at start-up, so deleting the stops file no longer lifts them (P16).
- Router and agent: vendor content, vendor reasons and requested URLs neutralised before printing to the terminal (P17).
- Console: replacing an existing agent secret asks for the password, and the code when two-factor is on; adding a new one does not (P21).
- Docs: Windows port hijack attempt tried on Windows 11 and refused by the system (P13).
- Removed the unused `cli/console-journal.jsonl` from the repository.
- Demo vendor served through the shared intake loop, so a silent client cannot freeze it (P20).
- Docs: session token powers, Windows port and gateway limits (connections, unkeyed log) written down (P10, P13, P18).

## v0.9.4 — 2026-11-29
Console, gateway and tool only; contracts unchanged since v0.9.2.
- Pentest fixes: password and 2FA required for a mandate with an outside return address; console and gateway can no longer be frozen or stopped by one unauthenticated request (bounded body reading, patched `tiny_http`); audit log records the tool's own txid; price plausibility checks; refusal log limits; emergency stop first; UTF-8 safe journal trimming.
- Supply chain: SBOM (SPDX) and provenance attestations in releases, `cargo deny` in CI, `THIRD-PARTY.md`; incident response plan.
- `./verify-proof.sh` also runs the Z3 proof.
- Verification of a vault shows `C`, `R` and the 24 h loss bound in plain figures, and flags unusual creations.
- Console: KAS price recorded when a mandate is created, drift alerted beyond ±20 %.
- Docs: README for core v0.9.2, audit summary, descriptor for wallets and explorers, spec index, register of claims.
- Testnet: runs log to the `testnet-journal` branch; one-week hourly endurance run; coins sent straight to a closed vault address are returned by the console.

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
