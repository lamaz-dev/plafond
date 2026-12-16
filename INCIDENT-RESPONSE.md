# Incident response / Réponse à incident

What happens if a vulnerability is found or exploited. Today Plafond runs on **testnet-10 only**; this
plan applies as written to testnet and becomes mandatory before any mainnet pilot.

## 1. Severity
| Level | Examples | Target time to first action |
|---|---|---|
| **Critical** | a spend above the bound, money leaving to an address other than a vendor, the vault or the return address beyond what is documented (F4), a forged deposit address accepted by the verification, a key leaking from the console or gateway | immediately (hours) |
| **High** | funds stuck with no recovery path, double payment by the tool, console reachable by another site | 24 h |
| **Medium / Low** | wrong figures in the console, denial of service needing an attacker to pay, documentation error | next release |

## 2. First actions (critical)
1. **Stop new exposure.** Publish a notice on the repository (pinned issue, README banner) and on the project's
   channels: "do not create new vaults, do not top up existing ones".
2. **Tell owners to stop their agents, then close their vaults.** Stop the agent process and the gateway first
   (the gateway's persistent emergency stop blocks all agents at once), so nothing new is paid while closing.
   Closing sends every vault coin to its return address without waiting: console *Emergency stop* tab, or
   *Close* on each mandate. If the console itself is suspected, close from the command line instead:
   `vault-cli recuperer` (no browser involved).
   Then check that the vault holds nothing and that the return coins are confirmed (`vault-cli etat`, explorer).
3. **Freeze releases.** No new release until the fix is reviewed; previous releases stay immutable and keep
   their attestations, so users can check what they run; affected versions are named in the advisory and the README banner.
4. **Preserve evidence.** Transaction ids, logs (hash-chained gateway audit log), the exact version and commit.

## 3. Fix and disclosure
- Reproduce on testnet-10 and turn it into a permanent regression test, fix, run `./verify-proof.sh` and the full suite, testnet run of the fix.
- A contract flaw cannot be patched in place: existing vaults keep their script. The fix is a new contract
  version; owners close old vaults and open new ones.
- Advisory in `spec/advisories/` (what, who is affected, how to check, what to do), GitHub security advisory,
  credit to the reporter (no bounty at this time, see `BUG-BOUNTY.md`).
- Post-mortem published with the advisory: root cause, real impact (within the documented bound or not), fix and how it was checked.
- Disclosure: as soon as users are protected, at most 30 days after the report (`SECURITY.md`).

## 4. Contact
Private reporting: **Security** tab → **Report a vulnerability** (`SECURITY.md`). Reports are acknowledged within 7 days.
