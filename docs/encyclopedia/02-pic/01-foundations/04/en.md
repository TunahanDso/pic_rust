# Conditions, loops and bitwise operations

Supported: if/else, while, loop, break, continue; comparisons == != < > <= >=. & masks, | sets bits, ^ XOR, ! inverts all bits. Logical &&/|| and general bool variables are unsupported. The example blinks three times then stops. Exercise: change the count to five.

<!-- practical-notes -->

Mask: 0b00010000=16 selects RD4. 240=0b11110000 selects the high nibble. 255=0xFF all bits set; !1=254. n!=0 prevents underflow when decrementing. break exits the innermost loop.

Check: 0xA5 & 0xF0? 0xA0. 0xA0 | 0x05? 0xA5.
