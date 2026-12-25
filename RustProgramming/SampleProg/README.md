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
