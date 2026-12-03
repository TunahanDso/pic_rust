# Virtual Circuit Lab — alpha.20

This is a limited digital topology model connected to the loaded PIC16F887 build snapshot, not an electrical solver. Save the hardware schematic, build F5, load the build in Simulator Studio, select Circuit lab.

## Supported reference circuits
- Active-high switch: RA0 (physical pin 2) to X1.1 and X2.1, X1.2 to VDD (pin 11), X2.2 to GND (pin 12), X1 Button, X2 Resistor. The inverse circuit is active-low. Only one GPIO and exactly two custom terminals on the signal net are supported.
- LED: RD0 (pin 19) to resistor terminal 1, resistor terminal 2 to LED A, LED K to GND. Active-low topology with a supply on the anode side and GPIO sink also works. A series resistor must exist; its value is not used to solve current.
- Managed Blink LED follows the virtual output.

The switch state overrides the corresponding manual input bit before CPU steps/runs, but never changes a GPIO configured as output. Release all switches or reset/load to clear states. The digital probe displays modeled strong levels and GPIO register readings separately. An unsupported or undriven net is unknown, not an inferred voltage. The model assumes ideal rails and ideal switches, cannot validate physical current or resistor values, and does not implement ADC, LCD, keypad, SPICE, or live Proteus telemetry. Existing programming interlocks remain unchanged.

## Local acceptance
1. Create the switch circuit above in Custom profile, save, build firmware that reads RA0 and toggles RD0, and load.
2. Add the LED circuit; save/rebuild/reload. Toggle the virtual button and check RD0 and LED state.
3. Verify reset releases buttons, open unsupported topology reports unknown, and manual input bits not owned by switches remain usable.
4. Confirm no programming or Proteus action is triggered from this panel.
