# Hardware validation
The Experiment 6 regression compiles the PIC16F887 example and exercises RA0, RA1 and RA2 at 4 MHz in the instruction simulator. Its RC1 output is checked against a 4 ms PWM period and a 400 µs high interval at the first speed step.

| Target | Physical verification | Evidence needed |
| --- | --- | --- |
| PIC16F887 | Pending | Clock and configuration settings, PICkit model, program/verify log, RC1 capture at 0%, 10%, 50%, 100%, direction pin states |
| PIC16F877A | Pending | Board-specific firmware, clock and configuration settings, programmer model, program/verify log and measured output |

Store the tested HEX checksum, IDE version, instrument settings and trace together. The F887 example uses device-specific analog configuration registers. Electrical motor behaviour and H-bridge switching require a separate bench test.
