# ExecuteSkip

A Python module written in Rust providing two decorators for handling function failures.

## Installation

Build from source:
```bash
cargo build --release --target x86_64-pc-windows-gnu
```

Copy `target/x86_64-pc-windows-gnu/release/execute_skip.dll` to `execute_skip.pyd` and place it in your Python path.

## Usage

```python
from execute_skip import retry, skip
```

### `@retry(n)`

Retries the function up to `n` times if it raises an `Exception`.

```python
@retry(3)
def flaky_api_call():
    response = requests.get("https://api.example.com")
    response.raise_for_status()
    return response.json()
```

- Retries on any `Exception` (not `BaseException` like `KeyboardInterrupt`)
- Re-raises the last exception if all retries are exhausted
- Supports `*args` and `**kwargs`

### `@skip`

Returns `None` if the function raises an `Exception`, otherwise returns the result.

```python
@skip
def optional_enrichment(data):
    return enrich_with_external_service(data)

result = optional_enrichment(data)  # None if enrichment fails
```

- Catches any `Exception` and returns `None`
- Returns the function's return value on success
- Supports `*args` and `**kwargs`

## Requirements

- Python 3.8+
- Rust 1.70+ (for building)

## License

MIT