fn main() {
    // Na chamada ao programa receber 'H' ou 'h' como argumento.
    // O resultado será sempre exibir hora:minutos:segundos em binário no display do relógio.
    // Se 'H' for passado, o formato é o de 24 horas.
    // Se 'h' for passado, o formato é o de 12 horas.
    let args: Vec<String> = std::env::args().collect();

    if args.len() <= 1 {
        println!("Usage: bdw [H|h]");
        return;
    }

    let arg = &args[1];

    if arg != "H" && arg != "h" {
        println!("Usage: bdw [H|h]");
        return;
    }

    let now = std::time::SystemTime::now();
    let duration = now.duration_since(std::time::UNIX_EPOCH).unwrap();
    let seconds = duration.as_secs();

    let hours = (seconds / 3600) % 24;
    let minutes = (seconds / 60) % 60;
    let seconds = seconds % 60;

    let minutes = format!("{:02b}", minutes);
    let seconds = format!("{:02b}", seconds);
    if arg == "h" {
        let hours = (hours + 11) % 12 + 1;
        let hours = format!("{:02b}", hours);
        println!("{:02}:{:02}:{:02} AM", hours, minutes, seconds);
    } else {
        let hours = format!("{:02b}", hours);
        println!("{:02}:{:02}:{:02}", hours, minutes, seconds);
    }
}
