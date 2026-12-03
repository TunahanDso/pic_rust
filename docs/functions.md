# Native subroutines (experimental)

Up to three immutable u8 arguments; unit or u8 result (tail expression). CALL/RETURN generated directly, single argument and result in W. Each function has its own statically allocated RAM slots; no recursion, reentrancy or interrupts. Calls in live binary right-hand expressions rejected to protect shared scratch RAM. Call depth checked, one level reserved for delay. Classic mid-range builds support paged flash. LCD example uses PIC MSSP master at 100 kHz (4 MHz), PCF8574A write address 0x70, conventional P0=RS/P1=RW/P2=E/P3=BL/P4..7=data mapping, with bounded flag wait and NACK trap. Mapping and protocol need Proteus and hardware verification. LCD example is not a calculator and no hardware result is claimed.

The current compiler accepts up to three immutable u8 parameters. Calls with multiple arguments evaluate left to right into caller-owned temporaries. Recursive calls remain unsupported.
