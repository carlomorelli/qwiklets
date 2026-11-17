use clap::{Parser, Subcommand};
use colored::Colorize;
use qwiklets::libgrep::{Config as GrepConfig, search, search_case_insensitive};
use qwiklets::libheadtail::{Config as HeadTailConfig, head, tail};
use qwiklets::libwc::{Config as WcConfig, word_count};
use std::error::Error;
use std::fs;
use std::process;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// parse a target file and look for the input expression
    Grep {
        /// looked up expression
        query: String,
        /// target file path
        file_path: String,

        // non-positional: '-i' to ignore case
        #[arg(short, long)]
        ignore_case: bool,
    },
    /// show N first lines of a target file
    Head {
        /// number of lines
        num_lines: usize,
        /// target file path
        file_path: String,
    },
    /// show N last lines of a target file
    Tail {
        /// number of lines
        num_lines: usize,
        /// target file path
        file_path: String,
    },
    /// counts the words in a target file
    Wc {
        /// target file path
        file_path: String,
    },
}
fn main() {
    let vals = Args::parse();

    match vals.command {
        Commands::Grep { query, file_path, ignore_case } => {
            let config = GrepConfig { query, file_path, ignore_case };
            finalize(run_grep(config))
        }
        Commands::Head { num_lines, file_path } => {
            let config = HeadTailConfig { num: num_lines, file_path, is_head: true };
            finalize(run_headtail(config))
        }
        Commands::Tail { num_lines, file_path } => {
            let config = HeadTailConfig { num: num_lines, file_path, is_head: false };
            finalize(run_headtail(config))
        }
        Commands::Wc { file_path } => {
            let config = WcConfig { file_path };
            finalize(run_wc(config))
        }
    }
}

fn run_grep(config: GrepConfig) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(config.file_path)?;

    let results = if config.ignore_case {
        search_case_insensitive(&config.query, &contents)
    } else {
        search(&config.query, &contents)
    };

    for line in results {
        for word in line.split_whitespace() {
            if !config.ignore_case {
                if word.contains(&config.query) {
                    print!("{} ", word.red());
                } else {
                    print!("{} ", word);
                }
            } else {
                if word.to_lowercase().contains(&config.query.to_lowercase()) {
                    print!("{} ", word.red());
                } else {
                    print!("{} ", word);
                }
            }
        }
        println!()
    }

    Ok(())
}

fn run_headtail(config: HeadTailConfig) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(config.file_path)?;
    let lines = if config.is_head {
        head(config.num, &contents)
    } else {
        tail(config.num, &contents)
    };
    for line in lines {
        println!("{}", line);
    }
    Ok(())
}

fn run_wc(config: WcConfig) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(&config.file_path)?;
    let count = word_count(&contents);
    println!("{} {}", count, config.file_path);
    Ok(())
}

fn finalize(result: Result<(), Box<dyn Error>>) {
    if let Err(e) = result {
        eprintln!("Application error: {e}");
        process::exit(1);
    }
}
