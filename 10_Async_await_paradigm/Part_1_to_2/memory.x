/* QEMU's stm32vldiscovery machine behaves like an STM32F100-class device.
 *
 * Flash: 64 KiB @ 0x0800_0000
 * RAM:    8 KiB @ 0x2000_0000
 */
MEMORY
{
    FLASH : ORIGIN = 0x08000000, LENGTH = 64K
    RAM   : ORIGIN = 0x20000000, LENGTH = 8K
}
