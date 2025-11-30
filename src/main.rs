use std::io::Write;
use std::str::FromStr; // вводим в область видимости две характеристики (Trait), подобны интерфейсам в Java

fn main() {
    let mut numbers = Vec::new(); // динамически расширяемый массив

    for arg in std::env::args().skip(1) {
        numbers.push(u64::from_str(&arg)
            .expect("Error parsing argument!")); //возвращается тип Result, который имеет значение Ok(e) или Err(e), в Rust нет исключений
    }

    if numbers.len() == 0 {
        writeln!(std::io::stderr(), "Usage: gcd Number ...").unwrap();
        std::process::exit(1);
    }

    let mut d = numbers[0]; // по умолчанию переменные иммутабельны
    for m in &numbers[1..] { // "&" - означает, что мы заимствуем ссылку на вектор у numbers. Переменная numbers остается владельцем вектора.
        d = gcd(d, *m); // "*" - разыменовывание ссылки(аналогично указателям в C)
    }

    println!("The greatest common divisor of {:?} is {}", numbers, d);
}

fn gcd(mut n: u64, mut m: u64) -> u64 {
    assert!(n != 0 && m!= 0);
    while m != 0 {
        if m < n {
            let t = m;
            m = n;
            n = t;
        }
        m = m % n;
    }
    n
}

#[test] // атрибут для указания метаданных(подобно аннотациям в Java)
fn test_gcd() {
    assert_eq!(gcd(12, 3), 3);
    assert_eq!(gcd(1, 7), 1);
}
