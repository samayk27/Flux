# Flux

BPE tokenization at Rust speed.

## What is Flux?

Flux is a fast Byte Pair Encoding (BPE) tokenizer written from scratch in Rust. It can be used as a CLI tool or as a library in your Rust projects.

BPE is the tokenization algorithm behind GPT, LLaMA, and most modern large language models — converting raw text into token IDs before it ever reaches a model. Flux implements this from the ground up, with no ML framework dependencies.

## How it works

1. Train a BPE vocabulary from a text corpus — finds the most frequent byte pairs and merges them iteratively
2. Encode text into token IDs using the learned vocabulary
3. Decode token IDs back into the original text

## Features

- BPE training from scratch — no pretrained vocabulary required
- Encode and decode text
- Save and load vocabularies
- Use as a CLI tool or a Rust library
- No ML framework dependencies — pure Rust

## Why?

Most developers use tokenizers as a black box. Flux is an attempt to understand exactly what happens to text before it reaches a language model — and to do it fast.

> "What I cannot create, I do not understand." — Richard Feynman

## Benchmarks

Benchmarked against tiktoken and HuggingFace tokenizers on a 10MB text corpus.

| Tokenizer | Encode (MB/s) | Train (MB/s) |
|---|---|---|
| tiktoken (Python) | - | - |
| HuggingFace tokenizers (Rust) | - | - |
| Flux (Rust) | - | - |

*Benchmarks to be filled in once implementation is complete.*

## Installation

### As a CLI tool

```bash
git clone https://github.com/yourusername/flux.git
cd flux
cargo build --release
```

### As a library

Add to your `Cargo.toml`:

```toml
[dependencies]
flux = { git = "https://github.com/yourusername/flux" }
```

## Usage

### CLI

```bash
# Train a vocabulary from a corpus
flux train --input corpus.txt --vocab-size 8000 --output vocab.json

# Encode text
flux encode --vocab vocab.json --input "hello world"

# Decode token IDs
flux decode --vocab vocab.json --input "101 202 303"

# Encode a file
flux encode --vocab vocab.json --file document.txt --output tokens.txt
```

### Library

```rust
use flux::{BPE, Tokenizer};

fn main() {
    // Train
    let tokenizer = BPE::train("corpus.txt", 8000);
    tokenizer.save("vocab.json");

    // Encode
    let tokens = tokenizer.encode("hello world");
    println!("{:?}", tokens);

    // Decode
    let text = tokenizer.decode(&tokens);
    println!("{}", text);
}
```

## Requirements

- Rust 1.70+

## Project Structure

```
flux/
├── src/
│   ├── main.rs         # CLI entry point
│   ├── lib.rs          # Library entry point
│   ├── bpe.rs          # Core BPE algorithm
│   ├── vocab.rs        # Vocabulary management
│   ├── encode.rs       # Encoding logic
│   └── decode.rs       # Decoding logic
├── benches/
│   └── benchmark.rs    # Benchmarks vs tiktoken and HuggingFace
├── Cargo.toml
└── README.md
```

## License

MIT
