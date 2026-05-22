int _start() {
    int n = 10;
    int a = 0;
    int b = 1;

    for (int i = 0; i < n; i++) {
        int tmp = a + b;
        a = b;
        b = tmp;
    }

    // Move result into register a0
    asm volatile("mv a0, %0" : : "r"(b));
    // ECAL to halt the emulator
    asm volatile("ecall");

    while (1);
}