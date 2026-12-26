
boot.elf: boot.rs link.ld
	make RustCompile
	make ObjCopy
	make ObjDump
RustCompile:
	rustc \
	--target thumbv7m-none-eabi \
	-C debuginfo=2 \
	-O \
	-C linker=arm-none-eabi-gcc \
	-C link-arg=-Tlink.ld \
	-C link-arg=-nostartfiles \
	boot.rs -o boot.elf


ObjCopy:
	arm-none-eabi-objcopy -O binary boot.elf boot.bin

ObjDump: boot.elf
	arm-none-eabi-objdump -D boot.elf > boot.dump

QemuRun: boot.elf
	qemu-system-arm \
	-machine stm32vldiscovery \
	-nographic \
	-kernel boot.elf \
	-S -s

GdbRun: 
	gdb-multiarch boot.elf


Clean:
	rm -vf boot.elf boot.bin boot.dump

