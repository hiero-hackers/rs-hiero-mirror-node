use hiero_mirror_node::MirrorNodeClient;

const MAINNET: &str = "https://mainnet.mirrornode.hedera.com";

#[tokio::test]
#[ignore] // requires network
async fn test_account_lookup() {
    let client = MirrorNodeClient::new(MAINNET);
    let account = client.accounts().find_by_id("0.0.2").await.unwrap();
    assert!(account.is_some());
    let info = account.unwrap();
    assert_eq!(info.account_id.as_deref(), Some("0.0.2"));
}

#[tokio::test]
#[ignore]
async fn test_account_not_found() {
    let client = MirrorNodeClient::new(MAINNET);
    let account = client
        .accounts()
        .find_by_id("0.0.99999999999")
        .await
        .unwrap();
    assert!(account.is_none());
}

#[tokio::test]
#[ignore]
async fn test_exchange_rates() {
    let client = MirrorNodeClient::new(MAINNET);
    let rates = client.network().exchange_rates().await.unwrap();
    assert!(rates.is_some());
    let rates = rates.unwrap();
    assert!(rates.current_rate.is_some());
}

#[tokio::test]
#[ignore]
async fn test_network_fees() {
    let client = MirrorNodeClient::new(MAINNET);
    let fees = client.network().fees().await.unwrap();
    assert!(!fees.is_empty());
}

#[tokio::test]
#[ignore]
async fn test_transactions_pagination() {
    let client = MirrorNodeClient::new(MAINNET);
    let page = client
        .transactions()
        .find_by_account("0.0.2")
        .await
        .unwrap();
    assert!(page.size() > 0);
}

#[tokio::test]
#[ignore]
async fn test_network_supply() {
    let client = MirrorNodeClient::new(MAINNET);
    let supply = client.network().supply().await.unwrap();
    assert!(supply.is_some());
}
