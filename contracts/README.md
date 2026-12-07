# Contracts

SilverScript sources, compiled with the pinned compiler `7eb04634` (fingerprints in
[`EMPREINTES.txt`](EMPREINTES.txt), checked by `./verify-proof.sh` and by CI on every push).

| File | Role | Status |
|---|---|---|
| [`coeur.sil`](coeur.sil) | **The vault** (core v0.11, 682 bytes): core v0.9.2 plus an optional **fixed payee**: when set at creation, the agent can pay that one script only, with fees at most a quarter of the payment and an ordinary coin for the payee | Current for vaults with a fixed payee |
| [`archive/coeur-v0.9.2.sil`](archive/coeur-v0.9.2.sil) | Core v0.9.2 (550 bytes): rate-limited agent payments, owner refill / partial withdrawal / freeze, keyless top-up | Current for vaults without a fixed payee |
| [`sas.sil`](sas.sil) | **Deposit airlock** (v0.2.1, 264 bytes): keyless deposits that can only feed the vault's lineage or go back to the return address | Current |
| [`ardoise.sil`](ardoise.sil) | Tab: many micropayments to one vendor, settled in one transaction | Prototype payment mode |
| [`delivery_escrow.sil`](delivery_escrow.sil) | Pay on delivery: the vendor claims with a verifier's signature, otherwise refund after a timeout | Prototype payment mode |
| [`agent_budget.sil`](agent_budget.sil) | AgentBudget v0.5.1, the previous vault design | Kept so existing vaults can still be frozen |
| [`archive/`](archive/) | Earlier versions (cores v0.6 to v0.9.1, airlocks v0.1 and v0.2, older budgets) | Reference only, never changed |

**Reviewing the vault?** Read `coeur.sil` and `sas.sil` only. Then
[`spec/audit-summary.md`](../spec/audit-summary.md) (security model, known limits, what to examine first),
[`spec/coeur-bytecode-v0.9.2.md`](../spec/coeur-bytecode-v0.9.2.md) (the compiled bytes read opcode by
opcode) and [`spec/descriptor-v0.9.2.md`](../spec/descriptor-v0.9.2.md) (every valid spend).

Comments in the sources are in French. Files keep their paths because fingerprints and specs cite them.
