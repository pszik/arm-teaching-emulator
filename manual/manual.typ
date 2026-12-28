#import "@local/typst-uon:0.3.0": *;

#show: uon-project.with(
  title: "UNARMEd Manual 0.1.0",
  authors: ("Ian A. Knight",),
  fonts: (main: "Fira Sans", code: "Fira Mono", math: "Fira Math"),
)

#show figure.where(kind: table): set figure.caption(position: top)

#outline()

#outline(
  title: [List of tables],
  target: figure.where(kind: table),
)

= Introduction

This document gives an overview of how to use UNARMEd and how to write ARM32
assembly programs.

= Running UNARMEd

== Launching the emulator
Launch UNARMEd with the `unarmed` command. You must specify the assembly file
to load. The file extension doesn't matter, but `.s` is common. The executable
accepts the following command line options:

- `-m`, `--memsize`: Set the amount of RAM to allocate. For example, `2k` would
  set 2kB and `4M` would set 4MB. The emulator is a 32-bit system, so the maximum
  addressable memory size is approximately 3GB. The requested memory will be capped
  at this level.
- `-c`, `--clock-speed`: Set the clock speed of the emulator, for example `100Hz` or
  `5kHz`. This will only be approximate because of the delay in rendering.
- `--check`: If set, the program will assemble the source file and emit any errors,
  but will exit before actually running the emulator.

By default, the emulator will run with 4MB of memory and a clock speed of 33MHz.

== Using the emulator
The emulator is displayed in the terminal. The terminal window must be sized at least 80x32,
or an error message will show. The emulator screen is divided into four panes:

+ the *CPU* pane shows the current values of the 16 registers and four status flags;
+ the *Source* pane shows the source text of the assembled program, and indicates which line
  the current value of the program counter corresponds to;
+ the *Memory* pane shows the values of all bytes in memory; and
+ the *Terminal* pane is used for input and output with the running program.

You can focus on one pane at a time, which lets you interact with it. The TAB key cycles
through the panes in order, or you can press the number shown next to the pane's name
to focus it directly.

= ARM32 assembly

The assembly syntax is essentially the same as the standard `armasm` syntax. There
are a few directives unique to this emulator, which are described below.

== Flags
The CPU has four *flags* that can be used for condition execution. The flags track
whether the result of a previous instruction was zero (`Z`) or negative (`N`), or
whether there was a carry (`C`) or overflow (`V`).

== Condition codes
All instructions can have a *condition code* appended to the end of their mnemonic.
If an instruction has a condition code, the CPU will check the current state of the
flags and the instruction will only execute if the flags have the correct values.

#figure(
  caption: "Condition codes",
  placement: bottom,
  table(
    columns: (auto, auto, auto),
    align: (left, left, left),
    toprule(),
    table.header([*Code*], [*Meaning*], [*Flags*]),
    midrule(),
    // flags
    `EQ`, "Equal", `Z`,
    `NE`, "Not equal", `!Z`,
    `CS`, "Carry", `C`,
    `CC`, "No carry", `!C`,
    `MI`, "Negative", `N`,
    `PL`, "Non-negative", `!N`,
    `VS`, "Overflow", `V`,
    `VC`, "No overflow", `!V`,
    `HI`, "Higher (unsigned)", `C & !V`,
    `LS`, "Lower or same (unsigned)", `!C | Z`,
    `LE`, "Less than or equal", `Z | (N != V)`,
    `LT`, "Less than", `N != V`,
    `GT`, "Greater than", `!Z & (N = V)`,
    `GE`, "Greater than or equal", `N = V`,
    `AL`, "Always", "n/a",
    bottomrule(),
  ),
)


== Operands
An instruction will have one or more *operands*. These can be one of three things:

- an *immediate* value written `#42` or `#0xab12` or `#'d'`,
- a *register* from `R0` to `R15`, or one of the special register names; or
- a *shifted register* which is a register name followed by a shift size.

In the summary tables, an operand written like `Rn` must be a register name. `Op2`
can be any kind of operand above.

=== Immediate values
The 'character literal' form of immediate operand only works with single printable
ASCII characters. Escape characters are not accepted, not are characters outside the
printable range of ASCII.

=== Registers
Certain ARM registers have alternative names based on their common uses. These names
can be used in place of their number:

- `R11` is the *frame pointer*, abbreviated `FP`;
- `R13` is the *stack pointer*, abbreviated `SP`;
- `R14` is the *link register*, abbreviated `LR`; and
- `R15` is the *program counter*, abbreviated `PC`.

=== Shifted registers
A shifted register is written as a register, then a comma, then a shift specification.
@tab:shift-ops describes the different kinds of shifts; `Op` can be an immediate or a
register, but not another shifted register. An immediate shift operand cannot be larger
than 4095.

#figure(
  caption: "Shift operations",
  placement: bottom,
  table(
    columns: (auto, auto),
    align: left,
    toprule(),
    table.header([*Shift*], [*Meaning*]),
    midrule(),
    // content
    `LSL Op`, [Shift left by `Op` places, padding with 0s],
    `LSR Op`, [Shift right by `Op` places, padding with 0s],
    `ASR Op`, [Shift right by `Op` places, padding with the sign bit],
    `ROR Op`, [Rotate right by `Op` places],
    `RRX`, [Shift right by one place, padding with the current value of the carry flag],
    bottomrule(),
  ),
) <tab:shift-ops>

== Data processing instructions
Data processing instructions manipulate values in registers by applying an arithmetic
or logical operation. @tab:dp-instrs summarises all the supported data transfer operations.

The four test instructions (`CMP`, `CMN`, `TST`, `TEQ`) perform an arithmetic operation but
only set flags. Other data processing instructions can have `S` added to the end of their
mnemonic to set the flags based on the result.

#figure(
  caption: "Data processing instructions",
  placement: bottom,
  table(
    columns: (auto, auto),
    align: (left, left),
    toprule(),
    table.header([*Mnemonic*], [*Meaning*]),
    midrule(),
    // arithmetic
    `ADD Rd, Rn, Op2`, `Rd = Rn + Op2`,
    `SUB Rd, Rn, Op2`, `Rd = Rn - Op2`,
    `RSB Rd, Rn, Op2`, `Rd = Op2 - Rn`,
    midrule(),
    // logical
    `AND Rd, Rn, Op2`, `Rd = Rn & Op2`,
    `ORR Rd, Rn, Op2`, `Rd = Rn | Op2`,
    `EOR Rd, Rn, Op2`, `Rd = Rn ^ Op2`,
    `BIC Rd, Rn, Op2`, `Rd = Rn & !Op2`,
    midrule(),
    // copy
    `MOV Rd, Op2`, `Rd = Op2`,
    `MVN Rd, Op2`, `Rd = !Op2`,
    midrule(),
    // test
    `CMP Rn, Op2`, [Set flags based on `Rd - Op2`],
    `CMN Rn, Op2`, [Set flags based on `Rd + Op2`],
    `TST Rn, Op2`, [Set flags based on `Rd & Op2`],
    `TEQ Rn, Op2`, [Set flags based on `Rd ^ Op2`],
    midrule(),
    // multiply
    `MUL Rd, Rm, Rs`, `Rd = Rm * Rs`,
    `MLA Rd, Rm, Rs, Rn`, `Rd = Rm * Rs + Rn`,
    bottomrule(),
  ),
) <tab:dp-instrs>

== Single data transfer
Single data transfer instructions move data between registers and memory. They can move
full words or individual bytes. The four instructions are shown in @tab:single-data-transfer.

Addresses are specified as a base register with an optional offset as described in @tab:addresses.

#figure(
  caption: "Single data transfer instructions",
  placement: bottom,
  table(
    columns: (auto, auto),
    align: (left, left),
    toprule(),
    table.header([*Mnemonic*], [*Meaning*]),
    midrule(),
    // instructions
    `LDR Rd, Addr`, [Copy a word from `Addr` into `Rd`],
    `STR Rd, Addr`, [Copy the full value of `Rd` into `Addr`],
    `LDRB Rd, Addr`, [Copy a byte from `Addr` into `Rd`],
    `STRB Rd, Addr`, [Copy the least significant byte of `Rd` into `Addr`],
    bottomrule(),
  ),
) <tab:single-data-transfer>

#figure(
  caption: "Address formats",
  placement: bottom,
  table(
    columns: (auto, auto, auto),
    align: (left, left, left),
    toprule(),
    table.header([*Mnemonic*], [*Address*], [*Final value of `Rn`*]),
    midrule(),
    // addresses
    `[Rn]`, `Rn`, `Rn`,
    `[Rn, Op2]`, `Rn + Op2`, `Rn`,
    `[Rn, Op2]!`, `Rn + Op2`, `Rn + Op2`,
    `[Rn], Op2`, `Rn`, `Rn + Op2`,
    bottomrule(),
  ),
) <tab:addresses>

== Block data transfer
Block data transfers are used to move several register values to memory or back. The address
for the first read or write is stored in `Rd` and the registers to write are listed in braces.
@tab:block-data-transfer shows the formats.

`FD` specifies a 'full descending' stack which is ARM32's default stack method. There are other
operations available.

#figure(
  caption: "Block data transfer",
  placement: bottom,
  table(
    columns: (auto, auto),
    align: (left, left),
    toprule(),
    table.header([*Mnemonic*], [*Meaning*]),
    midrule(),
    // instructions
    `STMFD Rd, reglist`, [Write register values sequentially to memory starting at `Rd`],
    `STMFD Rd!, reglist`, [As above, but update the value of `Rd` after each write],
    `PUSH reglist`, [Shorthand for `STMFD SP!, reglist`],
    `LDMFD Rd, reglist`, [Read register values sequentially from memory starting at `Rd`],
    `LDMFD Rd!, reglist`, [As above, but update the value of `Rd` after each read],
    `POP reglist`, [Shorthand for `LDMFD SP!, reglist`],
    bottomrule(),
  ),
) <tab:block-data-transfer>

== Pseudo-operations
These operations are not real ARM instructions, but are operations that are commonly
needed when programming. The assembler will convert them into real instructions.

#figure(
  caption: "Pseudo-operations",
  placement: bottom,
  table(
    columns: (auto, auto),
    align: (left, left),
    toprule(),
    table.header([*Mnemonic*], [*Meaning*]),
    midrule(),
    // operations
    `NOP`, [Do nothing (replaced with `MOV R0, R0`)],
    `LDR Rd, =constant`, [Load a constant value into `Rd`],
    `LDR Rd, =label`, [Load the address of a label into `Rd`],
    `MOV Rn, #-n`, [Converts to `MVN Rn, #n - 1`],
    `CMP Rn, #-n`, [Converts to `CMN Rn, #n - 1`],
  ),
) <tab:pseudo-operations>

== Assembler directives
Directives do not generate actual instructions. Instead, they affect the memory layout
of the assembled binary. @tab:directives shows the available directives.

The `DEFB` directive is followed by a comma-separated sequence of strings or numbers.
Remember that strings must be null-terminated. The `DEFW` directive works in a similar way,
but does not accept strings.

#figure(
  caption: "Directives",
  placement: bottom,
  table(
    columns: (auto, auto),
    align: (left, left),
    toprule(),
    table.header([*Directive*], [*Meaning*]),
    midrule(),
    // directives
    `DEFB "hello", 0`, "Set the values of the bytes at this location",
    `DEFW 1234, 5678`, "Set the values of the words at this location",
    `DEFS x`, [Reserve the next `x` bytes of memory],
    `ENTRY`, [Specifies the first instruction to be executed],
    `ALIGN`, [Ensures the next instruction is placed on a word boundary],
    `ORIGIN 0x20`, [Specifies the address of the next instruction],
    bottomrule(),
  ),
) <tab:directives>
