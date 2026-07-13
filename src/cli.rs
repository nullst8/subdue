use clap::Parser;

/// yet another fast as fuck subdomain enumerator
#[derive(Parser, Debug)]
#[command(name = "subdue", version, about)]
pub struct Cli {
    /// target domain to enumerate
    #[arg(short, long)]
    pub domain: String,

    /// wordlist path for bruteforce enumeration
    #[arg(short, long, required_unless_present = "passive_only")]
    pub wordlist: Option<String>,

    /// max no. of concurrent DNS lookups
    #[arg(short, long, default_value_t = 200)]
    pub concurrency: usize,

    /// skip bruteforce enumeration
    #[arg(long, default_value_t = false)]
    pub passive_only: bool,

    /// output result as json
    #[arg(long, default_value_t = false)]
    pub json: bool,
}
