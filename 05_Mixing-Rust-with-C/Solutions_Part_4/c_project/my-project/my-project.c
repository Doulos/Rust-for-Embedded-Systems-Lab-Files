#include <libopencm3/stm32/rcc.h>
#include <libopencm3/stm32/gpio.h>

// [TODO] Include the library for the Rust drivers
#include "../external/include/bindings.h"

void init_clocks(void);
void init_io(void);
int main(void);

void init_clocks(void) {
  // internal oscillator (HSI) at 48MHz
  rcc_clock_setup_pll(&rcc_hsi_configs[RCC_CLOCK_HSI_48MHZ]);
  // set ABP1 divider to 2 to achieve 24MHz (must be <36MHz)
  rcc_set_ppre1(RCC_CFGR_PPRE1_HCLK_DIV2);
}

void init_io(void) {
  //Enable GPIO C for LED on PC13
  rcc_periph_clock_enable(RCC_GPIOC);
  //Set PC13 as output
  gpio_set_mode(GPIOC, GPIO_MODE_OUTPUT_2_MHZ, GPIO_CNF_OUTPUT_PUSHPULL, GPIO13);
}

int main() {
  init_clocks();
  init_io();

// [TODO] define a variable of type TuneConfig and set its content to arbitrary values
  TuneConfig my_conf;
  my_conf.pulse_width = 1000;
  my_conf.duration = 5;

// [TODO] Call the report Rust library function with the address of the variable previoulsy created as a single argument
  report(&my_conf);

  while (true) {
    //gpio_toggle(GPIOC, GPIO13);
    gpio_clear(GPIOC, GPIO13);
    for (unsigned int i=0; i<166666666; i++) { __asm__("mov r0, r0"); }
    gpio_set(GPIOC, GPIO13);
    for (unsigned int i=0; i<166666666; i++) { __asm__("mov r0, r0"); }
  }
  
  return 0;
}
