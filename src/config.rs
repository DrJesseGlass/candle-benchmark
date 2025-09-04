use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkConfig {
    pub models: Vec<ModelConfig>,
    pub tests: Vec<TestConfig>,
    pub output: OutputConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelConfig {
    pub name: String,
    pub model_type: ModelType,
    pub model_id: Option<String>,
    pub quantized: bool,
    pub use_flash_attn: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ModelType {
    Mistral,
    Llama,
    Qwen,
    // Add more as needed
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestConfig {
    pub name: String,
    pub test_type: TestType,
    pub iterations: usize,
    pub prompts: Vec<String>,
    pub max_tokens: usize,
    pub temperature: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TestType {
    KvCacheComparison {
        implementations: Vec<KvCacheType>,
    },
    QuantizationComparison {
        formats: Vec<String>,
    },
    SequenceLengthScaling {
        lengths: Vec<usize>,
    },
    BasicInference,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum KvCacheType {
    Custom,
    CandleNN,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputConfig {
    pub format: OutputFormat,
    pub file: Option<std::path::PathBuf>,
    pub include_raw_logs: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OutputFormat {
    Json,
    Table,
    Csv,
}

impl Default for BenchmarkConfig {
    fn default() -> Self {
        Self {
            models: vec![ModelConfig::mistral_7b_default()],
            tests: vec![TestConfig::basic_inference()],
            output: OutputConfig::default(),
        }
    }
}

impl ModelConfig {
    pub fn mistral_7b_default() -> Self {
        Self {
            name: "mistral-7b-v0.1".to_string(),
            model_type: ModelType::Mistral,
            model_id: None,
            quantized: false,
            use_flash_attn: false,
        }
    }

    pub fn mistral_7b_quantized() -> Self {
        Self {
            name: "mistral-7b-v0.1-q4".to_string(),
            model_type: ModelType::Mistral,
            model_id: None,
            quantized: true,
            use_flash_attn: false,
        }
    }
}

impl TestConfig {
    pub fn basic_inference() -> Self {
        Self {
            name: "basic-inference".to_string(),
            test_type: TestType::BasicInference,
            iterations: 3,
            prompts: vec![
                "The capital of France is".to_string(),
                "Explain quantum computing in simple terms:".to_string(),
            ],
            max_tokens: 100,
            temperature: Some(0.7),
        }
    }

    pub fn kv_cache_comparison() -> Self {
        Self {
            name: "kv-cache-comparison".to_string(),
            test_type: TestType::KvCacheComparison {
                implementations: vec![KvCacheType::Custom, KvCacheType::CandleNN],
            },
            iterations: 5,
            prompts: vec![
                "Write a detailed explanation of machine learning:".to_string(),
            ],
            max_tokens: 500,
            temperature: Some(0.1), // Lower temp for more consistent results
        }
    }

    pub fn sequence_length_scaling() -> Self {
        Self {
            name: "sequence-length-scaling".to_string(),
            test_type: TestType::SequenceLengthScaling {
                lengths: vec![50, 100, 200, 500, 1000],
            },
            iterations: 3,
            prompts: vec![
                "Context: ".to_string() + &"This is a test sentence. ".repeat(10),
            ],
            max_tokens: 100,
            temperature: Some(0.1),
        }
    }
}

impl Default for OutputConfig {
    fn default() -> Self {
        Self {
            format: OutputFormat::Table,
            file: None,
            include_raw_logs: false,
        }
    }
}