use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkResults {
    pub timestamp: String,
    pub system_info: SystemInfo,
    pub results: HashMap<String, HashMap<String, TestResult>>, // model -> test -> result
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemInfo {
    pub os: String,
    pub cpu: String,
    pub memory_gb: f64,
    pub gpu: Option<String>,
    pub candle_version: String,
    pub rust_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestResult {
    pub iterations: Vec<PerformanceMetrics>,
    pub summary: SummaryStatistics,
    pub raw_output: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceMetrics {
    pub total_time: Duration,
    pub prefill_time: Option<Duration>,
    pub decode_time: Option<Duration>,
    pub tokens_generated: usize,
    pub tokens_per_second: f64,
    pub memory_usage_mb: Option<f64>,
    pub gpu_memory_mb: Option<f64>,
    pub prompt_tokens: usize,
    pub context_length: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SummaryStatistics {
    pub mean_tokens_per_second: f64,
    pub std_tokens_per_second: f64,
    pub min_tokens_per_second: f64,
    pub max_tokens_per_second: f64,
    pub mean_total_time: Duration,
    pub mean_prefill_time: Option<Duration>,
    pub mean_decode_time: Option<Duration>,
    pub total_tokens_generated: usize,
}

pub struct MetricCollector {
    results: HashMap<String, HashMap<String, Vec<PerformanceMetrics>>>,
    raw_outputs: HashMap<String, HashMap<String, Vec<String>>>,
}

impl MetricCollector {
    pub fn new() -> Self {
        Self {
            results: HashMap::new(),
            raw_outputs: HashMap::new(),
        }
    }

    pub fn add_result(&mut self, model: &str, test: &str, metrics: PerformanceMetrics) {
        self.results
            .entry(model.to_string())
            .or_default()
            .entry(test.to_string())
            .or_default()
            .push(metrics);
    }

    pub fn add_raw_output(&mut self, model: &str, test: &str, output: String) {
        self.raw_outputs
            .entry(model.to_string())
            .or_default()
            .entry(test.to_string())
            .or_default()
            .push(output);
    }

    pub fn finalize(self) -> BenchmarkResults {
        let mut final_results = HashMap::new();

        for (model, tests) in self.results {
            let mut test_results = HashMap::new();

            for (test, iterations) in tests {
                let summary = calculate_summary_statistics(&iterations);
                let raw_output = self.raw_outputs
                    .get(&model)
                    .and_then(|m| m.get(&test))
                    .map(|outputs| outputs.join("\n---\n"));

                test_results.insert(test, TestResult {
                    iterations,
                    summary,
                    raw_output,
                });
            }

            final_results.insert(model, test_results);
        }

        BenchmarkResults {
            timestamp: chrono::Utc::now().to_rfc3339(),
            system_info: collect_system_info(),
            results: final_results,
        }
    }
}

fn calculate_summary_statistics(metrics: &[PerformanceMetrics]) -> SummaryStatistics {
    if metrics.is_empty() {
        return SummaryStatistics {
            mean_tokens_per_second: 0.0,
            std_tokens_per_second: 0.0,
            min_tokens_per_second: 0.0,
            max_tokens_per_second: 0.0,
            mean_total_time: Duration::from_secs(0),
            mean_prefill_time: None,
            mean_decode_time: None,
            total_tokens_generated: 0,
        };
    }

    let tokens_per_second: Vec<f64> = metrics.iter().map(|m| m.tokens_per_second).collect();
    let mean_tps = tokens_per_second.iter().sum::<f64>() / tokens_per_second.len() as f64;
    let variance = tokens_per_second.iter()
        .map(|tps| (tps - mean_tps).powi(2))
        .sum::<f64>() / tokens_per_second.len() as f64;
    let std_tps = variance.sqrt();

    let mean_total_time = Duration::from_nanos(
        (metrics.iter().map(|m| m.total_time.as_nanos()).sum::<u128>() / metrics.len() as u128) as u64
    );

    let mean_prefill_time = if metrics.iter().all(|m| m.prefill_time.is_some()) {
        Some(Duration::from_nanos(
            (metrics.iter()
                .filter_map(|m| m.prefill_time)
                .map(|d| d.as_nanos())
                .sum::<u128>() / metrics.len() as u128) as u64
        ))
    } else {
        None
    };

    let mean_decode_time = if metrics.iter().all(|m| m.decode_time.is_some()) {
        Some(Duration::from_nanos(
            (metrics.iter()
                .filter_map(|m| m.decode_time)
                .map(|d| d.as_nanos())
                .sum::<u128>() / metrics.len() as u128) as u64
        ))
    } else {
        None
    };

    SummaryStatistics {
        mean_tokens_per_second: mean_tps,
        std_tokens_per_second: std_tps,
        min_tokens_per_second: tokens_per_second.iter().fold(f64::INFINITY, |a, &b| a.min(b)),
        max_tokens_per_second: tokens_per_second.iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b)),
        mean_total_time,
        mean_prefill_time,
        mean_decode_time,
        total_tokens_generated: metrics.iter().map(|m| m.tokens_generated).sum(),
    }
}

fn collect_system_info() -> SystemInfo {
    SystemInfo {
        os: std::env::consts::OS.to_string(),
        cpu: "Unknown".to_string(), // TODO: Detect CPU
        memory_gb: 0.0, // TODO: Detect memory
        gpu: None, // TODO: Detect GPU
        candle_version: "Unknown".to_string(), // TODO: Detect from Cargo.lock
        rust_version: "Unknown".to_string(), // TODO: Detect Rust version
    }
}