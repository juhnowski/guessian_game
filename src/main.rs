use std::io;
use rand::Rng;
use std::cmp::Ordering;

fn main() {
    println!("Игра угадай число");

    let secret_number = rand::thread_rng().gen_range(1..=100);
//    println!("Секретное число: {secret_number}");

    loop {
        println!("Введите свое число");
        let mut guess = String::new();
        io::stdin()
            .read_line(&mut guess)
            .expect("Ошибка чтения строки");

//        let guess: u32 = guess.trim().parse().expect("Пожалуйста вводите числа");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(msg)  => {
                println!("Пожалуйста, введите число: {}",msg);
                continue;
            }
        };
        
        println!("Вы ввели: {guess}");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Это меньше загаданного!"),
            Ordering::Greater => println!("Это больше загаданного!"),
            Ordering::Equal => {
                println!("Вы выиграли!");
                break;
            }
        };
    }
}
