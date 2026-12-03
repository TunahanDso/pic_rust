# RS Virtual Instruments — alpha.21

Open Simulator Studio, load a 4 MHz XT RustPIC build and enable transition capture in Signals. Run or step and open Instruments. Select channel A/B from virtual GPIO register bits; not every bit corresponds to an exposed pin on every physical package. Trigger A is free-running or rising/falling, with 25% pre-trigger and a complete retained window required. A missed trigger falls back to free-running and is identified.

Measurements use time-weighted logic states in the retained window. Same-cycle transitions collapse to the final recorded state. Duty is observed HIGH duration divided by window duration; period is the mean complete rising-edge interval and frequency its reciprocal; complete pulse durations use observed edge pairs. A clipped initial level is not considered a measured edge. Direction changes suppress period and width estimates. Irregular pulses are not certified periodic. Paused capture ends conservatively at the last recorded sample; a resumed capture starts a fresh trace. Ring buffer loss is reported. CSV contains per-channel observed states and explicit window boundaries. The optional ideal 0/VDD model calculates Vmean=VDD*duty and Vrms=VDD*sqrt(duty); it is not a real or simulated analog voltage, current, resistance, or electrical safety test.

## Acceptance
1. Load Experiment 6 and run long enough to collect several RC1 PWM cycles. Compare scope period and complete pulse width to CPU PWM register-derived values; instruction-boundary sampling may shift observed edges.
2. Change channel, trigger, history and window. Verify complete trigger window and no-trigger fallback.
3. Stop capture in Signals, run CPU and verify both viewers do not extend beyond the last sample.
4. Export the displayed window, compare timestamps and observed logic states.
5. Check constant signals, truncated pulses, direction changes and empty traces. No analog or Proteus data is claimed.
