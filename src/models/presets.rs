use crate::config::{ModelConfig, ModelType, TestConfig, TestType, KvCacheType};

/// Predefined model configurations for common benchmarking scenarios
impl ModelConfig {
    pub fn mistral_variants() -> Vec<ModelConfig> {
        vec![
            ModelConfig {
                name: "mistral-7b-v0.1".to_string(),
                model_type: ModelType::Mistral,
                model_id: Some("mistralai/Mistral-7B-v0.1".to_string()),
                quantized: false,
                use_flash_attn: false,
            },
            ModelConfig {
                name: "mistral-7b-v0.1-quantized".to_string(),
                model_type: ModelType::Mistral,
                model_id: Some("mistralai/Mistral-7B-v0.1".to_string()),
                quantized: true,
                use_flash_attn: false,
            },
            ModelConfig {
                name: "mistral-7b-instruct-v0.2".to_string(),
                model_type: ModelType::Mistral,
                model_id: Some("mistralai/Mistral-7B-Instruct-v0.2".to_string()),
                quantized: false,
                use_flash_attn: false,
            },
        ]
    }

    pub fn llama_variants() -> Vec<ModelConfig> {
        vec![
            ModelConfig {
                name: "llama-7b".to_string(),
                model_type: ModelType::Llama,
                model_id: None, // Use default
                quantized: false,
                use_flash_attn: false,
            },
            ModelConfig {
                name: "llama-7b-quantized".to_string(),
                model_type: ModelType::Llama,
                model_id: None,
                quantized: true,
                use_flash_attn: false,
            },
        ]
    }

    pub fn small_models() -> Vec<ModelConfig> {
        // Smaller models for quick testing
        vec![
            ModelConfig {
                name: "mistral-7b-q4".to_string(),
                model_type: ModelType::Mistral,
                model_id: Some("mistralai/Mistral-7B-v0.1".to_string()),
                quantized: true,
                use_flash_attn: false,
            },
        ]
    }
}

/// Predefined test configurations for common benchmarking scenarios
impl TestConfig {
    pub fn comprehensive_kv_cache_test() -> TestConfig {
        TestConfig {
            name: "comprehensive-kv-cache".to_string(),
            test_type: TestType::KvCacheComparison {
                implementations: vec![KvCacheType::Custom, KvCacheType::CandleNN],
            },
            iterations: 10,
            prompts: vec![
                "Explain the concept of machine learning in detail, covering supervised learning, unsupervised learning, and reinforcement learning approaches.".to_string(),
                "Write a comprehensive guide to Rust programming, including ownership, borrowing, and lifetimes.".to_string(),
                "Describe the process of photosynthesis in plants, including the light-dependent and light-independent reactions.".to_string(),
            ],
            max_tokens: 1000,
            temperature: Some(0.1), // Low temperature for consistent results
        }
    }

    pub fn sequence_length_stress_test() -> TestConfig {
        TestConfig {
            name: "sequence-length-stress".to_string(),
            test_type: TestType::SequenceLengthScaling {
                lengths: vec![128, 256, 512, 1024, 2048, 4096],
            },
            iterations: 5,
            prompts: vec![
                format!("Context: {} Question: What is the main topic of this text?",
                       "This is a sample sentence that will be repeated to create different context lengths. ".repeat(100))
            ],
            max_tokens: 200,
            temperature: Some(0.1),
        }
    }

    pub fn quick_smoke_test() -> TestConfig {
        TestConfig {
            name: "quick-smoke-test".to_string(),
            test_type: TestType::BasicInference,
            iterations: 1,
            prompts: vec![
                "Hello, world!".to_string(),
            ],
            max_tokens: 10,
            temperature: Some(0.0),
        }
    }

    pub fn standardized_prompts() -> Vec<String> {
        vec![
            "The capital of France is".to_string(),
            "In three sentences, explain what artificial intelligence is.".to_string(),
            "Write a Python function that calculates the factorial of a number:".to_string(),
            "Describe the water cycle:".to_string(),
            "What are the main differences between renewable and non-renewable energy sources?".to_string(),
        ]
    }

    pub fn coding_prompts() -> Vec<String> {
        vec![
            "Write a Rust function that implements binary search:".to_string(),
            "Create a Python class for a simple bank account with deposit and withdraw methods:".to_string(),
            "Implement a JavaScript function that debounces another function:".to_string(),
            "Write SQL to find the top 5 customers by total order value:".to_string(),
        ]
    }

    pub fn reasoning_prompts() -> Vec<String> {
        vec![
            "Solve this step by step: If a train travels 300 miles in 4 hours, what is its average speed?".to_string(),
            "Explain the logical fallacy in this argument: 'All birds can fly. Penguins are birds. Therefore, penguins can fly.'".to_string(),
            "What would happen if gravity suddenly became twice as strong on Earth?".to_string(),
        ]
    }
}