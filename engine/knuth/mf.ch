Metafont as `ltx` wants it: roomy, and with nobody watching. Knuth's file stays as it is.

--- Sizes.

@x
@!mem_max=30000; {greatest index in \MF's internal |mem| array;
@y
@!mem_max=3000000; {greatest index in \MF's internal |mem| array;
@z

@x
@!max_internal=100; {maximum number of internal quantities}
@!buf_size=500; {maximum number of characters simultaneously present in
@y
@!max_internal=1000; {maximum number of internal quantities}
@!buf_size=20000; {maximum number of characters simultaneously present in
@z

@x
@!stack_size=30; {maximum number of simultaneous input sources}
@!max_strings=2000; {maximum number of strings; must not exceed |max_halfword|}
@y
@!stack_size=300; {maximum number of simultaneous input sources}
@!max_strings=50000; {maximum number of strings; must not exceed |max_halfword|}
@z

@x
@!pool_size=32000; {maximum number of characters in strings, including all
@y
@!pool_size=1000000; {maximum number of characters in strings, including all
@z

@x
@!move_size=5000; {space for storing moves in a single octant}
@y
@!move_size=20000; {space for storing moves in a single octant}
@z

@x
@!gf_buf_size=800; {size of the output buffer, must be a multiple of 8}
@!file_name_size=40; {file names shouldn't be longer than this}
@y
@!gf_buf_size=16384; {size of the output buffer, must be a multiple of 8}
@!file_name_size=255; {file names shouldn't be longer than this}
@z

@x
@!path_size=300; {maximum number of knots between breakpoints of a path}
@y
@!path_size=1000; {maximum number of knots between breakpoints of a path}
@z

@x
@d mem_top==30000 {largest index in the |mem| array dumped by \.{INIMF};
@y
@d mem_top==3000000 {largest index in the |mem| array dumped by \.{INIMF};
@z

@x
@d hash_size=2100 {maximum number of symbolic tokens,
  must be less than |max_halfword-3*param_size|}
@d hash_prime=1777 {a prime number equal to about 85\pct! of |hash_size|}
@d max_in_open=6 {maximum number of input files and error insertions that
@y
@d hash_size=16384 {maximum number of symbolic tokens,
  must be less than |max_halfword-3*param_size|}
@d hash_prime=13931 {a prime number equal to about 85\pct! of |hash_size|}
@d max_in_open=25 {maximum number of input files and error insertions that
@z

@x
@d max_halfword==65535 {largest allowable value in a |halfword|}
@y
@d max_halfword==@"FFFFFFF {largest allowable value in a |halfword|}
@z

--- Nobody watches.

@x
paint_row(r,b,row_transition,n);
@y
do_nothing;
@z
