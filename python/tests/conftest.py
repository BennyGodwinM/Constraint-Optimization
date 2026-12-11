import sys
from pathlib import Path

import pytest

ENGINE = Path(__file__).resolve().parents[1]
ROOT = ENGINE.parent
sys.path.insert(0, str(ENGINE))

from acd_mdo import project  # noqa: E402


@pytest.fixture()
def fighter_raw():
    """The example as a raw (un-normalised) project dict, for tests that corrupt inputs."""
    import tomllib

    return tomllib.loads((ROOT / "examples" / "fighter.toml").read_text(encoding="utf-8"))


@pytest.fixture(scope="session")
def fighter():
    p, _ = project.load(ROOT / "examples" / "fighter.toml")
    return p


@pytest.fixture(scope="session")
def turboprop():
    p, o = project.load(ROOT / "examples" / "turboprop_trainer.toml")
    return p, o


@pytest.fixture(scope="session")
def fighter_result(fighter):
    from acd_mdo.optimize import run

    return run(fighter, {"multistart": 4})
