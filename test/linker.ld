ENTRY(_start)

MEMORY {
    RAM(rwx) : ORIGIN = 0x0,
               LENGTH = 64K
}

SECTIONS { 
    .text : { *(.text*) } > RAM
    .data : { *(.data*) } > RAM
    .bss  : { *(.bss*)  } > RAM
}