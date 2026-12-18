use std::cmp::Ordering;
use std::io;

fn main() {
    println!("Ingresa un numero?");
    let numero_rand = rand::random_range(1..=100);
    let mut vueltas = 0;

    loop {
        let mut numero = String::new();
        io::stdin().read_line(&mut numero).expect("No pude leer");
        let numero: u32 = match numero.trim().parse() {
            Ok(valor) => valor,
            Err(_) => {
                println!("Ingresa numeros");
                continue;
            }
        };

        vueltas += 1;

        if vueltas > 5 && numero != numero_rand {
            println!("Te ayudare, el numero es {numero_rand}");
        }

        match numero.cmp(&numero_rand) {
            Ordering::Less => println!("Muy bajo"),
            Ordering::Equal => {
                println!("Perfecto, lo lograste en {vueltas} vueltas!");
                break;
            }
            Ordering::Greater => println!("Muy alto"),
        }
    }
}
