use clap::Parser;

#[derive(Parser, Debug)]
#[command(version, about, long_about)]
pub struct Args {
    #[arg(short, long)]
    pub axiom: String,

    #[arg(short, long)]
    pub rules: Vec<String>,
}

impl Args {
    pub fn argsparse() -> Args {
        let args = Args::parse();
        args
    }
}
