"""Print all prime numbers from 1 to 100."""


def is_prime(number: int) -> bool:
    """Return True if number is prime."""
    if number < 2:
        return False
    if number == 2:
        return True
    if number % 2 == 0:
        return False

    for divisor in range(3, int(number**0.5) + 1, 2):
        if number % divisor == 0:
            return False
    return True


def main() -> None:
    primes = [number for number in range(1, 101) if is_prime(number)]
    print("Prime numbers from 1 to 100:")
    print(*primes)


if __name__ == "__main__":
    main()
