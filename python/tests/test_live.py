"""Live progress events and cancellation of ``python -m acd_mdo --stdin --live``."""

import json
import subprocess
import sys
import threading
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
GOLDEN = ROOT / "tests" / "data" / "golden"


def _request(options):
    project = json.loads((GOLDEN / "fighter.json").read_text(encoding="utf-8"))["project"]
    return json.dumps({"project": project, "options": options, "summary": False}) + "\n"


def _start(options):
    return subprocess.Popen(
        [sys.executable, "-m", "acd_mdo", "--stdin", "--live"],
        cwd=ROOT,
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        encoding="utf-8",
    ), _request(options)


def _events(stderr_text):
    return [json.loads(line.split("ACD-PROGRESS ", 1)[1]) for line in stderr_text.splitlines() if line.startswith("ACD-PROGRESS ")]


def test_live_run_streams_stages_iterations_and_the_design_point():
    proc, body = _start({"multistart": 3, "workers": 1})
    out, err = proc.communicate(body, timeout=300)
    result = json.loads(out)
    assert result["status"] in ("optimal", "feasible")
    ev = _events(err)
    stages = [e["name"] for e in ev if e["event"] == "stage"]
    assert stages[0] == "optimize" and "multistart" in stages and "analysis" in stages
    assert all(e["total"] >= e["index"] for e in ev if e["event"] == "stage")
    assert any(e["event"] == "iteration" and "ws" in e and "objective" in e for e in ev)
    design = next(e for e in ev if e["event"] == "design")
    assert abs(design["ws"] - result["design"]["ws"]) < 1e-9
    assert [e["done"] for e in ev if e["event"] == "jobs"] == [1, 2, 3]
    assert ev[-1]["event"] == "done"


def test_cancel_stops_a_long_run_promptly_and_reports_it():
    proc, body = _start({"multistart": 40, "workers": 1})
    proc.stdin.write(body)
    proc.stdin.flush()
    seen = []

    def read_stderr():
        for line in proc.stderr:
            seen.append(line)

    t = threading.Thread(target=read_stderr, daemon=True)
    t.start()
    deadline = time.time() + 120
    while not any("multistart" in line for line in seen) and time.time() < deadline:
        time.sleep(0.05)
    t0 = time.time()
    proc.stdin.write("cancel\n")
    proc.stdin.flush()
    out = proc.stdout.read()
    proc.wait(timeout=30)
    assert time.time() - t0 < 20
    assert json.loads(out) == {"error": "cancelled", "cancelled": True}
    assert proc.returncode == 3


def test_plain_stdin_mode_has_no_progress_noise():
    proc = subprocess.run(
        [sys.executable, "-m", "acd_mdo", "--stdin"], cwd=ROOT, input=_request({}), capture_output=True, text=True, encoding="utf-8", timeout=300, check=False
    )
    assert "ACD-PROGRESS" not in proc.stderr
    assert json.loads(proc.stdout)["status"]
