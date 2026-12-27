use crate::npc::models::{bonsai2, d3};
use clap::Parser;

/// Simple program to greet a person
#[derive(Parser, Debug, Clone)]
#[command(version, about, long_about = None)]
pub struct QuoridorCli {
    /// Load game state from file
    #[arg(short, long, default_value = None)]
    pub load_file: Option<String>,

    /// Number of times to greet
    #[arg(short, long, default_value = None)]
    pub save_file: Option<String>,

    /// Enable NPC for player-2
    #[arg(short, long, default_value = "false")]
    pub play_against_computer: bool,

    #[arg(
        long,
        default_value = crate::npc::models::DEFAULT_MODEL,
        requires = "play_against_computer",
        value_parser = [
            d3::MODEL_4B,
            d3::MODEL_2B,
            bonsai2::MODEL_27B,
            bonsai2::MODEL_9B,
        ]
    )]
    pub model: String,
}

pub fn parse() -> QuoridorCli {
    QuoridorCli::parse()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_defaults() {
        let cli = QuoridorCli::parse();
        assert_eq!(cli.load_file, None);
        assert_eq!(cli.save_file, None);
        assert!(!cli.play_against_computer);
    }
}
