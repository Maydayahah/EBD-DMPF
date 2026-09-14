use std::env;
use std::path::Path;

use ebd_dmpf::dmpf::EbdDmpf;
use ebd_dmpf::experiments::run_all;
use ebd_dmpf::field::Block;
use ebd_dmpf::workload::generate_targets;

fn main() {
    let args: Vec<String> = env::args().collect();
    let command = args.get(1).map(String::as_str).unwrap_or("help");
    let result = match command {
        "demo" => demo(),
        "run-all" => run_all(Path::new(".")).map_err(|e| e.to_string()),
        _ => {
            print_help();
            Ok(())
        }
    };
    if let Err(error) = result {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}

fn demo() -> Result<(), String> {
    let protocol = EbdDmpf::default();
    let targets = generate_targets(1024, 16, "clustered", 7);
    let database: Vec<Block> = (0..1024).map(|i| Block::from_u64(i as u64 + 1)).collect();
    let weights: Vec<Block> = (0..targets.indices.len()).map(|i| Block::from_u64((i + 1) as u64)).collect();
    let (state, keys) = protocol.setup(database.len(), &targets.indices)?;
    let query = protocol.gen_round(&state, &weights, 1)?;
    let y0 = protocol.eval_share(&keys[0], &query, &database)?;
    let y1 = protocol.eval_share(&keys[1], &query, &database)?;
    let recovered = protocol.recover([y0.clone(), y1.clone()]);
    let expected = protocol.expected_value(&targets.indices, &weights, &database);
    let downlink = y0.serialize_payload(256).len() + y1.serialize_payload(256).len();
    println!("targets={}", targets.indices.len());
    println!("recovered={:?}", recovered);
    println!("expected={:?}", expected);
    println!("downlink_bytes={downlink}");
    if recovered != expected {
        return Err("recovered value does not match expected weighted retrieval".to_string());
    }
    Ok(())
}

fn print_help() {
    println!("EBD-DMPF Rust backend");
    println!("usage:");
    println!("  cargo run -- demo");
    println!("  cargo run -- run-all");
}
