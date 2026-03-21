//! Query token info and NFTs.

use hiero_mirror_node::MirrorNodeClient;

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let client = MirrorNodeClient::new("https://mainnet.mirrornode.hedera.com");

    // Look up a token
    let token = client.tokens().find_by_id("0.0.1456986").await?;
    println!("{token:#?}");

    // List token balance holders
    let balances = client.tokens().get_balances("0.0.1456986").await?;
    for entry in balances.data() {
        println!("{entry:#?}");
    }

    Ok(())
}
