# Plafond: architecture and security summary

*Entry point for a reviewer or auditor. 29 November 2026. Français : [`synthese-audit.md`](synthese-audit.md).*

**Contracts:** `contracts/coeur.sil` (core v0.9.2, 550 bytes) and `contracts/sas.sil` (deposit airlock v0.2.1,
264 bytes), SilverScript compiler pinned at `7eb04634`, fingerprints in `contracts/EMPREINTES.txt`.
**Network:** Kaspa (covenants, KIP-20 lineages). **Status:** tried on testnet-10, **not audited**, no mainnet deployment.

## 1. How it works
A non-custodial vault caps an AI agent's budget. Funds sit in contracts Plafond holds no spending key for.
- **Rate enforced by consensus.** To spend `s` sompi (fees included), a vault coin must be at least
  `ceil(s × R / C)` DAA units old (relative lock, `OpCheckSequenceVerify`). No counter, no oracle, no
  agent-supplied time.
- **Identity = address + lineage.** A vault is the pair (script, KIP-20 lineage id). Creation opens `k` coins
  (1 to 4); every spend leaves at most one heir per coin: no coin added, no merge. Other coins may sit at the
  same address without being part of the vault.
- **Keyless refill.** A deposit at the airlock address can only top up a coin of the lineage (no signature)
  or go back to the return address (owner key).
- **Owner.** Refill, partial withdrawal (fees at the contract's rate) or freeze, only to the vault or to the
  return address fixed at creation.

## 2. The bound
For a vault of `k` coins, capacity `C` (sompi) and period `R` (DAA units), over any window of `D`:

**loss ≤ k × (C + C·D/R)**, plus at most `C` per coin, once, if a coin is frozen (F4).

- Holds **under the assumptions of §4**, even if both the agent key and the owner key are stolen, whatever
  the deposits, refills, partial withdrawals and coins sent by third parties.
- **Units.** Exact in sompi and in DAA blocks. In currency it follows the KAS price; in real time it follows
  the network's cadence (about 10 blocks per second today; if it increases, the agent spends faster per hour, R6).

## 3. What is verified
| Layer | Method | Result | Document |
|---|---|---|---|
| Proof | written proof, lemmas, sabotage | window bound, k slots | `borne-de-perte-v0.9.md` |
| Arithmetic and induction | SMT solver (Z3) | delay in `[0, 2^32)`; exact equivalence, to the sompi, between the script's rule and the tool's for vaults created by the tool (otherwise the engine refuses: R59); per-coin bound proved by induction over the 7 transitions; removing any rule breaks it | `preuve-machine-v0.9.2.md`, `tools/z3/` |
| Bytecode | opcode-by-opcode reading, symbolic execution | all 26 core and 10 airlock `require`s found in the bytecode, none missing; the compiler only adds signature-size and `[0, 2^32)` checks; recomputed fingerprints equal the published ones | `coeur-bytecode-v0.9.2.md` |
| Tests | real `kaspa-txscript` 2.2.0 engine | 250 tests; for core v0.9.2: 105 attacks refused, 41 sabotages caught, state fuzzing | `borne-de-perte-v0.9.md` §9.8 |
| Adversarial reviews | black box (bare contracts), raw-bytecode hunt, external reviews | no theft, no bypass | `cycles/`, `red-team/` |
| Tool vs network | reorg model, apparent failures | purchases not double-counted; a payment that seems to fail is never re-paid with another coin (agent, x402 relay) | `red-team/chaos-reseau-2026-11-29.md` |
| Real network | testnet-10, 28 and 29 Nov 2026 | creation, keyless deposit pour, connected agent payment, overspend refused, partial withdrawal, close | `essai-testnet-2026-11-28-v0.9.2.md`, branch `testnet-journal` |
| Console and gateway | white-box pentest (malicious site in another tab, other program on the machine, compromised agent, malicious vendor) | held: cross-site, DNS rebinding, CORS, framing, ticket replay, page injection, key leaks, spoofed displayed addresses; fixed: mandate with an outside return address without password (P2), process stopped by a single request (P1, P1b, patched copy of `tiny_http`), vendor receipt in the audit log (P4), price checks (P6); 13 minor items listed | `red-team/intrusion-console-2026-11-29.md` (French) |
| Supply chain | `cargo deny` on every push, SPDX SBOM and provenance attestations on every release, `./verify-proof.sh` (rebuild, fingerprints, tests, Z3) | licenses and sources checked; one known advisory in a dependency of the pinned compiler, path not used, documented | `cli/deny.toml`, `THIRD-PARTY.md` |
| Endurance | testnet-10, one run per hour from 29 Nov to 6 Dec 2026 (payments, crash and retry, deposits, bound checks) | running | `testnet/README.md`, branch `testnet-journal` |

## 4. Assumptions and known limits
**Assumptions.** Kaspa consensus lineage and relative-lock rules as copied in the tests; pinned compiler;
vault created by the tool (bounded parameters: `C × (R + 1) ≤ 2^63 − 1`).

**Known limits.**
1. **Freeze margin (F4).** The freeze branch only checks its own output (return address, at least `v − C`):
   a stolen owner key can send at most `C` per coin, once, to a third party.
2. **Vendor integration (F2).** `pay` does not check that the payee output carries no lineage: a vendor
   verifying payments itself must refuse such an output (Plafond's x402 relay is not exposed).
3. **Identity anchoring.** Verifying a deposit address starts from the owner's public key, which the payer
   must know through another channel; a forged, consistent sheet with a forged key passes for someone who
   does not know the real one.
4. **Node quorum.** "Address verified" requires two public nodes to agree; their real independence is not verified.
5. **Tool.** Router and gateway request memory lost on restart; a close undone by a reorg deeper than ~10 s is not covered.
6. **Displayed price.** The price comes from an outside source, checked (plausibility, cross-currency, jumps);
   a wrong but consistent first read still passes. The bound itself is in the network's currency.
7. **Owner's computer.** Malware that reads the user's files or the console's memory is not covered; the
   incident response plan is `INCIDENT-RESPONSE.md`.

**Priorities for an auditor.**
- The step from 1 slot (machine-proved) to `k` slots under KIP-20 rules.
- The link between the source, the 550 compiled bytes and the solver model (transcribed by hand).
- Mainnet behaviour: KIP-9 fees and mass under congestion, relay of keyless spends, node upgrades (planned:
  very-small-amount pilot after the audit, `ROADMAP.md`).
