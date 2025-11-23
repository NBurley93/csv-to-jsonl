# CSV to JSONL Converter

A fast, flexible command-line utility written in Rust that converts CSV files to JSONL (JSON Lines) format with advanced features for data transformation.

## Features

- 🚀 **Fast & Efficient** - Built in Rust for performance
- 📊 **Smart Type Detection** - Automatically infer numbers, booleans, and null values
- 🔄 **JSON Unwrapping** - Parse JSON strings into actual JSON structures
- 📑 **Order Preservation** - Maintain column order from CSV headers
- 🎯 **Custom Delimiters** - Support for TSV, pipe-delimited, and more
- 📈 **Progress Tracking** - Visual progress for large files
- 🎛️ **Flexible Options** - Mix and match features as needed
- ✅ **Excel Compatible** - Handles quoted fields, escaped quotes, and commas

## Installation

### From Source

```bash
git clone https://github.com/NBurley93/csv-to-jsonl.git
cd csv-to-jsonl
cargo build --release
```

The binary will be available at `target/release/csv-to-jsonl`.

### Using Cargo

```bash
cargo install --path .
```

## Quick Start

Basic conversion:

```bash
csv-to-jsonl input.csv output.jsonl
```

With type inference and order preservation:

```bash
csv-to-jsonl --type-inference --retain-order input.csv output.jsonl
```

## Usage

```
csv-to-jsonl [OPTIONS] <INPUT> <OUTPUT>

Arguments:
  <INPUT>   Input CSV file path
  <OUTPUT>  Output JSONL file path

Options:
  -r, --retain-order           Preserve column order from CSV headers
  -s, --stream                 Enable streaming mode with progress for large files
  -d, --delimiter <DELIMITER>  Column delimiter [default: ,]
  -e, --skip-empty             Skip rows with all empty fields
  -t, --type-inference         Infer and preserve data types
  -u, --unwrap                 Parse JSON strings into actual JSON structures
      --no-headers             CSV has no header row
  -h, --help                   Print help
  -V, --version                Print version
```

## Examples

### Basic Conversion

**Input** (`data.csv`):

```csv
name,age,city
Alice,30,New York
Bob,25,London
```

**Command:**

```bash
csv-to-jsonl data.csv output.jsonl
```

**Output** (`output.jsonl`):

```jsonl
{"name":"Alice","age":"30","city":"New York"}
{"name":"Bob","age":"25","city":"London"}
```

### Type Inference

Automatically detect and convert data types:

**Input:**

```csv
name,age,score,active
Alice,30,95.5,true
Bob,25,87,false
```

**Command:**

```bash
csv-to-jsonl --type-inference data.csv output.jsonl
```

**Output:**

```jsonl
{"name":"Alice","age":30,"score":95.5,"active":true}
{"name":"Bob","age":25,"score":87,"active":false}
```

### JSON Unwrapping

Parse JSON strings embedded in CSV fields:

**Input:**

```csv
name,metadata,tags
Alice,"{""role"":""admin"",""level"":5}","[""user"",""developer""]"
```

**Command:**

```bash
csv-to-jsonl --unwrap data.csv output.jsonl
```

**Output:**

```jsonl
{
  "name": "Alice",
  "metadata": {
    "role": "admin",
    "level": 5
  },
  "tags": [
    "user",
    "developer"
  ]
}
```

### Order Preservation

Keep fields in the same order as CSV headers:

**Command:**

```bash
csv-to-jsonl --retain-order data.csv output.jsonl
```

Fields will appear in output in the exact order they appear in the CSV header.

### TSV Files

Handle tab-separated values:

**Command:**

```bash
csv-to-jsonl --delimiter tab data.tsv output.jsonl
```

Other delimiters: `pipe` (`|`), `semicolon` (`;`), or any single character.

### Large Files

Show progress for large file processing:

**Command:**

```bash
csv-to-jsonl --stream large-file.csv output.jsonl
```

### Combined Features

Use multiple flags together:

**Command:**

```bash
csv-to-jsonl --unwrap --type-inference --retain-order --skip-empty data.csv output.jsonl
```

This will:

- Parse JSON strings in fields
- Infer data types (numbers, booleans, null)
- Preserve column order
- Skip empty rows

## Excel Compatibility

Fully supports CSV files exported from Excel:

- ✅ Quoted fields with commas: `"Last, First"`
- ✅ Escaped quotes: `"She said ""hello"""`
- ✅ Multi-line cells (within quotes)
- ✅ UTF-8 encoded data

## Use Cases

- **Data Pipeline Integration** - Convert CSV exports to JSONL for processing
- **API Data Preparation** - Transform CSV data for REST APIs
- **Database Imports** - Prepare data for document databases (MongoDB, etc.)
- **Machine Learning** - Convert datasets to JSONL for training
- **Log Analysis** - Transform CSV logs to JSONL for analysis tools
- **ETL Workflows** - Part of extract-transform-load pipelines

## Performance

- Handles files with millions of rows efficiently
- Streaming mode for memory-efficient processing
- Minimal overhead for simple conversions
- Progress tracking for long-running operations

## Why JSONL?

JSONL (JSON Lines) format has several advantages:

- **Streamable** - Process one line at a time
- **Appendable** - Easy to add new records
- **Language Agnostic** - Widely supported
- **Human Readable** - Each line is valid JSON
- **Tool Friendly** - Works with `jq`, `grep`, and standard Unix tools

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Related Tools

- [jq](https://stedolan.github.io/jq/) - JSON processor for filtering/transforming JSONL
- [csvkit](https://csvkit.readthedocs.io/) - Suite of CSV utilities
- [xsv](https://github.com/BurntSushi/xsv) - Fast CSV toolkit in Rust

## Author

Built with ❤️ in Rust & Copilot

Want to see what else I've worked on? Check me out [here](https://nburley.dev), or have a look at my Github profile.

## Acknowledgments

- Built with the excellent [csv](https://docs.rs/csv/) crate
- CLI powered by [clap](https://docs.rs/clap/)
- JSON handling via [serde_json](https://docs.rs/serde_json/)
