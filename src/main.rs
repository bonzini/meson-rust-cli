use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "cli-skeleton")]
#[command(about = "A skeleton CLI application using clap")]
#[command(version = std::env!("CARGO_PKG_VERSION"))]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    #[arg(short, long)]
    verbose: bool,
}

#[derive(Subcommand)]
enum Commands {
    Hello {
        #[arg(short, long)]
        name: Option<String>,
    },
}

fn main() {
    let cli = Cli::parse();

    if cli.verbose {
        println!("Verbose mode enabled");
    }

    match &cli.command {
        Some(Commands::Hello { name }) => {
            match name {
                Some(name) => println!("Hello, {}!", name),
                None => println!("Hello, World!"),
            }
        }
        None => {
            println!("No command specified. Use --help for usage information.");
        }
    }
}
