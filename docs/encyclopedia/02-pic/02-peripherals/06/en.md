# Register access and GPIO

TRISD bit 1=input, 0=output. PORTD writes the latch and reads pin levels. read_reg/write_reg accept only allowed SFR names (PORTC/D, TRISC/D, SSPBUF, SSPCON, SSPCON2, SSPADD, SSPSTAT, PIR1). The compiler emits bank selection. Example: RD0 output, RD4 input with an external pull-down. RD4 high drives RD0 high. Set the latch before enabling output.

<!-- practical-notes -->

Pin table: RD0=19, RD1=20, RD2=21, RD3=22, RD4=27, RD5=28, RD6=29, RD7=30. RC3=18, RC4=23. VDD=11,32; VSS=12,31; MCLR=1; OSC1=13, OSC2=14. 254=11111110b makes only RD0 output. Whole-port writes affect the latch. Use a pull resistor on real inputs.
