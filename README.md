# UNARMEd

_University of Nottingham ARM emulator for Education_

![GitHub License](https://img.shields.io/github/license/pszik/arm-teaching-emulator)
![GitHub Actions Workflow Status](https://img.shields.io/github/actions/workflow/status/pszik/arm-teaching-emulator/rustbuild.yml)
![Deps.rs Repository Dependencies](https://img.shields.io/deps-rs/repo/github/pszik/arm-teaching-emulator)

An ARM32 emulator targeting ARM7TDMI. When complete, this will provide UIs for web and console to allow assembling and running
ARM assembly files, with error messages suitable for learners.

The assembly syntax is inspired by [KoMoDo](https://brej.org/kmd/), except that labels have colons after them.

## Usage

```
```
unarmed [OPTIONS] <ASM_FILE>

Arguments:
  <ASM_FILE>  Path of assembly file to run

Options:
  -m, --memsize <MEMSIZE>          Amount of memory to allocate (e.g. 10k = 10kB, 1G = 1GB) [default: 4M]
  -c, --clock-speed <CLOCK_SPEED>  Approximate clock speed of the emulated CPU (e.g. 1kHz, 5MHz) [default: 33MHz]
      --check                      If set, assemble the source file but don't run the emulator
  -h, --help                       Print help (see more with '--help')
```

