use anyhow::Result;
use std::path::Path;
use tabled::{Table, Tabled};

use crate::metrics::BenchmarkResults;

#[derive(Tabled)]
struct ResultRow {
    model: String,
    test: String,
    iterations: usize,
    mean_tps: f64,
    std_tps: f64,
    min_tps: f64,
    max_tps: f64,
    total_tokens: usize,
    avg_time_ms: f64,
}

pub fn display_results(results: &BenchmarkResults, format: &str) -> Result<()> {
    match format {
        "json" => {
            let json = serde_json::to_string_pretty(results)?;
            println!("{}", json);
        }
        "csv" => {
            display_csv(results)?;
        }
        _ => {
            display_table(results)?;
        }
    }
    Ok(())
}

pub fn save_results(results: &BenchmarkResults, path: &Path, format: &str) -> Result<()> {
    match format {
        "json" => {
            let json = serde_json::to_string_pretty(results)?;
            std::fs::write(path, json)?;
        }
        "csv" => {
            let csv_content = generate_csv(results)?;
            std::fs::write(path, csv_content)?;
        }
        _ => {
            // Default to JSON for file output
            let json = serde_json::to_string_pretty(results)?;
            std::fs::write(path, json)?;
        }
    }
    Ok(())
}

fn display_table(results: &BenchmarkResults) -> Result<()> {
    println!("\n📊 Benchmark Results");
    println!("Timestamp: {}", results.timestamp);
    println!("System: {} | {}", results.system_info.os, results.system_info.cpu);

    if let Some(gpu) = &results.system_info.gpu {
        println!("GPU: {}", gpu);
    }

    println!();

    let rows = create_result_rows(results);

    if rows.is_empty() {
        println!("No results to display");
        return Ok(());
    }

    let table = Table::new(&rows);
    println!("{}", table);

    // Display additional details for each test
    for (model_name, model_results) in &results.results {
        for (test_name, test_result) in model_results {
            println!("\n🔍 Detailed results for {} - {}", model_name, test_name);

            if let Some(prefill_time) = test_result.summary.mean_prefill_time {
                println!("  Average prefill time: {:.2}ms", prefill_time.as_secs_f64() * 1000.0);
            }

            if let Some(decode_time) = test_result.summary.mean_decode_time {
                println!("  Average decode time: {:.2}ms", decode_time.as_secs_f64() * 1000.0);
            }

            // Show per-iteration breakdown if multiple iterations
            if test_result.iterations.len() > 1 {
                println!("  Per-iteration tokens/sec:");
                for (i, iteration) in test_result.iterations.iter().enumerate() {
                    println!("    Iteration {}: {:.2}", i + 1, iteration.tokens_per_second);
                }
            }
        }
    }

    Ok(())
}

fn display_csv(results: &BenchmarkResults) -> Result<()> {
    let csv_content = generate_csv(results)?;
    println!("{}", csv_content);
    Ok(())
}

fn generate_csv(results: &BenchmarkResults) -> Result<String> {
    let mut csv = String::new();
    csv.push_str("model,test,iterations,mean_tps,std_tps,min_tps,max_tps,total_tokens,avg_time_ms\n");

    let rows = create_result_rows(results);
    for row in rows {
        csv.push_str(&format!(
            "{},{},{},{:.2},{:.2},{:.2},{:.2},{},{:.2}\n",
            row.model, row.test, row.iterations, row.mean_tps, row.std_tps,
            row.min_tps, row.max_tps, row.total_tokens, row.avg_time_ms
        ));
    }

    Ok(csv)
}

fn create_result_rows(results: &BenchmarkResults) -> Vec<ResultRow> {
    let mut rows = Vec::new();

    for (model_name, model_results) in &results.results {
        for (test_name, test_result) in model_results {
            let summary = &test_result.summary;

            rows.push(ResultRow {
                model: model_name.clone(),
                test: test_name.clone(),
                iterations: test_result.iterations.len(),
                mean_tps: summary.mean_tokens_per_second,
                std_tps: summary.std_tokens_per_second,
                min_tps: summary.min_tokens_per_second,
                max_tps: summary.max_tokens_per_second,
                total_tokens: summary.total_tokens_generated,
                avg_time_ms: summary.mean_total_time.as_secs_f64() * 1000.0,
            });
        }
    }

    rows
}