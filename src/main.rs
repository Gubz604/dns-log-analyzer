mod model;
mod parser;

fn main() {
    const VERSION: &str = env!("CARGO_PKG_VERSION");

    println!("DNS Log Analyzer v{VERSION}");
}
