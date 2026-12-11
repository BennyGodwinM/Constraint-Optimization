"""OpenMDAO model of the constraint-diagram sizing problem.

Layout (all variables promoted to the top level)::

    design  (IVC)      ws [N/m2], loading [T/W or W/N]
    params  (IVC)      every numeric project parameter, p__<path>
    constraints        required loading per constraint and normalised margins
    mission            Breguet fuel fraction (depends on ws through L/D)
    weights            weight closure and derived quantities
    objective          weighted, normalised objective

Margins are written so that ``g <= 0`` is feasible:

* ``g_loading[i] = (required_i(ws) - loading) / loading_ref``  (thrust or power constraints;
  linear in ``loading``, which keeps trust-region and interior-point methods well behaved)
* ``g_wing_loading[j] = ws / ws_max_j - 1``         (stall, landing)
* ``g_aux[k]``: smooth physical-reachability conditions (CL below CLmax, rotation distance
  shorter than the field, positive thrust lapse). The Rust engine reports these as
  "impossible"; the optimizer needs them as constraints instead.
* ``closure = denominator`` with a lower bound, so the weight closure converges.

The constraint and mission components use complex-step partials, which are exact to machine
precision, so ``check_totals`` doubles as a check of the derivative plumbing. The weight
component has analytic partials.
"""

from __future__ import annotations

import numpy as np
import openmdao.api as om

from . import physics as ph
from .project import OBJECTIVES, input_name, parameters, with_params


def _subset(params: dict, prefixes: tuple[str, ...]) -> list[str]:
    return [k for k in params if k.startswith(prefixes)]


def thrust_constraints(p: dict) -> list[int]:
    return [i for i, c in enumerate(p["constraints"]) if c["type"] in ph.THRUST_TYPES]


def wing_loading_constraints(p: dict) -> list[int]:
    return [i for i, c in enumerate(p["constraints"]) if c["type"] in ph.WS_TYPES]


def aux_labels(p: dict) -> list[tuple[int, str]]:
    out = []
    for i in thrust_constraints(p):
        ev = ph.evaluate(p["constraints"][i], p["aero"], p["propulsion"], 3000.0)
        out.extend((i, k) for k in ev.aux)
    return out


class _ParamComp(om.ExplicitComponent):
    """Base class: declares a set of parameter inputs and rebuilds the project from them."""

    def initialize(self):
        self.options.declare("project", types=dict)
        self.options.declare("prefixes", types=tuple)
        self.options.declare("loading_ref", default=1.0, types=float)

    def _declare_params(self):
        p = self.options["project"]
        allp = parameters(p)
        self._pnames = _subset(allp, self.options["prefixes"])
        for path in self._pnames:
            self.add_input(input_name(path), val=allp[path])

    def _project(self, inputs):
        vals = {path: inputs[input_name(path)][0] for path in self._pnames}
        return with_params(self.options["project"], vals)


class ConstraintComp(_ParamComp):
    def initialize(self):
        super().initialize()
        self.options["prefixes"] = ("aero.", "propulsion.", "constraints.")

    def setup(self):
        p = self.options["project"]
        self._thrust = thrust_constraints(p)
        self._ws = wing_loading_constraints(p)
        self._aux = aux_labels(p)
        self.add_input("ws", val=3000.0, units="N/m**2")
        self.add_input("loading", val=0.5)
        self._declare_params()
        nt, nw, na = len(self._thrust), len(self._ws), len(self._aux)
        self.add_output("required", val=np.ones(max(nt, 1)))
        self.add_output("g_loading", val=np.zeros(max(nt, 1)))
        self.add_output("ws_max", val=np.ones(max(nw, 1)))
        self.add_output("g_wing_loading", val=np.zeros(max(nw, 1)))
        self.add_output("g_aux", val=np.zeros(max(na, 1)))
        self.declare_partials("*", "*", method="cs")
        # Most constraints depend on a handful of parameters: let OpenMDAO detect the sparsity
        # and colour the complex-step evaluations.
        self.declare_coloring(wrt="*", method="cs", show_summary=False)

    def compute(self, inputs, outputs):
        p = self._project(inputs)
        ws = inputs["ws"][0]
        loading = inputs["loading"][0]
        req, gl = [], []
        aux = {}
        for i in self._thrust:
            ev = ph.evaluate(p["constraints"][i], p["aero"], p["propulsion"], ws)
            req.append(ev.required)
            gl.append((ev.required - loading) / self.options["loading_ref"])
            for k, v in ev.aux.items():
                aux[(i, k)] = v
        wmax, gw = [], []
        for j in self._ws:
            ev = ph.evaluate(p["constraints"][j], p["aero"], p["propulsion"], ws)
            wmax.append(ev.required)
            gw.append(ws / ev.required - 1.0)
        if req:
            outputs["required"] = req
            outputs["g_loading"] = gl
        if wmax:
            outputs["ws_max"] = wmax
            outputs["g_wing_loading"] = gw
        if self._aux:
            outputs["g_aux"] = [aux[key] for key in self._aux]


class MissionComp(_ParamComp):
    def initialize(self):
        super().initialize()
        self.options["prefixes"] = ("aero.", "mission.", "masses.fuel_reserve_factor")

    def setup(self):
        p = self.options["project"]
        self.add_input("ws", val=3000.0, units="N/m**2")
        self._declare_params()
        n = max(len(p["mission"]), 1)
        self.add_output("fuel_fraction", val=0.2)
        self.add_output("segment_fraction", val=np.ones(n))
        self.add_output("segment_l_over_d", val=np.zeros(n))
        self.declare_partials("*", "*", method="cs")
        self.declare_coloring(wrt="*", method="cs", show_summary=False)

    def compute(self, inputs, outputs):
        p = self._project(inputs)
        r = ph.fuel_fraction(p, inputs["ws"][0])
        outputs["fuel_fraction"] = r["fuel_fraction"]
        if r["segments"]:
            outputs["segment_fraction"] = [s["fraction"] for s in r["segments"]]
            outputs["segment_l_over_d"] = [0.0 if s["l_over_d"] is None else s["l_over_d"] for s in r["segments"]]


class WeightComp(om.ExplicitComponent):
    """Weight closure with analytic partials.

    ``W0 = payload / D``, ``D = 1 - f_fuel - f_fixed - cw g / ws - loading / e``.
    """

    def initialize(self):
        self.options.declare("project", types=dict)

    def setup(self):
        m = self.options["project"]["masses"]
        self.add_input("ws", val=3000.0, units="N/m**2")
        self.add_input("loading", val=0.5)
        self.add_input("fuel_fraction", val=0.2)
        for k in ("payload", "fixed_fraction", "wing_mass_per_area", "engine_specific"):
            self.add_input(input_name(f"masses.{k}"), val=m[k])
        for out in ("denominator", "w0", "fuel", "wing", "engine", "fixed", "empty", "wing_area", "installed"):
            self.add_output(out, val=1.0)
        self.declare_partials("*", "*")

    def _parts(self, i):
        ws = i["ws"][0]
        L = i["loading"][0]
        ff = i["fuel_fraction"][0]
        pay = i[input_name("masses.payload")][0]
        fx = i[input_name("masses.fixed_fraction")][0]
        cw = i[input_name("masses.wing_mass_per_area")][0]
        e = i[input_name("masses.engine_specific")][0]
        return ws, L, ff, pay, fx, cw, e

    def compute(self, inputs, o):
        ws, L, ff, pay, fx, cw, e = self._parts(inputs)
        wf = cw * ph.G0 / ws
        ef = L / e
        D = 1.0 - ff - fx - wf - ef
        w0 = pay / D
        o["denominator"] = D
        o["w0"] = w0
        o["fuel"] = w0 * ff
        o["wing"] = w0 * wf
        o["engine"] = w0 * ef
        o["fixed"] = w0 * fx
        o["empty"] = w0 * (wf + ef + fx)
        o["wing_area"] = w0 * ph.G0 / ws
        o["installed"] = L * w0 * ph.G0

    def compute_partials(self, inputs, J):
        ws, L, ff, pay, fx, cw, e = self._parts(inputs)
        g = ph.G0
        wf = cw * g / ws
        ef = L / e
        D = 1.0 - ff - fx - wf - ef
        w0 = pay / D
        names = {
            "ws": "ws",
            "L": "loading",
            "ff": "fuel_fraction",
            "pay": input_name("masses.payload"),
            "fx": input_name("masses.fixed_fraction"),
            "cw": input_name("masses.wing_mass_per_area"),
            "e": input_name("masses.engine_specific"),
        }
        # dD/dx
        dD = {"ws": cw * g / ws**2, "L": -1.0 / e, "ff": -1.0, "pay": 0.0, "fx": -1.0, "cw": -g / ws, "e": L / e**2}
        # dW0/dx = dpay/dx / D - pay/D^2 dD/dx
        dW = {k: -pay / D**2 * v for k, v in dD.items()}
        dW["pay"] += 1.0 / D
        dwf = {"ws": -cw * g / ws**2, "cw": g / ws}
        def_ = {"L": 1.0 / e, "e": -L / e**2}
        for k, n in names.items():
            J["denominator", n] = dD[k]
            J["w0", n] = dW[k]
            J["fuel", n] = dW[k] * ff + (w0 if k == "ff" else 0.0)
            J["wing", n] = dW[k] * wf + w0 * dwf.get(k, 0.0)
            J["engine", n] = dW[k] * ef + w0 * def_.get(k, 0.0)
            J["fixed", n] = dW[k] * fx + (w0 if k == "fx" else 0.0)
            J["empty", n] = dW[k] * (wf + ef + fx) + w0 * (dwf.get(k, 0.0) + def_.get(k, 0.0) + (1.0 if k == "fx" else 0.0))
            J["wing_area", n] = dW[k] * g / ws + (-w0 * g / ws**2 if k == "ws" else 0.0)
            J["installed", n] = dW[k] * L * g + (w0 * g if k == "L" else 0.0)


class ObjectiveComp(om.ExplicitComponent):
    """``f = sum_k w_k * obj_k / ref_k``: one objective, or a weighted blend of several."""

    def initialize(self):
        self.options.declare("weights", types=dict)
        self.options.declare("refs", types=dict)

    def setup(self):
        for k in self.options["weights"]:
            self.add_input(k, val=1.0)
        self.add_output("objective", val=1.0)
        self.declare_partials("objective", list(self.options["weights"]))

    def compute(self, inputs, outputs):
        w, r = self.options["weights"], self.options["refs"]
        outputs["objective"] = sum(w[k] * inputs[k][0] / r[k] for k in w)

    def compute_partials(self, inputs, J):
        w, r = self.options["weights"], self.options["refs"]
        for k in w:
            J["objective", k] = w[k] / r[k]


OBJ_SOURCE = {
    "takeoff_weight": "w0",
    "empty_weight": "empty",
    "fuel_weight": "fuel",
    "wing_area": "wing_area",
    "installed": "installed",
}


class SizingGroup(om.Group):
    def initialize(self):
        self.options.declare("project", types=dict)
        self.options.declare("weights", types=dict)
        self.options.declare("refs", types=dict)
        self.options.declare("loading_ref", default=1.0, types=float)

    def setup(self):
        p = self.options["project"]
        design = om.IndepVarComp()
        design.add_output("ws", val=3000.0, units="N/m**2")
        design.add_output("loading", val=0.5)
        self.add_subsystem("design", design, promotes=["*"])
        params = om.IndepVarComp()
        for path, v in parameters(p).items():
            params.add_output(input_name(path), val=v)
        self.add_subsystem("params", params, promotes=["*"])
        self.add_subsystem("constraints", ConstraintComp(project=p, loading_ref=self.options["loading_ref"]), promotes=["*"])
        self.add_subsystem("mission", MissionComp(project=p), promotes=["*"])
        self.add_subsystem("weights", WeightComp(project=p), promotes=["*"])
        w = self.options["weights"]
        obj = ObjectiveComp(weights=w, refs=self.options["refs"])
        self.add_subsystem("objective_comp", obj, promotes_outputs=["objective"])
        for k in w:
            self.connect(OBJ_SOURCE[k], f"objective_comp.{k}")


def objective_weights(spec) -> dict:
    """Normalise an objective spec (a name or ``{name: weight}``) to a weight dict."""
    if isinstance(spec, str):
        spec = {spec: 1.0}
    if not isinstance(spec, dict) or not spec:
        raise ValueError("objective must be a name or a table of {name = weight}")
    for k, v in spec.items():
        if k not in OBJECTIVES:
            raise ValueError(f"unknown objective '{k}'; choose from {OBJECTIVES}")
        if not isinstance(v, (int, float)) or v < 0:
            raise ValueError(f"objective weight for '{k}' must be a non-negative number")
    if not any(v > 0 for v in spec.values()):
        raise ValueError("at least one objective weight must be positive")
    return {k: float(v) for k, v in spec.items()}
