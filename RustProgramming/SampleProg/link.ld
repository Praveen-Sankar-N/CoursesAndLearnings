ENTRY(reset_handler)

MEMORY
{
  FLASH (rx) : ORIGIN = 0x08000000, LENGTH = 128K
  RAM  (rwx) : ORIGIN = 0x20000000, LENGTH = 8K
}

__stack_top = ORIGIN(RAM) + LENGTH(RAM); /* Stack top or stack start is going to be at the larger address of the RAM which is actually the */

SECTIONS
{
  .vector_table ORIGIN(FLASH) : /* Vector table is going to be placed at the beginning of the Flash memory */
  {
    LONG(__stack_top);
    KEEP(*(.vector_table))
  } > FLASH

  .text :
  {
    *(.text .text*)
    *(.rodata .rodata*)
  } > FLASH

  . = ALIGN(4);
  __sidata = LOADADDR(.data);

  .data :
  {
    __sdata = .;
    *(.data .data*)
    . = ALIGN(4);
    __edata = .;
  } > RAM AT > FLASH

  .bss :
  {
    __sbss = .;
    *(.bss .bss* COMMON)
    . = ALIGN(4);
    __ebss = .;
  } > RAM
}
