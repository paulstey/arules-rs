# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is `arules`, a Rust implementation of association rule mining using the Apriori algorithm. The project provides both a library and CLI tool for finding frequent itemsets and generating association rules from transaction data.

## Common Development Commands

### Building and Running
- `cargo build` - Compile the project
- `cargo run -- --help` - Show CLI help
- `cargo run -- --minsup 3 --minconf 0.5 input.csv` - Run with CSV input
- `cargo run -- --minsup 0.1 --minconf 0.7 --delimiter "," < input.csv` - Run with stdin

### Testing and Quality
- `cargo test` - Run all tests
- `cargo test apriori` - Run tests matching "apriori"
- `cargo test --test cli_tests` - Run specific test file
- `cargo check` - Fast syntax and type checking
- `cargo clippy` - Lint checks
- `cargo fmt` - Format code

### Development
- `cargo doc` - Generate documentation
- `cargo bench` - Run benchmarks (if any)
- `cargo clean` - Clean build artifacts

## Architecture

### Core Modules

**`src/apriori.rs`** - Horizontal Apriori algorithm implementation
- `apriori_horizontal()` - Main algorithm entry point
- `AprioriConfig` - Configuration for minimum support, max itemset size, chunk size
- `FrequentItemset` - Represents a frequent itemset with support count
- Uses parallel processing via Rayon for performance
- Optimized with ahash for fast HashMaps/HashSets

**`src/encoder.rs`** - String-to-integer encoding for items
- `ItemEncoder` - Bidirectional mapping between strings and ItemIds (u32)
- `encode_transaction()` - Converts string items to sorted, deduplicated ItemIds
- Essential for algorithm efficiency and memory usage

**`src/rules.rs`** - Association rule generation
- `generate_rules()` - Generates rules from frequent itemsets
- `AssociationRule` - Contains antecedent, consequent, support, confidence, lift
- Uses parallel processing for rule generation

**`src/main.rs`** - CLI interface using clap
- Supports CSV/TSV input via file or stdin
- Configurable item delimiters
- JSON output format
- Flexible minimum support (count or fraction)

### Key Design Patterns

- **Parallel Processing**: Extensive use of Rayon for chunked parallel operations
- **Memory Optimization**: Custom hash types (FastHashMap/FastHashSet) using ahash
- **Type Safety**: ItemId type alias (u32) prevents mixing raw integers with encoded items
- **Deterministic Output**: Sorted itemsets and transactions for consistent results
- **Combination Generation**: Custom combinatorics for candidate generation and rule mining

### Data Flow

1. **Input Processing**: Raw text → ItemEncoder → Vec<Vec<ItemId>> transactions
2. **Frequent Itemset Mining**: Transactions → apriori_horizontal() → FrequentItemset[]
3. **Rule Generation**: FrequentItemsets → generate_rules() → AssociationRule[]
4. **Output**: Rules → JSON with decoded string labels

### Performance Characteristics

- Horizontal layout (transaction-oriented) suitable for dense datasets
- Parallel candidate counting with configurable chunk sizes
- Memory-efficient SmallVec for temporary combinations
- Optimized subset enumeration and pruning

### Testing Structure

Tests are organized in `tests/` directory:
- `apriori_tests.rs` - Core algorithm verification
- `cli_tests.rs` - End-to-end CLI testing  
- `encoder_tests.rs` - String encoding/decoding
- `rules_tests.rs` - Association rule generation

Use `cargo test` to run the full test suite, or target specific test files/functions for focused testing.