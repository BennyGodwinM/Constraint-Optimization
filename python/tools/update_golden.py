"""Regenerate tests/data/*_rust.json from the Rust engine.

Run after changing the Rust physics:  python python/tools/update_golden.py
Needs cargo. The Python engine must then be updated until tests/test_parity.py passes again.
"""

import json
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CASES = {"fighter": "examples/fighter.toml", "turboprop": "examples/turboprop_trainer.toml"}


def main() -> int:
    for name, example in CASES.items():
        with tempfile.TemporaryDirectory() as tmp:
            subprocess.run(["cargo", "run", "-q", "--release", "-p", "acd", "--", "run", example, "--out", tmp], cwd=ROOT, check=True, stdout=subprocess.DEVNULL)
            s = json.loads((Path(tmp) / "solution.json").read_text())
        d = s["design"]
        golden = {
            "source": f"acd run {example} (Rust acd-core), trimmed",
            "design": {"ws": d["ws"], "loading": d["loading"], "objective": d["objective"], "w0": d["sized"]["w0"], "fuel": d["sized"]["fuel"], "empty": d["sized"]["empty"]},
            "constraint_names": s["constraint_names"],
            "wing_loading_limits": s["wing_loading_limits"],
            "curve": [{"ws": c["ws"], "required": c["required"], "per_constraint": c["per_constraint"], "objective": c["objective"]} for c in s["curve"][::40]],
        }
        out = ROOT / "python" / "tests" / "data" / f"{name}_rust.json"
        out.write_text(json.dumps(golden, indent=1) + "\n")
        print(f"wrote {out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
