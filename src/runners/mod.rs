use anyhow::Result;
use async_trait::async_trait;

use crate::config::{ModelConfig, TestConfig};
use crate::metrics::PerformanceMetrics;

pub mod simple;

pub use self::simple::SimpleRunner;

/// Trait for different benchmark runners (native, WASM, etc.)
#[async_trait]
pub trait BenchmarkRunner {
    async fn run_benchmark(
        &mut self,
        model: &ModelConfig,
        test: &TestConfig,
    ) -> Result<PerformanceMetrics>;

    fn supports_model(&self, model: &ModelConfig) -> bool;
}

/// Common utilities for all runners
pub struct RunnerUtils;

impl RunnerUtils {
    pub fn estimate_tokens_per_second(
        tokens_generated: usize,
        total_time: std::time::Duration,
    ) -> f64 {
        if total_time.as_secs_f64() > 0.0 {
            tokens_generated as f64 / total_time.as_secs_f64()
        } else {
            0.0
        }
    }

    pub fn format_duration_ms(duration: std::time::Duration) -> f64 {
        duration.as_secs_f64() * 1000.0
    }
}