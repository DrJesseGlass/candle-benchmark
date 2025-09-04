# candle-benchmarks

Performance benchmarking and analysis tools for Candle inference - compare models, backends, and optimizations.

## Features

**Cross-platform benchmarking** - Native and WASM targets
**Comprehensive metrics** - Tokens/sec, memory usage, timing breakdown
**KV cache comparison** - Test different KV cache implementations
**Sequence length scaling** - Analyze performance across context lengths
**Model comparison** - Compare different models and configurations
**Multiple output formats** - JSON, CSV, and formatted tables

## Quick Start

### Prerequisites

- Rust 1.70+
- Candle repository (cloned locally)

### Installation

```bash
cargo install candle-benchmarks
```

Or build from source:

```bash
git clone https://github.com/yourusername/candle-benchmarks
cd candle-benchmarks
cargo build --release
```

### Basic Usage

```bash
# Run basic inference benchmark
candle-bench --model mistral-7b --test basic

# Compare KV cache implementations
candle-bench --model mistral-7b --test kv-cache --iterations 5

# Test sequence length scaling
candle-bench --model mistral-7b --test sequence-scaling

# Use quantized model
candle-bench --model mistral-7b --quantized --test basic

# Custom prompt and output
candle-bench \
  --model mistral-7b \
  --prompt "Explain quantum computing:" \
  --max-tokens 500 \
  --output json \
  --output-file results.json
```

### Advanced Usage

```bash
# Specify custom Candle path
candle-bench --candle-path /path/to/candle --model mistral-7b

# Multiple iterations with detailed logging
candle-bench \
  --model mistral-7b \
  --test kv-cache \
  --iterations 10 \
  --include-logs \
  --output-file detailed-results.json

# Test with flash attention
candle-bench --model mistral-7b --flash-attn --test basic
```

## Configuration

### Supported Models

- **Mistral**: 7B variants (v0.1, v0.2, instruct)
- **Llama**: 7B variants  
- **Qwen**: 7B variants

### Test Types

1. **basic** - Basic inference performance
2. **kv-cache** - Compare KV cache implementations
3. **sequence-scaling** - Test performance across sequence lengths

### Output Formats

- **table** (default) - Formatted console output
- **json** - Structured JSON results
- **csv** - CSV format for analysis

## Understanding Results

### Key Metrics

- **Tokens/sec**: Primary throughput metric
- **Total time**: End-to-end inference time
- **Prefill time**: Initial context processing time
- **Decode time**: Per-token generation time
- **Memory usage**: RAM/GPU memory consumption

### Example Output

```
📊 Benchmark Results
Timestamp: 2024-01-15T10:30:00Z
System: Linux | AMD Ryzen 7 5800X

┌─────────────┬──────────┬────────────┬──────────┬─────────┬─────────┬─────────┬──────────────┬──────────────┐
│ model       │ test     │ iterations │ mean_tps │ std_tps │ min_tps │ max_tps │ total_tokens │ avg_time_ms  │
├─────────────┼──────────┼────────────┼──────────┼─────────┼─────────┼─────────┼──────────────┼──────────────┤
│ mistral-7b  │ basic    │ 3          │ 23.45    │ 1.23    │ 22.10   │ 24.80   │ 300          │ 12800.50     │
└─────────────┴──────────┴────────────┴──────────┴─────────┴─────────┴─────────┴──────────────┴──────────────┘
```

## Development Status

This is Phase 1 of the implementation, focusing on:

- ✅ Basic benchmark orchestration
- ✅ Output parsing and metrics collection  
- ✅ Multiple output formats
- ⚠️ KV cache implementation switching (requires candle-examples modifications)
- ⚠️ WASM target support (planned)
- ⚠️ Memory profiling (basic implementation)

### Roadmap

**Phase 2**: KV Cache Analysis
- KV cache implementation switching
- Custom vs candle::nn comparison
- Cache efficiency metrics

**Phase 3**: WASM support
- Browser-based benchmarking
- Cross-platform comparison

**Phase 4**: Advanced analysis
- Regression detection
- Performance visualization
- Multi-model comparison reports

## Contributing

Contributions welcome! Please see [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

### Development Setup

```bash
git clone https://github.com/yourusername/candle-benchmarks
cd candle-benchmarks

# Run tests
cargo test

# Run example benchmark
cargo run --bin candle-bench -- --model mistral-7b --test basic
```

## License

Licensed under either of Apache License, Version 2.0 or MIT license at your option.

## Acknowledgments

- [Candle](https://github.com/huggingface/candle) - The ML framework this tool benchmarks
- The Hugging Face team for creating such an excellent Rust ML ecosystem