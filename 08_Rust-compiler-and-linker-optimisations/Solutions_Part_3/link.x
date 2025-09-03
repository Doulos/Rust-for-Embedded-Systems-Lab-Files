MEMORY
{
    /* [TODO 3.1] Add two memory regions definitions for FLASH and SRAM*/
    FLASH (rx): ORIGIN = 0x00000000, LENGTH = 256K
    SRAM (rwx): ORIGIN = 0x20000000, LENGTH = 16K
}

/* The entry point is the reset handler */
ENTRY(_start);

SECTIONS
{
  .code ORIGIN(FLASH) :
  {
    _code = .;
    /* First entry: initial Stack Pointer value */
    LONG(ORIGIN(SRAM) + LENGTH(SRAM));

    /* Second entry: reset vector */
    /* [TODO 3.4] Add a keep directive to keep the reset vector */
    KEEP(*(.vector_table.reset_vector));

    /* [TODO 3.1] Add as a wild card to select code sections for the linked objects */
    *(.text .text.*);

    /* [TODO 3.1] Add as a wild card to select static sections for the linked objects */
    _rodata = .;
    *(.rodata .rodata.*);

    _ecode = .;
  } > FLASH

  .data : ALIGN(8)
  {
    _glob_RW = .;
    *(.data .data.*);
    _eglob_RW = .;
  } > SRAM AT>FLASH

  /* Provide the symbol for the data load address in Flash */
  PROVIDE(_sidata = LOADADDR(.data));

 .bss : ALIGN(8)
  {
    _glob_ZI = .;
    *(.bss .bss.*);
    _eglob_ZI = .;
  } > SRAM
}
