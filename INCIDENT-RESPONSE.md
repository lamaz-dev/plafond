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
2. **Tell owners to close their vaults.** Closing sends every vault coin to its return address without waiting
   (console: *Emergency stop* tab, or *Close* on each mandate). The gateway's persistent emergency
   stop blocks all agents at once.
3. **Freeze releases.** No new release until the fix is reviewed; previous releases stay immutable and keep
   their attestations, so users can check what they run.
4. **Preserve evidence.** Transaction ids, logs (hash-chained gateway audit log), the exact version and commit.

## 3. Fix and disclosure
- Reproduce with a failing test, fix, run `./verify-proof.sh` and the full suite, testnet run of the fix.
- A contract flaw cannot be patched in place: existing vaults keep their script. The fix is a new contract
  version; owners close old vaults and open new ones.
- Advisory in `spec/advisories/` (what, who is affected, how to check, what to do), GitHub security advisory,
  credit to the reporter, bounty according to `BUG-BOUNTY.md`.
- Disclosure: as soon as users are protected, at most 30 days after the report (`SECURITY.md`).

## 4. Contact
Private reporting: **Security** tab → **Report a vulnerability** (`SECURITY.md`). Reports are acknowledged within 7 days.
