"""Pay from a Plafond vault in any Python agent (Kaspa testnet-10).

    from plafond_agent import Vault
    vault = Vault("/path/to/agent")            # folder made by `vault-cli agent-installer`
    print(vault.status())                       # balance, payable now, cap, wait time
    receipt = vault.pay("kaspatest:qq...", 10_000_000, idempotency_key="order-42")
    print(receipt.txid)

The kit drives the local MCP server (`vault-cli agent-mcp`, see MCP.md) over stdio, so it inherits every
guard of that server: payee allow list, no double payment for one idempotency key, no secret in
results. The limits themselves (cap per payment, spending rate) are enforced by the Kaspa network:
even a compromised agent, kit or key cannot exceed them. Standard library only.
"""

from __future__ import annotations

import json
import os
import subprocess
import threading
import uuid
from dataclasses import dataclass
from typing import Any, Dict, Optional

__all__ = ["Vault", "Receipt", "PlafondError", "SOMPI_PER_KAS"]
__version__ = "0.1.0"

SOMPI_PER_KAS = 100_000_000
PROTOCOL = "2025-06-18"


class PlafondError(Exception):
    """A refusal or failure. `code` is one of the MCP server's codes (MCP.md), e.g. `over_vault_cap`,
    `not_yet_available`, `payee_not_allowed`, `payment_in_doubt`. On `payment_in_doubt`, do NOT use a
    new idempotency key before checking the vault: the payment may have gone through."""

    def __init__(self, code: str, message: str, idempotency_key: Optional[str] = None):
        super().__init__(f"{code}: {message}")
        self.code = code
        self.message = message
        self.idempotency_key = idempotency_key


@dataclass(frozen=True)
class Receipt:
    txid: str
    amount_sompi: int
    to: str
    replayed: bool
    explorer: Optional[str]


class Vault:
    """One local MCP server process, started on first use and reused. Thread-safe (calls are serialised)."""

    def __init__(self, agent_dir: str, command: str = "vault-cli", timeout: float = 900.0):
        self.agent_dir = os.path.abspath(agent_dir)
        self.command = command
        self.timeout = timeout
        self._p: Optional[subprocess.Popen] = None
        self._id = 0
        self._lock = threading.Lock()

    # ------------------------------------------------------------------ public API

    def status(self) -> Dict[str, Any]:
        """`balance_sompi`, `payable_now_sompi`, `cap_per_payment_sompi`, `next_full_payment_in_seconds`, ..."""
        return self._tool("plafond_status", {})

    def pay(self, to: str, amount_sompi: int, idempotency_key: Optional[str] = None) -> Receipt:
        """Pay `amount_sompi` to `to`. Reuse the same `idempotency_key` to retry the same payment safely."""
        if isinstance(amount_sompi, bool) or not isinstance(amount_sompi, int) or amount_sompi <= 0:
            raise PlafondError("invalid_amount", "amount_sompi must be a positive integer")
        key = idempotency_key or f"py-{uuid.uuid4().hex}"
        try:
            r = self._tool("plafond_pay", {"to": to, "amount_sompi": amount_sompi, "idempotency_key": key})
        except PlafondError as e:
            e.idempotency_key = key
            raise
        return Receipt(txid=r["txid"], amount_sompi=int(r.get("amount_sompi", amount_sompi)), to=r.get("to", to),
                       replayed=bool(r.get("replayed")), explorer=r.get("explorer"))

    def close(self) -> None:
        with self._lock:
            if self._p:
                try:
                    self._p.stdin.close()
                    self._p.wait(timeout=10)
                except Exception:
                    self._p.kill()
                self._p = None

    def __enter__(self) -> "Vault":
        return self

    def __exit__(self, *exc) -> None:
        self.close()

    # ------------------------------------------------------------------ MCP over stdio

    def _start(self) -> None:
        env = dict(os.environ, AGENT_DOSSIER=self.agent_dir)
        env.pop("VAULT_PHRASE", None)  # the agent side never needs the owner's phrase
        self._p = subprocess.Popen([self.command, "agent-mcp"], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                   stderr=subprocess.DEVNULL, text=True, encoding="utf-8", env=env, bufsize=1)
        self._rpc("initialize", {"protocolVersion": PROTOCOL, "capabilities": {},
                                 "clientInfo": {"name": "plafond-agent-python", "version": __version__}})
        self._send({"jsonrpc": "2.0", "method": "notifications/initialized"})

    def _send(self, m: Dict[str, Any]) -> None:
        self._p.stdin.write(json.dumps(m) + "\n")
        self._p.stdin.flush()

    def _rpc(self, method: str, params: Dict[str, Any]) -> Dict[str, Any]:
        self._id += 1
        mid = self._id
        self._send({"jsonrpc": "2.0", "id": mid, "method": method, "params": params})
        while True:
            line = self._p.stdout.readline()
            if not line:
                self._p = None
                raise PlafondError("server_stopped", "the local Plafond MCP server stopped (is the agent installed?)")
            try:
                m = json.loads(line)
            except ValueError:
                continue
            if m.get("id") != mid:
                continue
            if "error" in m:
                raise PlafondError("protocol_error", str(m["error"].get("message")))
            return m.get("result") or {}

    def _tool(self, name: str, args: Dict[str, Any]) -> Dict[str, Any]:
        with self._lock:
            if self._p is None or self._p.poll() is not None:
                self._start()
            res = self._rpc("tools/call", {"name": name, "arguments": args})
        body = res.get("structuredContent")
        if body is None:
            try:
                body = json.loads((res.get("content") or [{}])[0].get("text") or "{}")
            except ValueError:
                body = {}
        if res.get("isError") or body.get("ok") is False:
            raise PlafondError(str(body.get("code") or "error"), str(body.get("message") or ""))
        return body
