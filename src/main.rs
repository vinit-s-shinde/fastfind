use clap::Parser;

fn main() {
    let cli = ripseek::Cli::parse();
    match ripseek::execute(cli) {
        Ok(0) => {}
        Ok(code) => std::process::exit(code),
        Err(message) => {
            eprintln!("{message}");
            std::process::exit(2);
        }
    }
}
