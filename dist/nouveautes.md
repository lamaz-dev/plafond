**What's new in v0.9.3**
Console and tool only: contracts unchanged since v0.9.2 (same fingerprints in `contracts/EMPREINTES.txt`).
- **A connected agent paid on its own for the first time** on testnet-10 (29 Nov. 2026): connection kit installed on the agent side, the console erases its copy of the agent key, the agent pays from its vault, a payment over the per-purchase cap is refused by the network, the vault is closed back to the treasury (`testnet/journal.md`).
- **Test the agent** button: before connecting it, one click runs two real trials from the agent's vault to your treasury: a payment over the cap (refused by the network) and a small payment (accepted). No terminal needed.
- The **live feed** now shows payments made by a connected agent, found on the chain; a vault being closed shows "closing" until the network confirms.
- When the treasury does not cover a whole mandate, the console suggests a **small start** (three budget periods at most) instead of almost all the treasury.
- **Third-party verification of a vault**: genesis audit, agreement of two nodes, real coin count, state recovery. Closing now sweeps only the vault's own lineage; deposits that arrive after closing can be sent back to the return address.
- **Very small deposits** (too small to be poured into the vault) can be sent back whole to the return address with one button, vault open or closed. The console says clearly that closing does not return them (fr, en, ja).
- **Alert** when a vault's waiting time is reset without a deposit (possible sign of a stolen owner key).
- Console easier to read: vault movements sorted by kind, definitive closing recorded, locked capital checked against the treasury before creation, vendor list no longer presented as a network guarantee.
- Fix: the simulated compromised agent (`agent-payer --sans-verif`) could no longer build its transaction; it now reaches the network, which refuses it.
