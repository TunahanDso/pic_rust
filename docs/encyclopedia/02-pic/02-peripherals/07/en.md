# Matrix keypad and debounce

RD0–RD3 columns, RD4–RD7 rows with individual 10k pull-downs. Drive one column high and leave others as inputs. Set TRISD=255, PORTD=mask, TRISD=!mask; read rows, then release all columns. Confirm press and release after 20 ms. Multiple keys may ghost; designed for single-key input. This example scans; the calculator template includes decoding and debouncing.

<!-- practical-notes -->

Layout
1 2 3 A
4 5 6 B
7 8 9 C
* 0 # D

Column masks 1,2,4,8; row masks 16,32,64,128. 5 → ROW2+COL2 → 32|2=34. 0→128|2=130. First three columns valid; A-D rejected. Never drive opposite column levels together; two pressed keys can short outputs. Release other columns as inputs.
