# From machine descriptions to physical models

When we calculated the [stator phase resistance](machine_description/assemblies.md#stator-phase-resistance)
of the FLS-364 V1, we chose two winding temperatures: 20 °C and 120 °C.
What if the temperature is the very quantity we want to calculate?

For a given current, the winding resistance determines how much heat the
current generates. A thermal model describes how that heat raises the
winding temperature and how much of it flows into the surrounding parts
of the motor. As the copper gets hotter, its resistance increases, so
the same current generates more heat.
