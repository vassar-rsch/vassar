! Example Vassar code: compute ReLU

! Define input
f32{8} input1 <- [-1.0, 2.0, -3.0, 4.0, -5.0, 6.0, -7.0, 8.0];

! Splat zeros
f32{8} zeros <- splat(0.0);

! Compute ReLU
f32{8} output <- max(input1, zeros);

! You can also do this using the built-in `relu` function
! This desugars to `max(input1, zeros)`
f32{8} output2 <- relu(input1);
