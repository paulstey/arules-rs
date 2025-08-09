use arules::{apriori_horizontal, generate_rules, AprioriConfig, ItemEncoder};
use clap::{value_parser, Arg, ArgAction, Command};
use serde::Serialize;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::time::Instant;

#[derive(Serialize)]
struct OutputRule<'a> {
    antecedent: Vec<&'a str>,
    consequent: Vec<&'a str>,
    support: f64,
    confidence: f64,
    lift: f64,
    support_count: usize,
}

fn run_example() -> anyhow::Result<()> {
    println!("Running example with sample data (sample_data/market_basket.csv)");
    println!("Command: arules --minsup 3 --minconf 0.6 sample_data/market_basket.csv");
    println!();

    let sample_file = "sample_data/market_basket.csv";
    let delimiter = ",";
    let minsup_raw = "3";
    let minconf = 0.6;

    let reader: Box<dyn BufRead> = Box::new(BufReader::new(File::open(sample_file)?));

    let mut encoder = ItemEncoder::new();
    let mut transactions: Vec<Vec<u32>> = Vec::new();
    for line in reader.lines() {
        let line = line?;

        if line.trim().is_empty() {
            continue;
        }
        let items = line
            .split(delimiter)
            .map(|s| s.trim())
            .filter(|s| !s.is_empty());

        let tx = encoder.encode_transaction(items);
        if !tx.is_empty() {
            transactions.push(tx);
        }
    }

    let num_transactions = transactions.len();
    let min_support_count: usize = minsup_raw.parse()?;

    let config = AprioriConfig::new(min_support_count);
    let fis = apriori_horizontal(&transactions, &config);
    let rules = generate_rules(&fis, minconf, num_transactions);

    let output: Vec<OutputRule> = rules
        .iter()
        .map(|r| OutputRule {
            antecedent: r
                .antecedent
                .iter()
                .filter_map(|&id| encoder.decode(id))
                .collect(),
            consequent: r
                .consequent
                .iter()
                .filter_map(|&id| encoder.decode(id))
                .collect(),
            support: r.support,
            confidence: r.confidence,
            lift: r.lift,
            support_count: r.support_count,
        })
        .collect();

    println!("{}", serde_json::to_string_pretty(&output)?);
    println!();
    println!("Example complete! Use 'cargo run -- --help' for CLI options.");
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let start_instant = Instant::now();
    let matches = Command::new("arules")
        .about("Association rule mining (Apriori)")
        .arg(
            Arg::new("input")
                .help("Input CSV/TSV file; omit for stdin")
                .required(false),
        )
        .arg(
            Arg::new("delimiter")
                .long("delimiter")
                .short('d')
                .help("Item delimiter within a transaction line")
                .default_value(","),
        )
        .arg(
            Arg::new("minsup")
                .long("minsup")
                .help("Minimum support as count (integer) or fraction (0-1)")
                .required(false),
        )
        .arg(
            Arg::new("minconf")
                .long("minconf")
                .help("Minimum confidence (0-1)")
                .required(false),
        )
        .arg(
            Arg::new("max_k")
                .long("max-k")
                .help("Maximum itemset size")
                .value_parser(value_parser!(usize)),
        )
        .arg(
            Arg::new("time")
                .long("time")
                .help("Print total execution time to stderr")
                .action(ArgAction::SetTrue),
        )
        .get_matches();

    // Check if this is a default run (no arguments provided)
    if std::env::args().len() == 1 {
        return run_example();
    }

    let delimiter = matches.get_one::<String>("delimiter").unwrap().clone();
    let minconf: f64 = matches
        .get_one::<String>("minconf")
        .ok_or_else(|| anyhow::anyhow!("--minconf is required when using arguments"))?
        .parse()?;
    let minsup_raw: String = matches
        .get_one::<String>("minsup")
        .ok_or_else(|| anyhow::anyhow!("--minsup is required when using arguments"))?
        .clone();
    let reader: Box<dyn BufRead> = match matches.get_one::<String>("input") {
        Some(path) => Box::new(BufReader::new(File::open(path)?)),
        None => Box::new(BufReader::new(io::stdin())),
    };

    let mut encoder = ItemEncoder::new();
    let mut transactions: Vec<Vec<u32>> = Vec::new();
    for line in reader.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let items = line
            .split(&delimiter)
            .map(|s| s.trim())
            .filter(|s| !s.is_empty());
        let tx = encoder.encode_transaction(items);
        if !tx.is_empty() {
            transactions.push(tx);
        }
    }

    let num_transactions = transactions.len();

    // interpret minsup as count or fraction
    let min_support_count: usize = if let Ok(f) = minsup_raw.parse::<f64>() {
        if f > 0.0 && f < 1.0 {
            ((f * num_transactions as f64).ceil() as usize).max(1)
        } else {
            f as usize
        }
    } else {
        minsup_raw.parse::<usize>()?
    };

    let mut config = AprioriConfig::new(min_support_count);
    if let Some(max_k) = matches.get_one::<usize>("max_k").copied() {
        config.max_k = Some(max_k);
    }

    let fis = apriori_horizontal(&transactions, &config);

    let rules = generate_rules(&fis, minconf, num_transactions);

    // Serialize rules with decoded labels
    let output: Vec<OutputRule> = rules
        .iter()
        .map(|r| OutputRule {
            antecedent: r
                .antecedent
                .iter()
                .filter_map(|&id| encoder.decode(id))
                .collect(),
            consequent: r
                .consequent
                .iter()
                .filter_map(|&id| encoder.decode(id))
                .collect(),
            support: r.support,
            confidence: r.confidence,
            lift: r.lift,
            support_count: r.support_count,
        })
        .collect();

    // In argument-driven mode, emit only JSON on stdout
    println!("{}", serde_json::to_string_pretty(&output)?);

    if matches.get_flag("time") {
        eprintln!("Elapsed: {:.3?}", start_instant.elapsed());
    }

    // println!("Found {} rules", output.len());

    Ok(())
}
