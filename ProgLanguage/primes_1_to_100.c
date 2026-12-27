#include <stdbool.h>
#include <stdio.h>

static bool is_prime(int number)
{
    if (number < 2) {
        return false;
    }
    if (number == 2) {
        return true;
    }
    if (number % 2 == 0) {
        return false;
    }

    for (int divisor = 3; divisor * divisor <= number; divisor += 2) {
        if (number % divisor == 0) {
            return false;
        }
    }
    return true;
}

int main(void)
{
    printf("Prime numbers from 1 to 5000:\n");

    bool first = true;
    for (int number = 1; number <= 5000; ++number) {
        if (is_prime(number)) {
            if (!first) {
                printf(" ");
            }
            printf("%d", number);
            first = false;
        }
    }
    printf("\n");

    return 0;
}
