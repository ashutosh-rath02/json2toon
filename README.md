# json2toon_rs

[![Crates.io](https://img.shields.io/crates/v/json2toon_rs.svg)](https://crates.io/crates/json2toon_rs)
[![Documentation](https://docs.rs/json2toon_rs/badge.svg)](https://docs.rs/json2toon_rs)
[![CI](https://github.com/anperrone/json2toon_rs/workflows/CI/badge.svg)](https://github.com/anperrone/json2toon_rs/actions)
[![codecov](https://codecov.io/gh/anperrone/json2toon_rs/graph/badge.svg?token=BDVVEVT65P)](https://codecov.io/gh/anperrone/json2toon_rs)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

Fast, optimized JSON to TOON format converter with a modern web UI, based on the [TOON v2.0 specification](https://github.com/toon-format/spec/blob/main/SPEC.md).

## What is TOON?

TOON (Token-Oriented Object Notation) is a line-oriented, indentation-based text format that encodes JSON data with explicit structure and minimal quoting. It's particularly efficient for:

- Arrays of uniform objects (tabular data)
- Deterministic, human-readable representations
- LLM prompts and structured data interchange
- Configuration files with nested structures

## Features

### Library Features

- ✅ **Fully spec-compliant** with TOON v2.0
- ↔️ **Bidirectional conversion** - encode JSON to TOON and decode back
- 🚀 **Optimized** for performance with minimal allocations
- 📦 **Zero unsafe code** - fully safe Rust
- ✨ **Robust Error Handling** - provides detailed, structured errors for easier debugging
- 🎯 **Automatic format detection** - tabular vs expanded arrays
- 🔧 **Configurable** delimiters (comma, tab, pipe)
- ⚙️ **Strict mode** - optional validation of structure and counts
- 🧪 **Comprehensive tests** covering all spec requirements
- 📖 **Well-documented** with inline comments

### Web Application Features

- 🌐 **Modern Web UI** - Beautiful, responsive interface for JSON ↔ TOON conversion
- 🔢 **Token Counting** - Real-time token estimation similar to OpenAI's tokenizer
- 📊 **Compression Metrics** - See how much TOON reduces token count compared to JSON
- ⚡ **Real-time Updates** - Token counts update as you type
- 🎨 **Professional Design** - Clean, minimal interface
- 🔄 **Bidirectional** - Convert both ways seamlessly

## Quick Start

### Web Application (Recommended)

The easiest way to use json2toon_rs is through the web interface:

```bash
# Clone the repository
git clone https://github.com/anperrone/json2toon_rs.git
cd json2toon_rs

# Run the web server
cargo run
```

Then open [http://localhost:3000](http://localhost:3000) in your browser.

The web UI provides:

- Interactive JSON and TOON editors
- Real-time token counting
- Compression statistics
- Format options (indent, delimiter, strict mode)
- Error handling with helpful messages

### Library Usage

Add to your `Cargo.toml`:

```toml
[dependencies]
json2toon_rs = "0.2.0"
```

#### Encoding (JSON → TOON)

```rust
use json2toon_rs::{encode, EncoderOptions};
use serde_json::json;

fn main() {
    let data = json!({
        "users": [
            {"id": 1, "name": "Alice", "active": true},
            {"id": 2, "name": "Bob", "active": false}
        ]
    });

    let toon = encode(&data, &EncoderOptions::default());
    println!("{}", toon);
}
```

Output:

```
users[2]{id,name,active}:
  1,Alice,true
  2,Bob,false
```

#### Decoding (TOON → JSON)

```rust
use json2toon_rs::{decode, DecoderOptions, DecodeError};

fn main() {
    let toon = "users[2]{id,name,active}:\n  1,Alice,true\n  2,Bob,false";

    let json = decode(toon, &DecoderOptions::default()).unwrap();
    println!("{}", serde_json::to_string_pretty(&json).unwrap());

    // Example of error handling
    let invalid_toon = "tags[2]: one,two,three";
    let result = decode(invalid_toon, &DecoderOptions::default());
    assert!(matches!(result, Err(DecodeError::ArrayLengthMismatch { .. })));
}
```

#### Round-Trip

```rust
use json2toon_rs::{encode, decode, EncoderOptions, DecoderOptions};
use serde_json::json;

fn main() {
    let original = json!({"name": "Alice", "age": 30});

    // Encode to TOON
    let toon = encode(&original, &EncoderOptions::default());

    // Decode back to JSON
    let decoded = decode(&toon, &DecoderOptions::default()).unwrap();

    assert_eq!(original, decoded); // Perfect round-trip!
}
```

## Examples

### Simple Object

```rust
let data = json!({
    "name": "Alice",
    "age": 30,
    "active": true
});
```

TOON output:

```
name: Alice
age: 30
active: true
```

### Nested Objects

```rust
let data = json!({
    "user": {
        "id": 123,
        "name": "Bob"
    }
});
```

TOON output:

```
user:
  id: 123
  name: Bob
```

### Primitive Arrays

```rust
let data = json!({
    "tags": ["admin", "user", "dev"]
});
```

TOON output:

```
tags[3]: admin,user,dev
```

### Tabular Arrays

Arrays of uniform objects with primitive values are automatically formatted as tables:

```rust
let data = json!({
    "items": [
        {"sku": "A1", "qty": 2, "price": 9.99},
        {"sku": "B2", "qty": 1, "price": 14.50}
    ]
});
```

TOON output:

```
items[2]{sku,qty,price}:
  A1,2,9.99
  B2,1,14.5
```

### Mixed Arrays

Arrays with non-uniform content use expanded list format:

```rust
let data = json!({
    "items": [
        42,
        "text",
        {"key": "value"}
    ]
});
```

TOON output:

```
items[3]:
  - 42
  - text
  - key: value
```

### Custom Delimiters

```rust
use json2toon_rs::{encode, Delimiter, EncoderOptions};

let options = EncoderOptions {
    indent: 2,
    delimiter: Delimiter::Tab,
};

let data = json!({
    "items": [
        {"id": 1, "name": "A"},
        {"id": 2, "name": "B"}
    ]
});

let toon = encode(&data, &options);
```

TOON output (with tabs):

```
items[2	]{id	name}:
  1	A
  2	B
```

## Configuration Options

### Encoder Options

```rust
pub struct EncoderOptions {
    /// Spaces per indentation level (default: 2)
    pub indent: usize,

    /// Document-wide delimiter (default: Comma)
    pub delimiter: Delimiter,
}

pub enum Delimiter {
    Comma,  // Default
    Tab,    // \t
    Pipe,   // |
}
```

### Decoder Options

```rust
pub struct DecoderOptions {
    /// Spaces per indentation level (default: 2)
    pub indent: usize,

    /// Strict mode - enforces counts, indentation, delimiter consistency (default: true)
    pub strict: bool,
}
```

In strict mode, the decoder will:

- Enforce exact indentation multiples
- Validate array/row counts match declared lengths
- Reject invalid escape sequences
- Check delimiter consistency

## Token Counting

The web application includes token counting functionality similar to OpenAI's tokenizer:

- **Real-time counting**: Token counts update as you type
- **Compression metrics**: See percentage reduction when converting JSON to TOON
- **Accurate estimation**: Uses algorithms that approximate OpenAI's `cl100k_base` encoding
- **Server-side validation**: Token counts are calculated server-side for accuracy

Token counting helps you understand:

- How many tokens your JSON data uses
- How much TOON format reduces token count
- Compression efficiency for LLM prompts

## Web Server API

The web server exposes REST API endpoints:

### Encode JSON to TOON

```bash
POST /api/encode
Content-Type: application/json

{
  "json": { "name": "Alice", "age": 30 },
  "options": {
    "indent": 2,
    "delimiter": "comma"
  }
}
```

Response:

```json
{
  "toon": "name: Alice\nage: 30",
  "json_tokens": 12,
  "toon_tokens": 8
}
```

### Decode TOON to JSON

```bash
POST /api/decode
Content-Type: application/json

{
  "toon": "name: Alice\nage: 30",
  "options": {
    "indent": 2,
    "strict": true
  }
}
```

Response:

```json
{
  "json": { "name": "Alice", "age": 30 },
  "json_tokens": 12,
  "toon_tokens": 8
}
```

### Count Tokens

```bash
POST /api/count-tokens
Content-Type: application/json

{
  "text": "Hello, world!"
}
```

Response:

```json
{
  "tokens": 3
}
```

## Development

### Running Locally

```bash
# Run the web server
cargo run

# Run tests
cargo test

# Run examples
cargo run --example basic
cargo run --example decode
cargo run --example roundtrip
```

### Building

```bash
# Debug build
cargo build

# Release build
cargo build --release
```

## Deployment

### GitHub Pages

The project includes a GitHub Actions workflow for automatic deployment to GitHub Pages:

1. Enable GitHub Pages in your repository settings (Source: GitHub Actions)
2. Push to the `main` branch
3. The workflow will automatically deploy the static frontend

**Note**: GitHub Pages only serves static files. You'll need to deploy the backend separately (see below).

### Backend Deployment

The Rust backend can be deployed to various platforms:

#### Railway

1. Connect your GitHub repository to [Railway](https://railway.app)
2. Railway will auto-detect Rust and deploy
3. Set the public domain
4. Update `API_BASE_URL` in your frontend config

#### Fly.io

```bash
fly launch
fly deploy
```

#### Render

1. Create a new Web Service on [Render](https://render.com)
2. Connect your GitHub repository
3. Set build command: `cargo build --release`
4. Set start command: `./target/release/json2toon_rs`

### Configuring API URL

If your backend is hosted separately, create `static/config.js`:

```javascript
window.API_BASE_URL = "https://your-backend-url.com";
```

This file is gitignored, so each deployment can have its own configuration.

## Spec Compliance

This implementation follows the TOON v2.0 specification:

- ✅ Canonical number formatting (no exponents, no trailing zeros)
- ✅ Deterministic quoting rules
- ✅ Escape sequences: `\\`, `\"`, `\n`, `\r`, `\t`
- ✅ Tabular array detection
- ✅ Delimiter-aware quoting
- ✅ Object key preservation order
- ✅ UTF-8 support with Unicode and emoji
- ✅ Empty object/array handling
- ✅ Nested structure support

## Testing

Run the test suite:

```bash
cargo test
```

Run examples:

```bash
# Encoding examples
cargo run --example basic

# Decoding examples
cargo run --example decode

# Round-trip examples (encode + decode)
cargo run --example roundtrip
```

## Decoder Features

The decoder implements the complete TOON v2.0 specification:

- **Line-based parsing** with depth tracking
- **Array header parsing** with delimiter detection (`[N]`, `[N	]`, `[N|]`)
- **Tabular format** decoding with field mapping
- **Expanded list format** for mixed arrays
- **Object nesting** with proper depth handling
- **String unescaping** with only valid escapes (`\\`, `\"`, `\n`, `\r`, `\t`)
- **Type inference** (strings, numbers, booleans, null)
- **Quoted string handling** with escape sequence validation
- **Strict mode validation** (optional)
  - Indentation must be exact multiples
  - Array/row counts must match declared lengths
  - Invalid escapes are rejected

## Project Structure

```
json2toon_rs/
├── src/
│   ├── lib.rs          # Library entry point
│   ├── encoder.rs      # JSON → TOON encoding
│   ├── decoder.rs      # TOON → JSON decoding
│   ├── common.rs       # Shared types and utilities
│   ├── error.rs        # Error types
│   └── main.rs         # Web server application
├── static/
│   ├── index.html      # Web UI
│   └── config.js.example  # API configuration example
├── examples/           # Example programs
├── tests/              # Integration tests
└── benches/            # Benchmark tests
```

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Acknowledgments

- Based on the [TOON v2.0 specification](https://github.com/toon-format/spec/blob/main/SPEC.md)
- Built with [serde](https://serde.rs/) and [serde_json](https://github.com/serde-rs/json)
- Web server powered by [Axum](https://github.com/tokio-rs/axum)

## References

- [TOON Specification v2.0](https://github.com/toon-format/spec/blob/main/SPEC.md)
- [TOON Format Organization](https://github.com/toon-format)

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.
