#!/bin/sh

# Kill any existing PICSimLab.AppImage process
pkill -9 -f "picsimlab" 2>/dev/null

# Start with a fresh PICSimLab instance
rm -rf ~/.picsimlab

# Removing previous compilation run's binary
rm app.bin

# Removing previous workspace
rm virtual_board.pzw

# Build the project and generate the binary
cargo build --release

# Build the project with debug symbols for a GDB session
#cargo build

# Testing if the compilation was sucessful
if [ $? -ne 0 ];

then
     echo "\033[1;91mCargo build failed see previous error messages\033[0m"
     echo "\033[1;91mPlease fix the code before proceeding with PicSimLab\033[0m"
     exit 1
fi

# Convering the ELF file into a binary
arm-none-eabi-objcopy -O binary target/thumbv7m-none-eabi/release/app app.bin

# Convering the ELF file into a binary with the debug symbols (GDB) included
#arm-none-eabi-objcopy -O binary target/thumbv7m-none-eabi/debug/app app.bin

# Refresh the picsimlab workspace
cp app.bin picsimlab_workspace/mdump_Blue_Pill_stm32f103c8t6.bin
zip -r virtual_board.pzw picsimlab_workspace

echo "\033[0;32mPICSimLab Workspace file created\033[0m"
echo "\033[0;32mLaunching PICSimLab with app.bin\033[0m"

# Start a new instance of PICSimLab
picsimlab virtual_board.pzw &

# Launch a new gnome-terminal that starts gdb with the loaded app
#xfce4-terminal --title=GDB -x gdb-multiarch target/thumbv7m-none-eabi/debug/app

# Launch a new gnome-terminal that tails the log, using a custom window title
xfce4-terminal --title=LogWatch -x watch tail -n 15 ~/.picsimlab/picsimlab_log0.txt

# stlink version
# st-flash erase
# st-flash write app.bin 0x8000000

# OpenOCD version
#openocd -f openocd.cfg -c "program app.bin reset exit 0x8000000"
