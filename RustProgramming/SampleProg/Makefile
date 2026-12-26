
# Makefile for Rust Programming Sample Program
# target: dependency Rust Programming Sample Program

QEMU_RR_FILE ?= boot.rr
QEMU_RR_DISK ?= boot-rr.qcow2

boot.elf: boot.rs link.ld
	make RustCompile
	make ObjCopy
	make ObjDump
RustCompile:
	rustc \
	--target thumbv7m-none-eabi \
	-C debuginfo=2 \
	-g \
	-O \
	-C linker=arm-none-eabi-gcc \
	-C link-arg=-Tlink.ld \
	-C link-arg=-nostartfiles \
	boot.rs -o boot.elf


ObjCopy:
	arm-none-eabi-objcopy -O binary boot.elf boot.bin

ObjDump: boot.elf
	arm-none-eabi-objdump -D boot.elf > boot.dump

QemuRun: boot.elf $(QEMU_RR_DISK)
	qemu-system-arm \
	-machine stm32vldiscovery \
	-nographic \
	-drive file=$(QEMU_RR_DISK),if=none,id=rr \
	-icount shift=auto,rr=record,rrfile=$(QEMU_RR_FILE),rrsnapshot=start_debugging \
	-kernel boot.elf \
	-S -s

QemuReplay: boot.elf $(QEMU_RR_DISK)
	qemu-system-arm \
	-machine stm32vldiscovery \
	-nographic \
	-drive file=$(QEMU_RR_DISK),if=none,id=rr \
	-icount shift=auto,rr=replay,rrfile=$(QEMU_RR_FILE),rrsnapshot=start_debugging \
	-kernel boot.elf \
	-S -s

GdbRun: 
	gdb-multiarch boot.elf

$(QEMU_RR_DISK):
	qemu-img create -f qcow2 $@ 16M

.PHONY: Clean QemuRun QemuReplay GdbRun
Clean:
	rm -vf boot.elf boot.bin boot.dump $(QEMU_RR_FILE) $(QEMU_RR_DISK) .gdb_history

