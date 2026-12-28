#import "@local/typst-uon:0.3.0": *;

#show: uon-project.with(
  title: "ARM32 Assembly Syntax",
  fonts: (main: "Fira Sans", code: "Fira Mono", math: "Fira Math"),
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
are a few directives unique to this emulator, which are described below. @code:arm-example
shows a simple program for reference.

#figure(
  caption: "Example ARM32 assembly program",
  placement: bottom,
  ```
  msg1:
    defb  "hello, world",0
  msg2:
    defb  "goodbye, universe",0
    align

    entry
  _start:
    ldr   r0, =msg1
    swi   3
    ldr   r0, =msg2
    swi   3
    swi   2
  ```,
) <code:arm-example>

== Operands
An instruction will have one or more *operands*. These can be one of three things:

- an *immediate* value written `#42` or `#0xab12` or `#'d'`,
- a *register* from `r0` to `r15`, or one of the special register names; or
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

- `r11` is the *frame pointer*, abbreviated `fp`;
- `r13` is the *stack pointer*, abbreviated `sp`;
- `r14` is the *link register*, abbreviated `lr`; and
- `r15` is the *program counter*, abbreviated `pc`.

=== Shifted registers
A shifted register is written as a register, then a comma, then a shift specification.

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
)

== Data processing instructions
Data processing instructions manipulate values in registers by applying an arithmetic
or logical operation.

#figure(
  caption: "Data processing instructions",
  placement: bottom,
  scope: "parent",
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
    // multiply
    `MUL Rd, Rm, Rs`, `Rd = Rm * Rs`,
    `MLA Rd, Rm, Rs, Rn`, `Rd = Rm * Rs + Rn`,
    bottomrule(),
  ),
) <tab:dp-instrs>
