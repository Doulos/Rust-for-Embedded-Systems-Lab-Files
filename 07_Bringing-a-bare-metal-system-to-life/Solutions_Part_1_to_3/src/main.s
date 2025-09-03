	.text
	.syntax unified
	.eabi_attribute	67, "2.09"
	.eabi_attribute	6, 13
	.eabi_attribute	7, 77
	.eabi_attribute	8, 0
	.eabi_attribute	9, 2
	.fpu	fpv4-sp-d16
	.eabi_attribute	27, 1
	.eabi_attribute	36, 1
	.eabi_attribute	34, 1
	.eabi_attribute	17, 1
	.eabi_attribute	20, 1
	.eabi_attribute	21, 1
	.eabi_attribute	23, 3
	.eabi_attribute	24, 1
	.eabi_attribute	25, 1
	.eabi_attribute	28, 1
	.eabi_attribute	38, 1
	.eabi_attribute	14, 0
	.file	"main.225d1bb29b40c5e1-cgu.0"
	.section	.text._ZN4core10intrinsics11write_bytes18precondition_check17h76845b86ebdb2518E,"ax",%progbits
	.p2align	1
	.type	_ZN4core10intrinsics11write_bytes18precondition_check17h76845b86ebdb2518E,%function
	.code	16
	.thumb_func
_ZN4core10intrinsics11write_bytes18precondition_check17h76845b86ebdb2518E:
	.fnstart
	.save	{r7, lr}
	push	{r7, lr}
	.setfp	r7, sp
	mov	r7, sp
	.pad	#40
	sub	sp, #40
	str	r1, [sp, #4]
	mov	r1, r0
	str	r1, [sp, #8]
	cbnz	r0, .LBB0_2
	b	.LBB0_1
.LBB0_1:
	b	.LBB0_3
.LBB0_2:
	ldr	r0, [sp, #4]
	mov.w	r1, #1431655765
	and.w	r1, r1, r0, lsr #1
	subs	r0, r0, r1
	mov.w	r1, #858993459
	and.w	r1, r1, r0, lsr #2
	bic	r0, r0, #-858993460
	add	r0, r1
	add.w	r0, r0, r0, lsr #4
	bic	r0, r0, #-252645136
	mov.w	r1, #16843009
	muls	r0, r1, r0
	lsrs	r0, r0, #24
	str	r0, [sp, #36]
	ldr	r0, [sp, #36]
	cmp	r0, #1
	beq	.LBB0_4
	b	.LBB0_5
.LBB0_3:
	movw	r0, :lower16:.L__unnamed_1
	movt	r0, :upper16:.L__unnamed_1
	movs	r1, #111
	bl	_ZN4core9panicking14panic_nounwind17h7be666a6257b3ba3E
.LBB0_4:
	ldr	r0, [sp, #8]
	ldr	r1, [sp, #4]
	subs	r1, #1
	tst	r0, r1
	beq	.LBB0_6
	b	.LBB0_3
.LBB0_5:
	movw	r0, :lower16:.L__unnamed_2
	movt	r0, :upper16:.L__unnamed_2
	str	r0, [sp, #12]
	movs	r0, #1
	str	r0, [sp, #16]
	movw	r0, :lower16:.L__unnamed_3
	movt	r0, :upper16:.L__unnamed_3
	ldr	r1, [r0]
	ldr	r0, [r0, #4]
	str	r1, [sp, #28]
	str	r0, [sp, #32]
	movs	r0, #4
	str	r0, [sp, #20]
	movs	r0, #0
	str	r0, [sp, #24]
	movw	r1, :lower16:.L__unnamed_4
	movt	r1, :upper16:.L__unnamed_4
	add	r0, sp, #12
	bl	_ZN4core9panicking9panic_fmt17hae571dc37ea09dc3E
.LBB0_6:
	add	sp, #40
	pop	{r7, pc}
.Lfunc_end0:
	.size	_ZN4core10intrinsics11write_bytes18precondition_check17h76845b86ebdb2518E, .Lfunc_end0-_ZN4core10intrinsics11write_bytes18precondition_check17h76845b86ebdb2518E
	.cantunwind
	.fnend

	.section	.text._ZN4core10intrinsics19copy_nonoverlapping18precondition_check17hc16f23223f0b709dE,"ax",%progbits
	.p2align	1
	.type	_ZN4core10intrinsics19copy_nonoverlapping18precondition_check17hc16f23223f0b709dE,%function
	.code	16
	.thumb_func
_ZN4core10intrinsics19copy_nonoverlapping18precondition_check17hc16f23223f0b709dE:
	.fnstart
	.save	{r7, lr}
	push	{r7, lr}
	.setfp	r7, sp
	mov	r7, sp
	.pad	#88
	sub	sp, #88
	str	r3, [sp, #8]
	str	r2, [sp, #12]
	str	r1, [sp, #16]
	str	r0, [sp, #20]
	ldr	r1, [r7, #8]
	str	r1, [sp, #24]
	mov	r1, r0
	str	r1, [sp, #28]
	cbnz	r0, .LBB1_2
	b	.LBB1_1
.LBB1_1:
	b	.LBB1_3
.LBB1_2:
	ldr	r0, [sp, #8]
	mov.w	r1, #1431655765
	and.w	r1, r1, r0, lsr #1
	subs	r0, r0, r1
	mov.w	r1, #858993459
	and.w	r1, r1, r0, lsr #2
	bic	r0, r0, #-858993460
	add	r0, r1
	add.w	r0, r0, r0, lsr #4
	bic	r0, r0, #-252645136
	mov.w	r1, #16843009
	muls	r0, r1, r0
	lsrs	r0, r0, #24
	str	r0, [sp, #80]
	ldr	r0, [sp, #80]
	cmp	r0, #1
	beq	.LBB1_4
	b	.LBB1_5
.LBB1_3:
	b	.LBB1_7
.LBB1_4:
	ldr	r0, [sp, #28]
	ldr	r1, [sp, #8]
	subs	r1, #1
	tst	r0, r1
	beq	.LBB1_6
	b	.LBB1_3
.LBB1_5:
	movw	r0, :lower16:.L__unnamed_2
	movt	r0, :upper16:.L__unnamed_2
	str	r0, [sp, #32]
	movs	r0, #1
	str	r0, [sp, #36]
	movw	r0, :lower16:.L__unnamed_3
	movt	r0, :upper16:.L__unnamed_3
	ldr	r1, [r0]
	ldr	r0, [r0, #4]
	str	r1, [sp, #48]
	str	r0, [sp, #52]
	movs	r0, #4
	str	r0, [sp, #40]
	movs	r0, #0
	str	r0, [sp, #44]
	movw	r1, :lower16:.L__unnamed_4
	movt	r1, :upper16:.L__unnamed_4
	add	r0, sp, #32
	bl	_ZN4core9panicking9panic_fmt17hae571dc37ea09dc3E
.LBB1_6:
	ldr	r0, [sp, #16]
	mov	r1, r0
	str	r1, [sp, #4]
	cbz	r0, .LBB1_8
	b	.LBB1_9
.LBB1_7:
	movw	r0, :lower16:.L__unnamed_5
	movt	r0, :upper16:.L__unnamed_5
	movs	r1, #166
	bl	_ZN4core9panicking14panic_nounwind17h7be666a6257b3ba3E
.LBB1_8:
	b	.LBB1_10
.LBB1_9:
	ldr	r0, [sp, #8]
	mov.w	r1, #1431655765
	and.w	r1, r1, r0, lsr #1
	subs	r0, r0, r1
	mov.w	r1, #858993459
	and.w	r1, r1, r0, lsr #2
	bic	r0, r0, #-858993460
	add	r0, r1
	add.w	r0, r0, r0, lsr #4
	bic	r0, r0, #-252645136
	mov.w	r1, #16843009
	muls	r0, r1, r0
	lsrs	r0, r0, #24
	str	r0, [sp, #84]
	ldr	r0, [sp, #84]
	cmp	r0, #1
	beq	.LBB1_11
	b	.LBB1_12
.LBB1_10:
	b	.LBB1_7
.LBB1_11:
	ldr	r0, [sp, #4]
	ldr	r1, [sp, #8]
	subs	r1, #1
	tst	r0, r1
	beq	.LBB1_13
	b	.LBB1_10
.LBB1_12:
	movw	r0, :lower16:.L__unnamed_2
	movt	r0, :upper16:.L__unnamed_2
	str	r0, [sp, #56]
	movs	r0, #1
	str	r0, [sp, #60]
	movw	r0, :lower16:.L__unnamed_3
	movt	r0, :upper16:.L__unnamed_3
	ldr	r1, [r0]
	ldr	r0, [r0, #4]
	str	r1, [sp, #72]
	str	r0, [sp, #76]
	movs	r0, #4
	str	r0, [sp, #64]
	movs	r0, #0
	str	r0, [sp, #68]
	movw	r1, :lower16:.L__unnamed_4
	movt	r1, :upper16:.L__unnamed_4
	add	r0, sp, #56
	bl	_ZN4core9panicking9panic_fmt17hae571dc37ea09dc3E
.LBB1_13:
	ldr	r3, [sp, #24]
	ldr	r2, [sp, #12]
	ldr	r1, [sp, #16]
	ldr	r0, [sp, #20]
	bl	_ZN4core9ub_checks17is_nonoverlapping7runtime17h5d23607abd5dcfbaE
	cbnz	r0, .LBB1_15
	b	.LBB1_14
.LBB1_14:
	b	.LBB1_7
.LBB1_15:
	add	sp, #88
	pop	{r7, pc}
.Lfunc_end1:
	.size	_ZN4core10intrinsics19copy_nonoverlapping18precondition_check17hc16f23223f0b709dE, .Lfunc_end1-_ZN4core10intrinsics19copy_nonoverlapping18precondition_check17hc16f23223f0b709dE
	.cantunwind
	.fnend

	.section	.text._ZN4core10intrinsics8unlikely17h90a67a78b79d5720E,"ax",%progbits
	.p2align	1
	.type	_ZN4core10intrinsics8unlikely17h90a67a78b79d5720E,%function
	.code	16
	.thumb_func
_ZN4core10intrinsics8unlikely17h90a67a78b79d5720E:
	.fnstart
	bx	lr
.Lfunc_end2:
	.size	_ZN4core10intrinsics8unlikely17h90a67a78b79d5720E, .Lfunc_end2-_ZN4core10intrinsics8unlikely17h90a67a78b79d5720E
	.cantunwind
	.fnend

	.section	.text._ZN4core9ub_checks17is_nonoverlapping7runtime17h5d23607abd5dcfbaE,"ax",%progbits
	.p2align	1
	.type	_ZN4core9ub_checks17is_nonoverlapping7runtime17h5d23607abd5dcfbaE,%function
	.code	16
	.thumb_func
_ZN4core9ub_checks17is_nonoverlapping7runtime17h5d23607abd5dcfbaE:
	.fnstart
	.save	{r7, lr}
	push	{r7, lr}
	.setfp	r7, sp
	mov	r7, sp
	.pad	#32
	sub	sp, #32
	str	r0, [sp, #4]
	str	r1, [sp, #8]
	umull	r1, r0, r2, r3
	cmp	r0, #0
	it	ne
	movne	r0, #1
	str	r1, [sp, #12]
	strb	r0, [r7, #-1]
	ldrb	r0, [r7, #-1]
	lsls	r0, r0, #31
	cbnz	r0, .LBB3_2
	b	.LBB3_1
.LBB3_1:
	ldr	r0, [sp, #4]
	ldr	r1, [sp, #8]
	ldr	r2, [sp, #12]
	str	r2, [sp, #20]
	movs	r2, #1
	str	r2, [sp, #16]
	ldr	r2, [sp, #20]
	str	r2, [sp]
	cmp	r0, r1
	blo	.LBB3_4
	b	.LBB3_3
.LBB3_2:
	movw	r0, :lower16:.L__unnamed_6
	movt	r0, :upper16:.L__unnamed_6
	movs	r1, #61
	bl	_ZN4core9panicking14panic_nounwind17h7be666a6257b3ba3E
.LBB3_3:
	ldr	r0, [sp, #4]
	ldr	r1, [sp, #8]
	subs	r0, r0, r1
	str	r0, [sp, #24]
	b	.LBB3_5
.LBB3_4:
	ldr	r0, [sp, #8]
	ldr	r1, [sp, #4]
	subs	r0, r0, r1
	str	r0, [sp, #24]
	b	.LBB3_5
.LBB3_5:
	ldr	r2, [sp]
	ldr	r1, [sp, #24]
	movs	r0, #0
	cmp	r1, r2
	it	hs
	movhs	r0, #1
	add	sp, #32
	pop	{r7, pc}
.Lfunc_end3:
	.size	_ZN4core9ub_checks17is_nonoverlapping7runtime17h5d23607abd5dcfbaE, .Lfunc_end3-_ZN4core9ub_checks17is_nonoverlapping7runtime17h5d23607abd5dcfbaE
	.cantunwind
	.fnend

	.section	.text.rust_begin_unwind,"ax",%progbits
	.hidden	rust_begin_unwind
	.globl	rust_begin_unwind
	.p2align	1
	.type	rust_begin_unwind,%function
	.code	16
	.thumb_func
rust_begin_unwind:
	.fnstart
	b	.LBB4_1
.LBB4_1:
	b	.LBB4_1
.Lfunc_end4:
	.size	rust_begin_unwind, .Lfunc_end4-rust_begin_unwind
	.cantunwind
	.fnend

	.section	.text._start,"ax",%progbits
	.globl	_start
	.p2align	1
	.type	_start,%function
	.code	16
	.thumb_func
_start:
	.fnstart
	.save	{r7, lr}
	push	{r7, lr}
	.setfp	r7, sp
	mov	r7, sp
	.pad	#32
	sub	sp, #32
	movw	r3, :lower16:_glob_RW
	movt	r3, :upper16:_glob_RW
	movw	r2, :lower16:_eglob_RW
	movt	r2, :upper16:_eglob_RW
	subs	r1, r2, r3
	movs	r0, #0
	cmp	r2, r3
	it	hs
	movhs	r0, r1
	str	r0, [sp, #28]
	ldr	r0, [sp, #28]
	str	r0, [sp, #20]
	cbnz	r0, .LBB5_2
	b	.LBB5_1
.LBB5_1:
	movw	r3, :lower16:_glob_ZI
	movt	r3, :upper16:_glob_ZI
	movw	r2, :lower16:_eglob_ZI
	movt	r2, :upper16:_eglob_ZI
	subs	r1, r2, r3
	movs	r0, #0
	cmp	r2, r3
	it	hs
	movhs	r0, r1
	str	r0, [sp, #24]
	ldr	r0, [sp, #24]
	str	r0, [sp, #16]
	cbnz	r0, .LBB5_6
	b	.LBB5_5
.LBB5_2:
	movs	r0, #0
	cbnz	r0, .LBB5_4
	b	.LBB5_3
.LBB5_3:
	ldr	r0, [sp, #20]
	lsrs	r0, r0, #2
	mov	r1, sp
	str	r0, [r1]
	movw	r0, :lower16:_sidata
	movt	r0, :upper16:_sidata
	str	r0, [sp, #12]
	movw	r1, :lower16:_glob_RW
	movt	r1, :upper16:_glob_RW
	str	r1, [sp, #8]
	movs	r3, #4
	mov	r2, r3
	bl	_ZN4core10intrinsics19copy_nonoverlapping18precondition_check17hc16f23223f0b709dE
	ldr	r2, [sp, #20]
	ldr	r0, [sp, #8]
	ldr	r1, [sp, #12]
	bic	r2, r2, #3
	bl	__aeabi_memcpy4
	b	.LBB5_1
.LBB5_4:
	movw	r0, :lower16:.L__unnamed_7
	movt	r0, :upper16:.L__unnamed_7
	bl	_ZN4core9panicking11panic_const23panic_const_div_by_zero17h3693b9db27a196faE
.LBB5_5:
	bl	_ZN4main4main17had2a0f1cacd4e9edE
.LBB5_6:
	movs	r0, #0
	cbnz	r0, .LBB5_8
	b	.LBB5_7
.LBB5_7:
	movw	r0, :lower16:_glob_ZI
	movt	r0, :upper16:_glob_ZI
	str	r0, [sp, #4]
	movs	r1, #4
	bl	_ZN4core10intrinsics11write_bytes18precondition_check17h76845b86ebdb2518E
	ldr	r1, [sp, #16]
	ldr	r0, [sp, #4]
	bic	r1, r1, #3
	bl	__aeabi_memclr4
	b	.LBB5_5
.LBB5_8:
	movw	r0, :lower16:.L__unnamed_8
	movt	r0, :upper16:.L__unnamed_8
	bl	_ZN4core9panicking11panic_const23panic_const_div_by_zero17h3693b9db27a196faE
.Lfunc_end5:
	.size	_start, .Lfunc_end5-_start
	.cantunwind
	.fnend

	.section	.text._ZN4main4main17had2a0f1cacd4e9edE,"ax",%progbits
	.p2align	1
	.type	_ZN4main4main17had2a0f1cacd4e9edE,%function
	.code	16
	.thumb_func
_ZN4main4main17had2a0f1cacd4e9edE:
	.fnstart
	.save	{r7, lr}
	push	{r7, lr}
	.setfp	r7, sp
	mov	r7, sp
	.pad	#16
	sub	sp, #16
	movw	r0, #47806
	movt	r0, #51966
	str	r0, [sp, #12]
	ldr	r0, [sp, #12]
	movw	r1, :lower16:GLOB_I2
	movt	r1, :upper16:GLOB_I2
	str	r0, [r1]
	movw	r0, #52445
	movt	r0, #43707
	str	r0, [sp, #4]
	movw	r0, #13124
	movt	r0, #4386
	str	r0, [sp, #8]
	ldr	r0, [sp, #4]
	bl	reverse_bytes_sw
	str	r0, [sp]
	ldr	r0, [sp, #8]
	bl	reverse_bytes_sw
	mov	r1, r0
	ldr	r0, [sp]
	str	r1, [sp, #4]
	str	r0, [sp, #8]
	b	.LBB6_1
.LBB6_1:
	b	.LBB6_1
.Lfunc_end6:
	.size	_ZN4main4main17had2a0f1cacd4e9edE, .Lfunc_end6-_ZN4main4main17had2a0f1cacd4e9edE
	.cantunwind
	.fnend

	.section	.text.reverse_bytes_sw,"ax",%progbits
	.globl	reverse_bytes_sw
	.p2align	1
	.type	reverse_bytes_sw,%function
	.code	16
	.thumb_func
reverse_bytes_sw:
	.fnstart
	mov	r1, r0
	lsrs	r0, r1, #24
	and	r2, r1, #16711680
	orr.w	r0, r0, r2, lsr #8
	and	r2, r1, #65280
	orr.w	r0, r0, r2, lsl #8
	orr.w	r0, r0, r1, lsl #24
	bx	lr
.Lfunc_end7:
	.size	reverse_bytes_sw, .Lfunc_end7-reverse_bytes_sw
	.cantunwind
	.fnend

	.section	.text.unsused_reverse_bytes_sw,"ax",%progbits
	.globl	unsused_reverse_bytes_sw
	.p2align	1
	.type	unsused_reverse_bytes_sw,%function
	.code	16
	.thumb_func
unsused_reverse_bytes_sw:
	.fnstart
	mov	r1, r0
	lsrs	r0, r1, #24
	and	r2, r1, #16711680
	orr.w	r0, r0, r2, lsr #8
	and	r2, r1, #65280
	orr.w	r0, r0, r2, lsl #8
	orr.w	r0, r0, r1, lsl #24
	bx	lr
.Lfunc_end8:
	.size	unsused_reverse_bytes_sw, .Lfunc_end8-unsused_reverse_bytes_sw
	.cantunwind
	.fnend

	.type	.L__unnamed_1,%object
	.section	.rodata..L__unnamed_1,"a",%progbits
.L__unnamed_1:
	.ascii	"unsafe precondition(s) violated: ptr::write_bytes requires that the destination pointer is aligned and non-null"
	.size	.L__unnamed_1, 111

	.type	.L__unnamed_9,%object
	.section	.rodata..L__unnamed_9,"a",%progbits
.L__unnamed_9:
	.ascii	"is_aligned_to: align is not a power-of-two"
	.size	.L__unnamed_9, 42

	.type	.L__unnamed_2,%object
	.section	.rodata..L__unnamed_2,"a",%progbits
	.p2align	2, 0x0
.L__unnamed_2:
	.long	.L__unnamed_9
	.asciz	"*\000\000"
	.size	.L__unnamed_2, 8

	.type	.L__unnamed_3,%object
	.section	.rodata.cst8,"aM",%progbits,8
	.p2align	2, 0x0
.L__unnamed_3:
	.zero	4
	.zero	4
	.size	.L__unnamed_3, 8

	.type	.L__unnamed_10,%object
	.section	.rodata..L__unnamed_10,"a",%progbits
.L__unnamed_10:
	.ascii	"/rustc/eeb90cda1969383f56a2637cbd3037bdf598841c/library/core/src/ptr/const_ptr.rs"
	.size	.L__unnamed_10, 81

	.type	.L__unnamed_4,%object
	.section	.rodata..L__unnamed_4,"a",%progbits
	.p2align	2, 0x0
.L__unnamed_4:
	.long	.L__unnamed_10
	.asciz	"Q\000\000\000\031\006\000\000\r\000\000"
	.size	.L__unnamed_4, 16

	.type	.L__unnamed_5,%object
	.section	.rodata..L__unnamed_5,"a",%progbits
.L__unnamed_5:
	.ascii	"unsafe precondition(s) violated: ptr::copy_nonoverlapping requires that both pointer arguments are aligned and non-null and the specified memory ranges do not overlap"
	.size	.L__unnamed_5, 166

	.type	.L__unnamed_6,%object
	.section	.rodata..L__unnamed_6,"a",%progbits
.L__unnamed_6:
	.ascii	"is_nonoverlapping: `size_of::<T>() * count` overflows a usize"
	.size	.L__unnamed_6, 61

	.type	GLOB_I1,%object
	.section	.data.GLOB_I1,"aw",%progbits
	.globl	GLOB_I1
	.p2align	2, 0x0
GLOB_I1:
	.ascii	"\357\276\255\336"
	.size	GLOB_I1, 4

	.type	GLOB_I2,%object
	.section	.bss.GLOB_I2,"aw",%nobits
	.globl	GLOB_I2
	.p2align	2, 0x0
GLOB_I2:
	.zero	4
	.size	GLOB_I2, 4

	.type	.L__unnamed_11,%object
	.section	.rodata..L__unnamed_11,"a",%progbits
.L__unnamed_11:
	.ascii	"main.rs"
	.size	.L__unnamed_11, 7

	.type	.L__unnamed_7,%object
	.section	.rodata..L__unnamed_7,"a",%progbits
	.p2align	2, 0x0
.L__unnamed_7:
	.long	.L__unnamed_11
	.asciz	"\007\000\000\0001\000\000\000\021\000\000"
	.size	.L__unnamed_7, 16

	.type	.L__unnamed_8,%object
	.section	.rodata..L__unnamed_8,"a",%progbits
	.p2align	2, 0x0
.L__unnamed_8:
	.long	.L__unnamed_11
	.asciz	"\007\000\000\000=\000\000\000\021\000\000"
	.size	.L__unnamed_8, 16

	.type	RESET_VECTOR,%object
	.section	.vector_table.reset_vector,"a",%progbits
	.globl	RESET_VECTOR
	.p2align	2, 0x0
RESET_VECTOR:
	.long	_start
	.size	RESET_VECTOR, 4

	.ident	"rustc version 1.81.0 (eeb90cda1 2024-09-04)"
	.section	".note.GNU-stack","",%progbits
	.eabi_attribute	30, 5
