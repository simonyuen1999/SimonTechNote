/**
 * Print all prime numbers from 1 to 5000.
 */

function isPrime(number: number): boolean {
  if (number < 2) {
    return false;
  }
  if (number === 2) {
    return true;
  }
  if (number % 2 === 0) {
    return false;
  }

  for (let divisor = 3; divisor * divisor <= number; divisor += 2) {
    if (number % divisor === 0) {
      return false;
    }
  }
  return true;
}

function main(): void {
  const primes: number[] = [];
  for (let number = 1; number <= 5000; number += 1) {
    if (isPrime(number)) {
      primes.push(number);
    }
  }

  console.log("Prime numbers from 1 to 5000:");
  console.log(primes.join(" "));
}

main();
