// Example Vassar code: add two vectors

// Define inputs
f32{8} input1 <- [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
f32{8} input2 <- [1.0, 1.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];

// Sum `input1` and `input2` using native SIMD
f32{8} output <- input1 + input2;

// Compute an inner product (reduction)
f32 dot_product <- reduce(output);
