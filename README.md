# hiero-mirror-node

Rust client for the [Hiero Mirror Node REST API](https://docs.hedera.com/hedera/sdks-and-apis/rest-api).

## Usage

```rust
use hiero_mirror_node::MirrorNodeClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = MirrorNodeClient::new("https://mainnet.mirrornode.hedera.com");

    let account = client.accounts().find_by_id("0.0.2").await?;
    println!("{account:#?}");

    Ok(())
}
```

## Running examples

```sh
cargo run --example basic
cargo run --example pagination
cargo run --example tokens
```

## Running tests

```sh
cargo test                  # unit tests
cargo test -- --ignored     # integration tests (requires network)
```

## License

Apache-2.0
