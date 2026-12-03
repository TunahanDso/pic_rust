# u8, variables and arithmetic

u8 ranges from 0 to 255. let a:u8=12; is immutable; let mut permits assignment. wrapping_add/sub explicitly wrap modulo 256: 255+1→0. Plain + and - are not supported. Two-digit addition fits in 0–198. Exercise: choose operands whose wrapped result is 0 and update the condition.

<!-- practical-notes -->

Example: 250.wrapping_add(10) → 4; 0.wrapping_sub(1) → 255. Check bounds before arithmetic if overflow is unwanted (e.g. do not add 10 when a >= 246). let a:u8=256 fails. Assigning an immutable local fails. Wide arithmetic needs multiple bytes on this CPU; this release does not implement it.
