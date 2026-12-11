"""Live progress and cancellation for the background optimizer (``python -m acd_mdo --stdin --live``).

Events are one JSON object per line on **stderr**, prefixed with ``ACD-PROGRESS `` so the Rust
bridge can tell them from ordinary diagnostics; stdout still carries only the final result. The
Rust side asks for a stop by writing ``cancel`` on stdin; the engine then raises
:class:`Cancelled` at the next objective evaluation or between parallel jobs and exits cleanly.

Event kinds: ``stage`` (name, index, total), ``iteration`` (n, objective, ws, loading, seconds),
``jobs`` (done, total) and ``done``.
"""

from __future__ import annotations

import json
import sys
import threading
import time

PREFIX = "ACD-PROGRESS "
MIN_INTERVAL = 0.1  # seconds between iteration events

_enabled = False
_cancel = threading.Event()
_t0 = time.perf_counter()
_last = 0.0
_evals = 0
_note: dict = {}
_stage = {"name": "", "index": 0, "total": 0}


class Cancelled(Exception):
    """Raised inside the engine when the caller asked to stop."""


def enable(stages: int = 1) -> None:
    global _enabled, _t0, _last, _evals
    _enabled = True
    _t0 = time.perf_counter()
    _last, _evals = 0.0, 0
    _stage.update(name="", index=0, total=stages)


def set_total(stages: int) -> None:
    _stage["total"] = stages


def enabled() -> bool:
    return _enabled


def cancelled() -> bool:
    return _cancel.is_set()


def request_cancel() -> None:
    _cancel.set()


def reset() -> None:
    """Back to the idle state (tests)."""
    global _enabled
    _enabled = False
    _cancel.clear()
    _note.clear()


def emit(event: str, **fields) -> None:
    if not _enabled:
        return
    fields["event"] = event
    fields["seconds"] = round(time.perf_counter() - _t0, 3)
    sys.stderr.write(PREFIX + json.dumps(fields) + "\n")
    sys.stderr.flush()


def check() -> None:
    if _cancel.is_set():
        raise Cancelled("cancelled")


def stage(name: str) -> None:
    """Announce the start of the next stage of a run."""
    check()
    _stage["name"] = name
    _stage["index"] += 1
    emit("stage", name=name, index=_stage["index"], total=max(_stage["total"], _stage["index"]))


def job_done(done: int, total: int) -> None:
    check()
    emit("jobs", stage=_stage["name"], done=done, total=total)


def note(**fields) -> None:
    """Remember the latest design point (ws, loading) so the next iteration event can carry it."""
    if _enabled:
        _note.update(fields)


def tick(objective: float) -> None:
    """One objective evaluation: honours cancel and emits a throttled ``iteration`` event."""
    global _evals, _last
    if not _enabled:
        return
    check()
    _evals += 1
    now = time.perf_counter() - _t0
    if now - _last >= MIN_INTERVAL:
        _last = now
        emit("iteration", n=_evals, objective=objective, stage=_stage["name"], **_note)


def listen_for_cancel(stream=None) -> threading.Thread:
    """Watch stdin (after the request line) for ``cancel``; EOF is not a cancel."""
    stream = stream or sys.stdin

    def run():
        for line in stream:
            if line.strip().lower() == "cancel":
                request_cancel()
                return

    t = threading.Thread(target=run, name="acd-cancel", daemon=True)
    t.start()
    return t
