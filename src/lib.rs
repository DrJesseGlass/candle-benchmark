//! # candle-benchmarks
//!
//! Performance benchmarking and analysis tools for Candle inference.
//!
//! This crate provides tools to:
//! - Benchmark Candle model inference across different configurations
//! - Compare KV cache implementations, quantization methods, and backends
//! - Test performance across native and WASM targets
//! - Generate reproducible performance reports
//!
//! ## Quick Start
//!
//! ```bash
//! # Benchmark a Mistral model with different KV cache implementations
//! candle-bench --model mistral-7b --test kv-cache-comparison
//!
//! # Compare results between runs
//! candle-compare baseline.json optimized.json
//! ```

pub mod config;
pub mod metrics;
pub mod runners;
pub mod models;
pub mod output;

pub use config::{BenchmarkConfig, ModelConfig, TestConfig};
pub use metrics::{BenchmarkResults, MetricCollector, PerformanceMetrics};
pub use runners::{SimpleRunner, BenchmarkRunner};

use anyhow::Result;

/// Main benchmark suite orchestrator
pub struct BenchmarkSuite {
    config: BenchmarkConfig,
    runner: Box<dyn BenchmarkRunner>,
}

impl BenchmarkSuite {
    pub fn new(config: BenchmarkConfig) -> Result<Self> {
        let runner = Box::new(SimpleRunner::new().expect("Failed to initialize DirectCandleRunner"));
        Ok( Self { config, runner } )
    }

    pub async fn run(&mut self) -> Result<BenchmarkResults> {
        let mut collector = MetricCollector::new();

        for model_config in &self.config.models {
            for test_config in &self.config.tests {
                println!("Running {} on {}", test_config.name, model_config.name);

                let metrics = self.runner.run_benchmark(model_config, test_config).await?;
                collector.add_result(&model_config.name, &test_config.name, metrics);
            }
        }

        Ok(collector.finalize())
    }
}