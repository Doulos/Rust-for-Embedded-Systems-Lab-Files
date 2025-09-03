#!/bin/sh

set -ex

cargo build --release
#cargo build
arm-none-eabi-objcopy -O binary target/thumbv7m-none-eabi/release/app app.bin
#arm-none-eabi-objcopy -O binary target/thumbv7m-none-eabi/debug/app app.bin

# stlink version
# st-flash erase
# st-flash write ${NAME}.bin 0x8000000

# OpenOCD version
# http://openocd.org/doc/html/Flash-Programming.html
openocd -f openocd.cfg -c "program app.bin reset exit 0x8000000"
