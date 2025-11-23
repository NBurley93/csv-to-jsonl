use anyhow::{Context, Result, anyhow};
use clap::Parser;
use csv::ReaderBuilder;
use indexmap::IndexMap;
use indicatif::{ProgressBar, ProgressStyle};
use serde_json::{Map, Value};
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::PathBuf;

/// Convert CSV files with headers to JSONL format
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Config {
    /// Input CSV file path
    #[arg(value_name = "INPUT")]
    input: PathBuf,

    /// Output JSONL file path
    #[arg(value_name = "OUTPUT")]
    output: PathBuf,

    /// Preserve column order from CSV headers
    #[arg(short, long)]
    retain_order: bool,

    /// Enable streaming mode with progress for large files
    #[arg(short, long)]
    stream: bool,

    /// Column delimiter (use 'tab' for tab character)
    #[arg(short, long, default_value = ",")]
    delimiter: String,

    /// Skip rows with all empty fields
    #[arg(short = 'e', long)]
    skip_empty: bool,

    /// Infer and preserve data types (numbers, booleans, null)
    #[arg(short, long)]
    type_inference: bool,

    /// Parse JSON strings into actual JSON structures
    #[arg(short, long)]
    unwrap: bool,

    /// CSV has no header row (generate field_0, field_1, ...)
    #[arg(long)]
    no_headers: bool,
}

impl Config {
    fn get_delimiter(&self) -> Result<u8> {
        match self.delimiter.as_str() {
            "tab" => Ok(b'\t'),
            "pipe" => Ok(b'|'),
            "semicolon" => Ok(b';'),
            s if s.len() == 1 => Ok(s.as_bytes()[0]),
            _ => Err(anyhow!(
                "Delimiter must be a single character or 'tab', 'pipe', 'semicolon'"
            )),
        }
    }
}

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let config = Config::parse();

    let record_count = convert_csv_to_jsonl(&config)?;

    println!(
        "Successfully converted {} to {} ({} records)",
        config.input.display(),
        config.output.display(),
        record_count
    );

    Ok(())
}

fn convert_csv_to_jsonl(config: &Config) -> Result<usize> {
    let delimiter = config.get_delimiter()?;

    // Build CSV reader with custom configuration
    let mut reader = ReaderBuilder::new()
        .delimiter(delimiter)
        .has_headers(!config.no_headers)
        .from_path(&config.input)
        .context(format!(
            "Failed to open input file: {}",
            config.input.display()
        ))?;

    // Get or generate headers
    let headers = if config.no_headers {
        // Generate field_0, field_1, etc. based on first record
        if let Some(Ok(first_record)) = reader.records().next() {
            let generated_headers: Vec<String> = (0..first_record.len())
                .map(|i| format!("field_{}", i))
                .collect();
            csv::StringRecord::from(generated_headers)
        } else {
            return Ok(0); // Empty file
        }
    } else {
        reader
            .headers()
            .context("Failed to read CSV headers")?
            .clone()
    };

    // Reset reader if we consumed first record for header generation
    if config.no_headers {
        reader = ReaderBuilder::new()
            .delimiter(delimiter)
            .has_headers(false)
            .from_path(&config.input)
            .context(format!(
                "Failed to open input file: {}",
                config.input.display()
            ))?;
    }

    // Open output file
    let output_file = File::create(&config.output).context(format!(
        "Failed to create output file: {}",
        config.output.display()
    ))?;
    let mut writer = BufWriter::new(output_file);

    // Setup progress bar if streaming mode is enabled
    let progress = if config.stream {
        let pb = ProgressBar::new_spinner();
        pb.set_style(
            ProgressStyle::default_spinner()
                .template("{spinner:.green} [{elapsed_precise}] {msg} {pos} records")
                .unwrap(),
        );
        pb.set_message("Processing");
        Some(pb)
    } else {
        None
    };

    let mut record_count = 0;

    // Process each record
    for result in reader.records() {
        let record = result.context("Failed to read CSV record")?;

        // Skip empty rows if flag is set
        if config.skip_empty && is_empty_record(&record) {
            continue;
        }

        // Create JSON and serialize based on retain_order flag
        let json_line = if config.retain_order {
            let mut map = IndexMap::new();
            for (header, field) in headers.iter().zip(record.iter()) {
                let value = if config.unwrap {
                    // Try to parse as JSON first
                    if let Some(json_value) = try_parse_json(field) {
                        json_value
                    } else if config.type_inference {
                        infer_type(field)
                    } else {
                        Value::String(field.to_string())
                    }
                } else if config.type_inference {
                    infer_type(field)
                } else {
                    Value::String(field.to_string())
                };
                map.insert(header.to_string(), value);
            }
            // Serialize IndexMap directly to preserve order
            serde_json::to_string(&map).context("Failed to serialize JSON")?
        } else {
            let mut map = Map::new();
            for (header, field) in headers.iter().zip(record.iter()) {
                let value = if config.unwrap {
                    // Try to parse as JSON first
                    if let Some(json_value) = try_parse_json(field) {
                        json_value
                    } else if config.type_inference {
                        infer_type(field)
                    } else {
                        Value::String(field.to_string())
                    }
                } else if config.type_inference {
                    infer_type(field)
                } else {
                    Value::String(field.to_string())
                };
                map.insert(header.to_string(), value);
            }
            let json_obj = Value::Object(map);
            serde_json::to_string(&json_obj).context("Failed to serialize JSON")?
        };

        writeln!(writer, "{}", json_line).context("Failed to write to output file")?;

        record_count += 1;

        // Update progress bar
        if let Some(ref pb) = progress {
            if record_count % 1000 == 0 {
                pb.set_position(record_count as u64);
            }
        }
    }

    if let Some(pb) = progress {
        pb.finish_with_message("Complete");
    }

    writer.flush().context("Failed to flush output file")?;

    Ok(record_count)
}

fn is_empty_record(record: &csv::StringRecord) -> bool {
    record.iter().all(|field| field.trim().is_empty())
}

fn try_parse_json(field: &str) -> Option<Value> {
    let trimmed = field.trim();

    // Quick rejection: only try parsing if it looks like JSON
    if trimmed.is_empty() {
        return None;
    }

    let first_char = trimmed.chars().next()?;
    if first_char != '{' && first_char != '[' {
        return None;
    }

    // Attempt to parse as JSON
    serde_json::from_str(trimmed).ok()
}

fn infer_type(field: &str) -> Value {
    let trimmed = field.trim();

    // Check for null
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("null") {
        return Value::Null;
    }

    // Check for boolean
    if trimmed.eq_ignore_ascii_case("true") {
        return Value::Bool(true);
    }
    if trimmed.eq_ignore_ascii_case("false") {
        return Value::Bool(false);
    }

    // Try to parse as integer
    if let Ok(num) = trimmed.parse::<i64>() {
        return Value::Number(num.into());
    }

    // Try to parse as float
    if let Ok(num) = trimmed.parse::<f64>() {
        if let Some(json_num) = serde_json::Number::from_f64(num) {
            return Value::Number(json_num);
        }
    }

    // Default to string
    Value::String(field.to_string())
}
