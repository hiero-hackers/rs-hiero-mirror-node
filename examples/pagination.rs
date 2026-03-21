//! Iterate through paginated transaction results.

use hiero_mirror_node::MirrorNodeClient;

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let client = MirrorNodeClient::new("https://mainnet.mirrornode.hedera.com");

    let mut page = client.transactions().find_by_account("0.0.2").await?;
    println!("page {}: {} items", page.page_index(), page.size());

    while page.has_next() {
        page = match page.next().await? {
            Some(next) => next,
            None => break,
        };
        println!("page {}: {} items", page.page_index(), page.size());

        if page.page_index() >= 3 {
            break;
        }
    }

    Ok(())
}
