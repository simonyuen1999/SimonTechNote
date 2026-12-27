fn is_prime(number: u32) -> bool {
    if number < 2 {
        return false;
    }
    if number == 2 {
        return true;
    }
    if number % 2 == 0 {
        return false;
    }

    let mut divisor = 3;
    while divisor * divisor <= number {
        if number % divisor == 0 {
            return false;
        }
        divisor += 2;
    }
    true
}

fn main() {
    print!("Prime numbers from 1 to 5000:\n");

    let mut first = true;
    for number in 1..=5000 {
        if is_prime(number) {
            if !first {
                print!(" ");
            }
            print!("{number}");
            first = false;
        }
    }
    println!();
}
