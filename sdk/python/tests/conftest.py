"""A fake Hassha site for the tests: answers queued in order, every request kept for the asserts. Nothing here touches
the network."""
from __future__ import annotations

import json
from typing import Any, Dict, List, Optional, Tuple

import pytest

import hassha.client as client


class FakeSite:
    """A transport that answers from a queue. Each answer is a dict (status, body, headers) or an exception to raise,
    the way fetch is faked in the TypeScript tests."""

    def __init__(self, *answers: Any) -> None:
        self.answers: List[Any] = list(answers)
        self.calls: List[Dict[str, Any]] = []

    def __call__(
        self, method: str, url: str, headers: Dict[str, str], body: Optional[bytes], timeout: float
    ) -> Tuple[int, Dict[str, str], bytes]:
        self.calls.append({"method": method, "url": url, "headers": headers, "body": body, "timeout": timeout})
        answer = self.answers.pop(0)
        if isinstance(answer, BaseException):
            raise answer
        body_out = answer.get("body", {})
        text = body_out if isinstance(body_out, str) else json.dumps(body_out)
        headers_out = {"content-type": "application/json", **answer.get("headers", {})}
        return answer.get("status", 200), headers_out, text.encode("utf-8")

    @property
    def urls(self) -> List[str]:
        return [c["url"] for c in self.calls]


@pytest.fixture
def fake():
    """fake(answer, ...) makes a FakeSite to pass as a transport."""
    return FakeSite


@pytest.fixture(autouse=True)
def waits(monkeypatch):
    """The client's waits between tries, recorded instead of slept; and no HASSHA_URL leaking in from the shell."""
    slept: List[float] = []
    monkeypatch.setattr(client, "_sleep", slept.append)
    monkeypatch.delenv("HASSHA_URL", raising=False)
    return slept
