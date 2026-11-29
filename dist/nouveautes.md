**What's new in v0.9.4**
Console, gateway and tool only: contracts unchanged since v0.9.2 (same fingerprints in `contracts/EMPREINTES.txt`).
- **Security fixes from a pentest of the console and the gateway** (report: `spec/red-team/intrusion-console-2026-11-29.md`):
  - on a password-protected account, a mandate whose return address is outside this computer now asks for the password and the 2FA code, like "Send" (before, an open session alone could send the treasury to an outside address);
  - a single unauthenticated request could freeze or stop the console or the gateway, emergency stop included; request bodies are now read with a size limit outside the main loop, and the HTTP library is patched (`cli/vendor/tiny_http`) so a huge declared body followed by a cut connection no longer aborts the process;
  - the audit log always records the tool's own transaction id, never the vendor's receipt;
  - the price shown is checked (plausible value, consistency across currencies, no sudden jump);
  - refused agents can no longer flood the gateway log; the emergency stop goes before queued purchases; journal trimming no longer crashes on accented text.
- **Supply chain**: each release now ships an SPDX list of its components (`plafond-sbom.spdx.json`) and provenance attestations; `cargo deny` checks licenses, sources and known vulnerabilities on every push (`THIRD-PARTY.md`).
- **One-command check for auditors**: `./verify-proof.sh` now also runs the Z3 machine proof.
- Verification of a vault shows `C`, `R` and the 24 h loss bound in plain figures, and flags unusual creations.
- Console: KAS price recorded when a mandate is created, drift shown beyond ±20 %.
- New docs: audit summary (`spec/audit-summary.md`), descriptor for wallets and explorers (`spec/descriptor-v0.9.2.md`), incident response plan (`INCIDENT-RESPONSE.md`).
