use std::process::ExitCode;
use std::thread;
use std::time::Duration;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("uso: niri-status [--uma-vez]\n  sem argumentos: atualiza a cada 2 segundos (uma linha por vez)");
        return ExitCode::SUCCESS;
    }
    if args.iter().any(|a| a == "--uma-vez") {
        println!("{}", niri_status::formatar(&niri_status::coletar()));
        return ExitCode::SUCCESS;
    }
    loop {
        print!("\r{}\x1b[K", niri_status::formatar(&niri_status::coletar()));
        let _ = std::io::Write::flush(&mut std::io::stdout());
        thread::sleep(Duration::from_secs(2));
    }
}
