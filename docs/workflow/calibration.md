# Calibrating the weight model

The constraint diagram does not depend on the weight model at all: the *shape* of the envelope
comes from aerodynamics, propulsion and the requirements. The **design point** and the
**absolute weights** do. ACD's current weight model has three tunable terms
(`fixed_fraction`, `wing_mass_per_area`, `engine_specific`) and a mission fuel model. Calibrate
them against a similar aircraft you have data for.

## Procedure

1. Pick a **reference aircraft** of the same class with known takeoff weight, empty weight,
   fuel weight, wing area, installed thrust or power, and mission. Public sources:
   manufacturers' data, *Jane's*, and the data tables in {cite:t}`raymer2018`, {cite:t}`nicolai2010`
   and {cite:t}`roskam1`.
2. Enter its aerodynamics (CD0, K1, CLmax), propulsion type, engine specific weight, mission and
   constraints (the requirements it was designed to).
3. Set `engine_specific` and `wing_mass_per_area` from the reference's engine weight and wing
   weight; set `fixed_fraction` so the **empty weight** matches:

   $$f_\text{fixed} = \frac{W_E}{W_0} - \frac{W_\text{wing}}{W_0} - \frac{W_\text{eng}}{W_0}$$

4. Run the project. The **takeoff weight** should land within a few percent of the reference. If
   it does not, check the fuel fraction first: mission fuel is usually the largest source of error,
   through `sfc` and the `fixed` segment fractions.
5. Keep the calibrated project as your **baseline**. Change only the requirements and the
   configuration-specific inputs for the new design, and use the sensitivities to see where the
   calibration uncertainty hurts most.

:::{note}
Calibration makes the result *relative* to the reference: it is good for asking "how much heavier
if we add 500 kg of payload?" and poor for "what does an aircraft of a type nobody has built weigh?".
The weights model is deliberately simple so that this is obvious. The roadmap replaces it with
the component methods of {cite:t}`raymer2018` (Chapter 15) and {cite:t}`roskam1`, then with analyses by
external structures tools. See the [status page](../development/status.md).
:::

## Calibration by sensitivity

A cheaper alternative: run the project and look at `mdo_sensitivities.csv`. If the
elasticity of takeoff weight to `fixed_fraction` is 0.85 and you think the true value is 10 %
uncertain, the weight is uncertain by about 8.5 %. This identifies which uncertain inputs deserve
more effort before you trust the weights.
