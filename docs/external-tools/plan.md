# Plan for external tool hooks

:::{admonition} Design intent
:class: planned
The adapters described under [Using the tools](../external-tools.md) implement the *write, run, parse* steps below. Using them as components inside the OpenMDAO optimizer is a design sketch, not a feature.
:::

## Mechanism

Each tool is wrapped by a small adapter with three jobs: **write** an input deck from the project (and the
current design variables), **run** the executable, and **parse** the results into named outputs (a drag polar,
a wing mass, a flutter margin). The OpenMDAO model treats an adapter as a component, so the optimizer,
sensitivities and reports see it like any other discipline.

```text
project ──▶ geometry ──▶ ASWING / DUST ──▶ aero polar, loads ─┐
                    └──▶ MYSTRAN / CalculiX ──▶ structure mass ─┼──▶ weight closure ──▶ objective
                                                                 │
                                    MBDyn ──▶ dynamics ──────────┘
```

## Ground rules

* **Users bring their own installs.** The app stores the path of each executable.
* **Derivatives.** Black-box tools have no analytic derivatives. Components that call them are
  differentiated by finite differences, or replaced by a cheap surrogate fitted to a design of
  experiments and refreshed during the run.
* **Fidelity ladder.** Every adapter has a fallback built-in model, so a project always runs; the tool
  raises fidelity, it is never required.
* **Cache.** Results are keyed by the input deck, so repeated studies reuse work.
* **Units.** Adapters convert to the tool's own units at the boundary; the project stays in SI.

## Order of work

1. DUST or a vortex-lattice component for the drag polar (replaces $C_{D0}$ and $K_1$ as inputs for
   unconventional layouts).
2. MYSTRAN for a wing and fuselage mass estimate (replaces the `wing_mass_per_area` and
   `fixed_fraction` placeholders).
3. ASWING for aeroelastic sizing of slender wings (the UAV example's missing physics).
4. MBDyn and CalculiX for dynamics and detailed structures.
