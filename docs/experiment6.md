# Experiment 6: DC motor

PIC16F887 XT 4 MHz; RA0/1/2 active-high buttons; RC1/CCP2 to L293D EN1, RC2/3 to IN1/2. PR2=249, T2CON=6, CCP2CON=12, CCPR2L=0..250 in steps of 25 (250 Hz, 10% steps). Counter parity uses &1, equivalent to %2 for unsigned integers. Initial speed zero; verify physical direction by motor lead order. Hardware PWM is not modeled in RS Simulator; only initial register setup is unit-tested. Use Proteus scope to verify actual output. The course requires C unless the instructor approves RustPIC.

`cargo run --release -- examples/experiment6/main.rs experiment6.hex`
