//! Basic usage: look up an account and query exchange rates.

use hiero_mirror_node::MirrorNodeClient;

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let client = MirrorNodeClient::new("https://mainnet.mirrornode.hedera.com");

    let account = client.accounts().find_by_id("0.0.2").await?;
    println!("{account:#?}");

    let rates = client.network().exchange_rates().await?;
    println!("{rates:#?}");

    Ok(())
}
