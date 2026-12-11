"""acd-mdo: OpenMDAO engine for the acd aircraft constraint-diagram tool.

The Rust bridge (crate ``acd-mdo``) runs this package as a child process and exchanges JSON over
stdio. It can also be used on its own::

    python -m acd_mdo examples/fighter.toml --out out
"""

from .optimize import MdoError, run
from .project import ProjectError, load, normalise, parameters

__all__ = ["run", "load", "normalise", "parameters", "MdoError", "ProjectError"]
__version__ = "0.1.0"
