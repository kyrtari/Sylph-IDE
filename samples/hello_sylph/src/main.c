/* SPDX-License-Identifier: Apache-2.0 */

#include <zephyr/kernel.h>
#include <zephyr/sys/printk.h>

#define PERIOD_MS 1000

int main(void)
{
    unsigned int count = 0;

    printk("Hello from Sylph!\n");
    printk("Board: %s\n", CONFIG_BOARD);

    while (true) {
        printk("Heartbeat %u\n", count++);
        k_msleep(PERIOD_MS);
    }

    return 0;
}
