# CSV to JSONL Converter - Specification for Copilot Agent

## Project Overview

A command-line utility written in Rust that converts CSV files with header rows into JSONL (JSON Lines) format.

## Purpose

Convert tabulated CSV data into JSONL format where:

- The first row of the CSV contains column headers (keys)
- Each subsequent row becomes a JSON object
- Each JSON object uses the headers as keys paired with the row's values
- Each JSON object is written as a single line in the output file

## Input Format

- **File Type**: CSV (Comma-Separated Values)
- **Structure**:
  - First row contains column headers/keys
  - Subsequent rows contain data values
  - Standard CSV formatting rules apply

### Example Input (CSV)

```csv
name,age,city,country
Alice,30,New York,USA
Bob,25,London,UK
Charlie,35,Tokyo,Japan
```

## Output Format

- **File Type**: JSONL (JSON Lines)
- **Structure**:
  - Each line is a valid JSON object
  - No comma separators between objects
  - Each object represents one row from the CSV

### Example Output (JSONL)

```jsonl
{"name":"Alice","age":"30","city":"New York","country":"USA"}
{"name":"Bob","age":"25","city":"London","country":"UK"}
{"name":"Charlie","age":"35","city":"Tokyo","country":"Japan"}
```

## Functional Requirements

### Core Functionality

1. Read a CSV file from a specified path
2. Parse the first row as column headers
3. For each subsequent row:
   - Create a JSON object
   - Map each value to its corresponding header key
   - Write the JSON object as a single line to the output file

### Command-Line Interface

- Accept input CSV file path as an argument
- Accept output JSONL file path as an argument
- Provide clear error messages for invalid inputs or file operations

### Error Handling

- Handle missing or unreadable input files
- Handle invalid CSV format
- Handle file write permissions issues
- Handle rows with mismatched column counts

## Enhanced Features

### Optional Flags

The utility supports several optional flags to customize conversion behavior:

#### `--retain-order` / `-r`

Preserves the column order from CSV headers in the JSON output.

**Example:**

```bash
csv-to-jsonl --retain-order input.csv output.jsonl
```

**Output:**

```jsonl
{
  "name": "Alice",
  "age": "30",
  "city": "New York"
}
```

(Keys appear in same order as CSV: name, age, city)

#### `--stream` / `-s`

Enables streaming mode with progress indicator for large files. Shows real-time processing updates.

**Example:**

```bash
csv-to-jsonl --stream large-file.csv output.jsonl
```

#### `--delimiter <char>` / `-d`

Supports custom delimiters for non-comma-separated files. Accepts:

- Single character: `,` `|` `;`
- Named delimiters: `tab` `pipe` `semicolon`

**Example (TSV file):**

```bash
csv-to-jsonl --delimiter tab input.tsv output.jsonl
```

#### `--skip-empty` / `-e`

Skips rows where all fields are empty or contain only whitespace.

**Example:**

```bash
csv-to-jsonl --skip-empty sparse-data.csv output.jsonl
```

#### `--type-inference` / `-t`

Infers and preserves data types instead of treating all values as strings:

- Numbers: `123` → `123`, `45.6` → `45.6`
- Booleans: `true`/`false` (case-insensitive) → `true`/`false`
- Null: `null`/`NULL`/empty → `null`

**Example:**

```bash
csv-to-jsonl --type-inference input.csv output.jsonl
```

**Input:**

```csv
name,age,score,active
Alice,30,95.5,true
```

**Output:**

```jsonl
{
  "name": "Alice",
  "age": 30,
  "score": 95.5,
  "active": true
}
```

#### `--unwrap` / `-u`

Automatically detects and parses JSON strings within CSV fields into proper JSON structures. This is useful when CSV files contain JSON-encoded data that you want to work with as actual JSON objects rather than escaped strings.

**Example:**

```bash
csv-to-jsonl --unwrap input.csv output.jsonl
```

**Input:**

```csv
name,metadata,tags
Alice,"{""role"":""admin"",""level"":5}","[""user"",""developer""]"
```

**Output (without --unwrap):**

```jsonl
{
  "name": "Alice",
  "metadata": "{\"role\":\"admin\",\"level\":5}",
  "tags": "[\"user\",\"developer\"]"
}
```

**Output (with --unwrap):**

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

**Behavior:**

- Only parses valid JSON (objects `{}` and arrays `[]`)
- Invalid JSON strings remain as strings (graceful fallback)
- Works with deeply nested structures
- Combines with `--type-inference` to handle both JSON and primitive types

**Combined example:**

```bash
csv-to-jsonl --unwrap --type-inference --retain-order input.csv output.jsonl
```

#### `--no-headers`

Handles CSV files without header rows by generating field names: `field_0`, `field_1`, etc.

**Example:**

```bash
csv-to-jsonl --no-headers data.csv output.jsonl
```

**Input:**

```csv
Alice,30,New York
Bob,25,London
```

**Output:**

```jsonl
{"field_0":"Alice","field_1":"30","field_2":"New York"}
{"field_0":"Bob","field_1":"25","field_2":"London"}
```

### Combined Flags

Multiple flags can be combined for complex transformations:

```bash
csv-to-jsonl --retain-order --type-inference --skip-empty input.csv output.jsonl
```

## Technical Constraints

- **Language**: Rust
- **Scope**: Small, focused utility (single-purpose tool)
- **Dependencies**:
  - `csv` - CSV parsing
  - `serde_json` - JSON serialization
  - `clap` - Command-line argument parsing
  - `indexmap` - Ordered maps for `--retain-order`
  - `indicatif` - Progress bars for `--stream`
  - `anyhow` - Error handling

## Non-Functional Requirements

- Simple and straightforward implementation
- Clear, maintainable code
- Efficient for reasonably-sized CSV files
- Proper error reporting with context
- Backward compatible (original usage still works)

## Usage

### Basic Usage

```bash
csv-to-jsonl <INPUT> <OUTPUT>
```

### With Options

```bash
csv-to-jsonl [OPTIONS] <INPUT> <OUTPUT>
```

### Help

```bash
csv-to-jsonl --help
csv-to-jsonl --version
```

## Excel Compatibility

The utility fully supports CSV files exported from Excel, including:

- **Quoted fields with commas**: `"Developer, Team Lead"` → preserved as single field
- **Escaped quotes**: `"She said ""hello"""` → `"She said \"hello\""`
- **JSON-encoded data**: With `--unwrap`, parse nested JSON structures
- **Standard delimiters**: Comma (default), tab, pipe, semicolon

## Out of Scope

- Pretty-printing JSON (violates JSONL spec)
- Relaxed JSON parsing (single quotes, unquoted keys) - strict JSON only
- GUI interface
- Schema validation
- Multi-file batch processing
