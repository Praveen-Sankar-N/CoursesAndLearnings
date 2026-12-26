# Sample Program

## Resources

- [UEFI Rust](https://github.com/rust-osdev/uefi-rs)
- [Rust OSDev organization](https://github.com/rust-osdev)

## Install Rust and rustup on Ubuntu

Install `rustup`, the Rust toolchain installer:

```shell
sudo apt update
sudo apt install -y curl build-essential
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Install the bare-metal target used by the Makefile:

```shell
rustup target add thumbv7em-none-eabi
```

## Programmer's Model of Arm-M Class CPUs

![Cortex-M for Beginners](image.png)

### Reference: [Cortex-M for Beginners](https://community.arm.com/cfs-file/__key/telligent-evolution-components-attachments/01-2142-00-00-00-00-52-96/White-Paper-_2D00_-Cortex_2D00_M-for-Beginners-_2D00_-2016-_2800_final-v3_2900_.pdf)

### How Does an Arm Cortex-M CPU Boot?

A Cortex-M reset process uses these main components:

1. **Flash memory** — stores the application and the vector table.
2. **SRAM** — stores the initial stack and runtime data.
3. **Vector table** — a table of word-sized addresses beginning at the
   vector-table base address.
4. **CPU registers**:
   - **MSP**: Main stack pointer.
   - **PC**: Program counter.

After reset, the processor reads the vector table:

| Vector-table entry | Loaded into | Purpose |
| --- | --- | --- |
| Offset `0x00`, first word | `MSP` | Initial main-stack-pointer value |
| Offset `0x04`, second word | `PC` | Address of the reset handler |

The reset sequence is therefore similar to:

```text
MSP = *(vector_table_base + 0)
PC  = *(vector_table_base + 4)
```

The first word is typically the address of the top of the usable SRAM,
not necessarily the first byte of SRAM. The second word is the address
of the reset handler in the application image. On Cortex-M devices, the
reset-vector address must have the Thumb state bit set; the processor
clears the PC's Thumb state bit before using it as an address.

After loading these registers, the CPU executes the reset handler. The
handler usually initializes the runtime environment, including `.data`,
`.bss`, and the system configuration, before calling `main`.

> The vector-table location is often configurable through `VTOR`.
