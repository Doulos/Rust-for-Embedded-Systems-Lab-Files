.section .text
.global delay_cycles

delay_cycles:
1:  // Inner loop
    sub r0, r0, #1     // Subtract 1 from r0
    bne 1b              // If r0 is not zero, branch to inner loop start
    bx lr               // Return from function
