use std::{collections::BTreeMap, io::Read};
fn run() -> Result<(), ()> {
    let mut input = String::new();
    std::io::stdin()
        .read_to_string(&mut input)
        .map_err(|_| ())?;
    let labels: Vec<String> = serde_json::from_str(&input).map_err(|_| ())?;
    let mut counts = BTreeMap::<String, u64>::new();
    for label in labels {
        *counts.entry(label).or_default() += 1;
    }
    let pairs: Vec<_> = counts.into_iter().collect();
    println!("{}", serde_json::to_string(&pairs).map_err(|_| ())?);
    Ok(())
}
fn main() -> std::process::ExitCode {
    if run().is_err() {
        eprintln!("invalid input");
        std::process::ExitCode::from(2)
    } else {
        std::process::ExitCode::SUCCESS
    }
}
