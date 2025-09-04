use anyhow::Result;
use clap::Parser;
use std::path::PathBuf;

use candle_benchmarks::{
    BenchmarkSuite, BenchmarkConfig, ModelConfig, TestConfig,
    config::{OutputConfig, OutputFormat}
};

#[derive(Parser)]
#[command(name = "candle-bench")]
#[command(about = "Performance benchmarking tool for Candle ML inference")]
struct Args {
    /// Path to candle repository (defaults to ../candle)
    #[arg(long)]
    candle_path: Option<PathBuf>,

    /// Model to benchmark (mistral-7b, llama-7b, etc.)
    #[arg(long, default_value = "mistral-7b")]
    model: String,

    /// Test to run (basic, kv-cache, sequence-scaling)
    #[arg(long, default_value = "basic")]
    test: String,

    /// Number of iterations per test
    #[arg(long, default_value = "3")]
    iterations: usize,

    /// Maximum tokens to generate
    #[arg(long, default_value = "100")]
    max_tokens: usize,

    /// Temperature for generation
    #[arg(long)]
    temperature: Option<f64>,

    /// Use quantized model
    #[arg(long)]
    quantized: bool,

    /// Use flash attention
    #[arg(long)]
    flash_attn: bool,

    /// Custom model ID
    #[arg(long)]
    model_id: Option<String>,

    /// Output format (json, table, csv)
    #[arg(long, default_value = "table")]
    output: String,

    /// Save results to file
    #[arg(long)]
    output_file: Option<PathBuf>,

    /// Include raw logs in output
    #[arg(long)]
    include_logs: bool,

    /// Custom prompt for testing
    #[arg(long)]
    prompt: Option<String>,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    // Build model config
    let model_config = ModelConfig {
        name: args.model.clone(),
        model_type: match args.model.as_str() {
            s if s.contains("mistral") => candle_benchmarks::config::ModelType::Mistral,
            s if s.contains("llama") => candle_benchmarks::config::ModelType::Llama,
            s if s.contains("qwen") => candle_benchmarks::config::ModelType::Qwen,
            _ => candle_benchmarks::config::ModelType::Mistral, // Default
        },
        model_id: args.model_id,
        quantized: args.quantized,
        use_flash_attn: args.flash_attn,
    };

    // Build test config
    let test_config = match args.test.as_str() {
        "basic" => TestConfig::basic_inference(),
        "kv-cache" => TestConfig::kv_cache_comparison(),
        "sequence-scaling" => TestConfig::sequence_length_scaling(),
        _ => {
            eprintln!("Unknown test type: {}. Using basic inference.", args.test);
            TestConfig::basic_inference()
        }
    };

    let mut test_config = test_config;
    test_config.iterations = args.iterations;
    test_config.max_tokens = args.max_tokens;
    test_config.temperature = args.temperature;

    // Override prompt if provided
    if let Some(prompt) = args.prompt {
        test_config.prompts = vec![prompt];
    }

    // Build output config
    let output_format = match args.output.as_str() {
        "json" => OutputFormat::Json,
        "csv" => OutputFormat::Csv,
        _ => OutputFormat::Table,
    };

    // Store what we need before any moves
    let output_file_path = args.output_file.clone();
    let output_format_string = args.output.clone();

    // Now we can move into config
    let output_config = OutputConfig {
        format: output_format,
        file: args.output_file,
        include_raw_logs: args.include_logs,
    };

    // Build benchmark config
    let config = BenchmarkConfig {
        models: vec![model_config],
        tests: vec![test_config],
        output: output_config,
    };

    println!("🚀 Starting Candle benchmarks...");
    println!("Model: {}", args.model);
    println!("Test: {}", args.test);
    println!("Iterations: {}", args.iterations);

    if args.quantized {
        println!("Using quantized model");
    }

    if args.flash_attn {
        println!("Using flash attention");
    }

    // Run benchmarks
    let mut suite = BenchmarkSuite::new(config)?;
    let results = suite.run().await?;

    // Output results
    candle_benchmarks::output::display_results(&results, &output_format_string)?;

    if let Some(output_file) = &output_file_path {
        candle_benchmarks::output::save_results(&results, output_file, &output_format_string)?;
        println!("Results saved to: {}", output_file.display());
    }

    Ok(())
}