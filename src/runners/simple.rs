use anyhow::{Context, Result};
use async_trait::async_trait;
use tokio::process::Command;

use crate::config::{ModelConfig, TestConfig, TestType, ModelType};
use crate::metrics::PerformanceMetrics;
use crate::runners::BenchmarkRunner;

pub struct SimpleRunner;

impl SimpleRunner {
    pub fn new() -> Result<Self> {
        Ok(Self)
    }

    fn get_example_name(model_type: &ModelType) -> &'static str {
        match model_type {
            ModelType::Mistral => "mistral",
            ModelType::Llama => "llama",
            ModelType::Qwen => "qwen",
        }
    }

    async fn run_candle_example(
        &self,
        model: &ModelConfig,
        test: &TestConfig,
        prompt: &str,
    ) -> Result<String> {
        let example_name = Self::get_example_name(&model.model_type);

        let mut cmd = Command::new("cargo");
        cmd.current_dir("../candle");
        cmd.args(&["run", "--release", "--example", example_name, "--"]);

        // Basic arguments
        cmd.args(&["--prompt", prompt]);
        cmd.args(&["--sample-len", &test.max_tokens.to_string()]);

        if let Some(temp) = test.temperature {
            cmd.args(&["--temperature", &temp.to_string()]);
        }

        if model.quantized {
            cmd.arg("--quantized");
        }

        if model.use_flash_attn {
            cmd.arg("--use-flash-attn");
        }

        if let Some(model_id) = &model.model_id {
            cmd.args(&["--model-id", model_id]);
        }

        let output = cmd.output().await
            .context("Failed to run candle example")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("Candle example failed: {}", stderr);
        }

        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }

    fn parse_output(&self, output: &str) -> PerformanceMetrics {
        // Simple parsing - look for the final summary line
        // Pattern: "150 tokens generated (23.45 token/s)"
        let mut tokens_generated = 0;
        let mut tokens_per_second = 0.0;

        for line in output.lines() {
            if line.contains("tokens generated") && line.contains("token/s") {
                // Try to extract numbers using simple string parsing
                if let Some(tokens_str) = line.split_whitespace().next() {
                    if let Ok(tokens) = tokens_str.parse::<usize>() {
                        tokens_generated = tokens;
                    }
                }

                // Look for tokens/sec in parentheses
                if let Some(tps_part) = line.split('(').nth(1) {
                    if let Some(tps_str) = tps_part.split_whitespace().next() {
                        if let Ok(tps) = tps_str.parse::<f64>() {
                            tokens_per_second = tps;
                        }
                    }
                }
            }
        }

        // Estimate total time from tokens per second
        let total_time = if tokens_per_second > 0.0 {
            std::time::Duration::from_secs_f64(tokens_generated as f64 / tokens_per_second)
        } else {
            std::time::Duration::from_secs(0)
        };

        PerformanceMetrics {
            total_time,
            prefill_time: None, // Not available from simple parsing
            decode_time: None,  // Not available from simple parsing
            tokens_generated,
            tokens_per_second,
            memory_usage_mb: None,
            gpu_memory_mb: None,
            prompt_tokens: 0, // Not easily extractable
            context_length: tokens_generated, // Rough estimate
        }
    }
}

#[async_trait]
impl BenchmarkRunner for SimpleRunner {
    async fn run_benchmark(
        &mut self,
        model: &ModelConfig,
        test: &TestConfig,
    ) -> Result<PerformanceMetrics> {
        let prompt = test.prompts.first()
            .context("No prompts specified in test config")?;

        println!("Running {} with model {}", test.name, model.name);

        match &test.test_type {
            TestType::BasicInference => {
                let output = self.run_candle_example(model, test, prompt).await?;
                Ok(self.parse_output(&output))
            }

            _ => {
                // For other test types, just run basic inference for now
                println!("Note: Running basic inference for test type {:?}", test.test_type);
                let output = self.run_candle_example(model, test, prompt).await?;
                Ok(self.parse_output(&output))
            }
        }
    }

    fn supports_model(&self, model: &ModelConfig) -> bool {
        matches!(model.model_type, ModelType::Mistral | ModelType::Llama | ModelType::Qwen)
    }
}