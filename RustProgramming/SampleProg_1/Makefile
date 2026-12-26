main.elf: main.rs link.ld Makefile 
	rustc --target thumbv7m-none-eabi \
	-C opt-level=0 \
	-g \
	-C target-cpu=cortex-m3 \
	-C linker=arm-none-eabi-gcc \
	-C link-arg=-Tlink.ld \
	-C link-arg=-nostartfiles \
	main.rs -o main.elf

qemu: main.elf 
	qemu-system-arm \
	-machine stm32vldiscovery \
	-nographic -kernel main.elf -S -s

gdb: 
	gdb-multiarch main.elf

.PHONY: clean
clean: 
	rm -rf main.elf main.bin main.dump .gdb_history *.o