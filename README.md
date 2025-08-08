# ARules - Association Rule Mining in Rust

A high-performance Rust implementation of association rule mining using the Apriori algorithm. This tool helps discover patterns and relationships in transaction data, commonly used for market basket analysis, recommendation systems, and data mining applications.

## Features

- **Horizontal Apriori Algorithm**: Efficient frequent itemset mining
- **Parallel Processing**: Multi-threaded execution using Rayon for improved performance
- **Flexible Input**: Supports CSV, TSV, and custom delimiters
- **Association Rule Generation**: Computes support, confidence, and lift metrics
- **JSON Output**: Structured output format for easy integration
- **Memory Optimized**: Uses optimized hash structures for large datasets

## Installation

### Prerequisites
- Rust 1.70 or higher
- Cargo package manager

### Build from Source
```bash
git clone <repository-url>
cd arules
cargo build --release
```

## Usage

### Command Line Interface

```bash
cargo run -- [OPTIONS] [INPUT_FILE]
```

#### Options

- `--minsup <VALUE>`: Minimum support threshold (count or fraction 0.0-1.0)
- `--minconf <VALUE>`: Minimum confidence threshold (0.0-1.0)  
- `--delimiter <CHAR>`: Item delimiter (default: comma for CSV, tab for TSV)
- `--max-size <SIZE>`: Maximum itemset size (default: unlimited)
- `--chunk-size <SIZE>`: Parallel processing chunk size (default: 1000)

#### Input Methods

**From file:**
```bash
cargo run -- --minsup 3 --minconf 0.5 input.csv
```

**From stdin:**
```bash
cargo run -- --minsup 0.1 --minconf 0.7 < input.csv
```

**Custom delimiter:**
```bash
cargo run -- --minsup 2 --minconf 0.6 --delimiter "|" data.txt
```

## Examples

### Example 1: Market Basket Analysis

Using the sample grocery store data (`sample_data/market_basket.csv`):

```csv
bread,milk,eggs
bread,butter
milk,eggs,cheese
bread,milk,butter,jam
eggs,cheese,yogurt
```

**Run the analysis:**
```bash
cargo run -- --minsup 3 --minconf 0.6 sample_data/market_basket.csv
```

**Sample Output:**
```json
{
  "config": {
    "min_support": 3,
    "min_confidence": 0.6,
    "max_itemset_size": null
  },
  "frequent_itemsets": [
    {
      "items": ["bread"],
      "support": 7
    },
    {
      "items": ["milk"],
      "support": 6
    },
    {
      "items": ["bread", "milk"],
      "support": 4
    }
  ],
  "rules": [
    {
      "antecedent": ["bread"],
      "consequent": ["milk"],
      "support": 4,
      "confidence": 0.571,
      "lift": 0.952
    }
  ]
}
```

**Interpretation:**
- Bread appears in 7 transactions (support=7)
- The rule "bread → milk" has 57.1% confidence, meaning when bread is purchased, milk is also purchased 57.1% of the time
- Lift of 0.952 suggests the items are slightly negatively associated

### Example 2: Online Retail Analysis

Using electronics purchase data (`sample_data/online_retail.csv`):

```bash
cargo run -- --minsup 0.2 --minconf 0.7 sample_data/online_retail.csv
```

This finds items that appear in at least 20% of transactions and generates rules with at least 70% confidence.

### Example 3: Book Genre Analysis (TSV Format)

Using tab-separated book data (`sample_data/books.tsv`):

```bash
cargo run -- --minsup 2 --minconf 0.5 --delimiter $'\t' sample_data/books.tsv
```

### Example 4: Finding Strong Associations

To find very strong patterns with high confidence:

```bash
cargo run -- --minsup 5 --minconf 0.8 --max-size 3 sample_data/market_basket.csv
```

This limits results to:
- Items appearing in at least 5 transactions
- Rules with at least 80% confidence  
- Itemsets with maximum 3 items

## Understanding the Output

### Frequent Itemsets
- **items**: The set of items that frequently appear together
- **support**: Number of transactions containing this itemset

### Association Rules
- **antecedent**: The "if" part of the rule (items purchased)
- **consequent**: The "then" part of the rule (items likely to be purchased)
- **support**: Number of transactions containing both antecedent and consequent
- **confidence**: Percentage of transactions with antecedent that also have consequent
- **lift**: Ratio of observed confidence to expected confidence (>1 indicates positive association)

## Input Data Format

### CSV Format (Default)
```csv
item1,item2,item3
item1,item4
item2,item3,item5
```

### TSV Format
```tsv
item1	item2	item3
item1	item4
item2	item3	item5
```

### Custom Delimiter
Any single character can be used as a delimiter:
```
item1|item2|item3
item1|item4
item2|item3|item5
```

## Performance Tips

1. **Minimum Support**: Higher values reduce computation time
2. **Maximum Itemset Size**: Limiting size prevents exponential growth
3. **Chunk Size**: Adjust based on your system's memory and CPU cores
4. **Data Preprocessing**: Remove rare items before analysis

## Development

### Building
```bash
cargo build          # Debug build
cargo build --release # Optimized build
```

### Testing
```bash
cargo test           # Run all tests
cargo test apriori   # Run specific tests
cargo clippy         # Lint checks
cargo fmt           # Format code
```

### Documentation
```bash
cargo doc --open     # Generate and open documentation
```

## Algorithm Details

This implementation uses the horizontal Apriori algorithm:

1. **Candidate Generation**: Creates candidate itemsets of size k+1 from frequent itemsets of size k
2. **Support Counting**: Counts occurrences of candidates in parallel chunks
3. **Pruning**: Removes candidates below minimum support threshold
4. **Rule Generation**: Creates association rules from frequent itemsets with confidence and lift calculations

The algorithm is optimized for:
- **Memory efficiency** using custom hash types
- **Parallel processing** with Rayon for multi-core systems  
- **Deterministic output** with consistent sorting
- **Large datasets** through chunked processing

## Contributing

1. Fork the repository
2. Create a feature branch
3. Add tests for new functionality
4. Run `cargo test` and `cargo clippy`
5. Submit a pull request

## License

[Add your license information here]