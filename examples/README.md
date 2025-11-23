# Examples

This directory contains example CSV files and their converted JSONL outputs to demonstrate the various features of the csv-to-jsonl converter.

## Example Files

### Basic Examples

- **test-csv.csv** - Simple CSV with standard data
- **test-types.csv** - CSV with various data types (numbers, booleans, null)
- **test-sparse.csv** - CSV with empty rows

### Special Formats

- **test-tsv.tsv** - Tab-separated values file
- **test-no-headers.csv** - CSV without a header row
- **test-quoted.csv** - CSV with quoted fields containing commas
- **test-escaped-quotes.csv** - CSV with escaped quotes within fields

### Advanced Features

- **test-unwrap.csv** - CSV with JSON strings in fields
- **test-real-world.csv** - Real-world example with user data, preferences, and metadata

### Large Files

- **test-large.csv** - Large file with 50,000 rows for testing streaming mode

## Usage Examples

### Basic Conversion

```bash
csv-to-jsonl test-csv.csv output.jsonl
```

### With Type Inference

```bash
csv-to-jsonl --type-inference test-types.csv output.jsonl
```

### With JSON Unwrapping

```bash
csv-to-jsonl --unwrap test-unwrap.csv output.jsonl
```

### TSV File

```bash
csv-to-jsonl --delimiter tab test-tsv.tsv output.jsonl
```

### Combined Features

```bash
csv-to-jsonl --unwrap --type-inference --retain-order test-real-world.csv output.jsonl
```

### Large File with Progress

```bash
csv-to-jsonl --stream --type-inference test-large.csv output.jsonl
```

## Output Files

The `*-output.jsonl` files are example outputs demonstrating what each conversion produces. These can be inspected to see the results of different flag combinations.
