# Plafond MCP server

An MCP (Model Context Protocol) server that lets an AI agent check and pay from its Plafond vault.
It runs **on your machine, next to the agent**, over stdio. It reuses the agent tooling
(`agent-payer`): no key and no funds ever go through Plafond.

**Where the limit is enforced:** by the Kaspa network (covenant vault core v0.9.2, or v0.11 for a vault with a fixed payee). As long as the vault's rules hold,
the cap holds even if this server, the agent or the agent's key is compromised. The server's own checks
come first and can only add restrictions. The owner key and the return address must be protected separately.

Testnet-10 only. Open prototype, not audited; provided as is (ISC licence). Do not use with real funds or real keys.

## Install

The commands below use `vault-cli` (`vault-cli.exe` on Windows), the program inside the release package
(the `plafond` launcher only opens the console). Give its absolute path, or add its folder to `PATH`.

1. Install the agent with the connection kit from your console (one time):
   `vault-cli agent-installer kit-connexion-<id>.json` (folder `agent/`, or set `AGENT_DOSSIER`).
2. Write the payee allow list in `agent/mcp-politique.json` (without this file, **no payee is allowed**):

```json
{
  "destinataires": ["kaspatest:qq..."],
  "montant_max_sompi": 30000000
}
```

`montant_max_sompi` is optional (a server cap, lower than the vault's). `"tout_destinataire": true`
allows any payee; not recommended. The file is strict: invalid JSON or an unknown field (a typo) stops
the server at startup instead of silently dropping a restriction. It is read once: restart the server
after editing it.

3. Add the server to your MCP client:

```json
{
  "mcpServers": {
    "plafond": {
      "command": "/absolute/path/to/vault-cli",
      "args": ["agent-mcp"],
      "env": { "AGENT_DOSSIER": "/absolute/path/to/agent" }
    }
  }
}
```

## Tools

| Tool | Arguments | Result |
|---|---|---|
| `plafond_status` | none | `balance_sompi`, `payable_now_sompi`, `cap_per_payment_sompi`, `next_full_payment_in_seconds`, `limit_enforced_by`, `payee_allow_list` |
| `plafond_pay` | `to` (kaspatest: address), `amount_sompi` (integer), `idempotency_key` (8–128 chars), optional `asset` (`KAS`) | `status` (`paid` or `already_paid`), `txid`, `explorer`, `amount_sompi`, `to`; or `code` and `message` with `isError: true` |

1 KAS = 100,000,000 sompi.

## What the server checks before the network

- **No double payment.** A retry with the same `idempotency_key` returns the first result
  (`already_paid`, same `txid`) and pays nothing. The same key with another payee or amount is refused
  (`idempotency_key_reused`). If a payment's outcome is unknown (`payment_in_doubt`), call `plafond_pay`
  again with the **same** key: the tool never signs a second payment for a key, so the retry finds the
  payment on the network, re-sends the one already signed, or pays once if nothing was signed. Never use
  a new key for a payment in doubt: that one could pay twice.
- **Fail-closed journal.** If the payment journal cannot be read, or holds a corrupted line, no payment
  is sent (`journal_unavailable`). A connection error while sending is reported as `payment_in_doubt`,
  never as a rejection: only a node answer that names the transaction counts as `rejected_by_network`.
- **Validation before execution.** Invalid or non-integer amounts (`invalid_amount`), other assets
  (`invalid_asset`), amounts above the server cap (`over_server_cap`) or the vault cap
  (`over_vault_cap`) are refused before anything is sent.
- **Payee and network restriction.** Only allow-listed payees (`payee_not_allowed`), only testnet
  addresses: mainnet and other networks are refused (`network_not_allowed`).
- **No untrusted text in results.** Results contain only fields written by the server: no message from
  a node, a vendor or an error is passed through to the model.
- **No secrets in results or logs.** The agent key signs payments and is never returned or logged. The
  server's journal (`agent/mcp-journal.jsonl`) holds idempotency keys, payee and amount, state, codes,
  transaction ids and timestamps; it, the lock and the pending-payments registry are created readable by
  their owner only (0600 on Linux and macOS).
- **Transaction id in every successful result**, with an explorer link.

Refusal codes: `refused_by_vault_rules`, `invalid_idempotency_key`, `invalid_asset`, `invalid_address`, `network_not_allowed`,
`payee_not_allowed`, `invalid_amount`, `over_server_cap`, `over_vault_cap`, `idempotency_key_reused`,
`payment_in_doubt`, `rejected_by_network`, `not_yet_available`, `payment_failed`, `vault_unavailable`,
`journal_unavailable`.

## Limits

- **Local files.** The allow list, the journal and the agent key live in the agent folder. A model that
  also has file or shell tools on that folder can bypass the server's checks (allow list, server cap,
  idempotency). What still holds is the vault's on-chain cap. Do not give the model write access to the
  agent folder.
- **One node.** `paid` means a Kaspa node accepted the transaction; the transaction id is computed
  locally and checked against the node's answer. A node that lies can still delay or hide a payment.

## Tests

`cargo test --release --locked mcp::` (protocol, idempotency, validation, untrusted text and secrets,
transaction id). The network limit itself is covered by the contract tests and the live public agent.

## Python kit

`sdk/python/plafond_agent` drives this server from any Python agent (standard library only):

```python
from plafond_agent import Vault
with Vault("/absolute/path/to/agent", command="/absolute/path/to/vault-cli") as vault:
    print(vault.status()["payable_now_sompi"])
    receipt = vault.pay("kaspatest:qq...", 10_000_000, idempotency_key="order-42")
```

Refusals raise `PlafondError` with the server's `code`. Example: `sdk/python/exemples/agent_plafond.py`.
Tests: `python3 -m unittest sdk/python/tests/test_plafond_agent.py`.
