PROJECT = blink_led
BUILD_DIR = bin

CFILES = my-project.c

# TODO - you will need to edit these two lines!
DEVICE=stm32f103c6
OOCD_FILE = board/stm32f1.cfg

# External library paths
EXTERNAL_LIB_PATH = ../external/lib
EXTERNAL_INCLUDE_PATH = ../external/include

# Adds the include path for the external library
INCLUDES += -I$(EXTERNAL_INCLUDE_PATH)

# Adds the library path and the library itself to linker flags
LDLIBS += -lmy_rust_lib -static

# You shouldn't have to edit anything below here.
VPATH += $(SHARED_DIR)
INCLUDES += $(patsubst %,-I%, . $(SHARED_DIR))
OPENCM3_DIR=../libopencm3

include $(OPENCM3_DIR)/mk/genlink-config.mk
include ../rules.mk
include $(OPENCM3_DIR)/mk/genlink-rules.mk
