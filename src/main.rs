use clap::Parser;

fn main() {
    let cli = fastfind::Cli::parse();
    if let Err(message) = fastfind::run(cli) {
        eprintln!("{message}");
        std::process::exit(2);
    }
}
