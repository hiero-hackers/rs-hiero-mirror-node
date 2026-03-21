use hiero_mirror_node::MirrorNodeClient;

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let client = MirrorNodeClient::new("https://mainnet.mirrornode.hedera.com");

    // Look up an account
    if let Some(account) = client.accounts().find_by_id("0.0.2").await? {
        println!("Account: {:?}", account.account_id);
        println!("Balance: {} tinybars", account.balance());
        println!("EVM address: {:?}", account.evm_address);
    }

    // Query exchange rates
    if let Some(rates) = client.network().exchange_rates().await? {
        if let Some(current) = &rates.current_rate {
            println!(
                "Exchange rate: {} cents = {} hbar",
                current.cent_equivalent.unwrap_or(0),
                current.hbar_equivalent.unwrap_or(0)
            );
        }
    }

    // Paginate through transactions
    let page = client.transactions().find_by_account("0.0.2").await?;
    println!("Page 0: {} transactions", page.size());
    if page.has_next() {
        if let Some(next) = page.next().await? {
            println!("Page 1: {} transactions", next.size());
        }
    }

    Ok(())
}
