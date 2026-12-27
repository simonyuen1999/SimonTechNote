package main

import "fmt"

func isPrime(number int) bool {
	if number < 2 {
		return false
	}
	if number == 2 {
		return true
	}
	if number%2 == 0 {
		return false
	}

	for divisor := 3; divisor*divisor <= number; divisor += 2 {
		if number%divisor == 0 {
			return false
		}
	}
	return true
}

func main() {
	fmt.Print("Prime numbers from 1 to 5000:\n")

	first := true
	for number := 1; number <= 5000; number++ {
		if isPrime(number) {
			if !first {
				fmt.Print(" ")
			}
			fmt.Print(number)
			first = false
		}
	}
	fmt.Println()
}
