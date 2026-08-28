use clap::Parser;

#[derive(Parser)]
#[command(version, about = "Decode RTCM3 GNSS RTK correction streams")]
struct Args {}

fn main() {
    let _args = Args::parse();
}
