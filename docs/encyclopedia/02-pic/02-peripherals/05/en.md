# Functions and hardware stack

Helpers accept up to three immutable u8 parameters and return unit or a u8 tail expression. CALL/RETURN and W register are used. No recursion or reentrancy; at most seven user call levels with one reserved for delay. Use a local before combining function results in binary expressions. Exercise: call increment with two different inputs.

<!-- practical-notes -->

Leave the final value expression without a semicolon; explicit return is unsupported. W passes a single parameter, then it is stored in static RAM. Frames use separate slots. The compiler checks call graph cycles. v2 emits page selection for large programs.

Exercise: increment(255) should return 0.
