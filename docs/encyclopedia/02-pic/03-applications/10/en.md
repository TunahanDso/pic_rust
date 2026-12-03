# End-to-end calculator

Lab protocol a*b#: * adds, # evaluates. Max two digits; 99+99=198. State machine handles both operands, errors and result. Characters appear after release. Warnings about 1 s, result 3 s. JHD example uses software I2C. Tests: 12*56#→68; 99*99#→198; 0*0#→0; 123→MAX 2 DIGITS; *→INVALID INPUT. Integrated calculator and real hardware still require separate verification.

<!-- practical-notes -->

State machine: phase=0 first number, phase=1 second. Digit: previous×10+new; count limits to two. * requires first operand; # requires second. Convert result with hundreds/tens/remainder to ASCII. Extend tests with 5*7#→12, 12**→INVALID INPUT, 12*345→MAX 2 DIGITS. Verify reset after display.
