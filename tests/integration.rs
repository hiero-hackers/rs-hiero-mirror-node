use hiero_mirror_node::MirrorNodeClient;

const MAINNET: &str = "https://mainnet.mirrornode.hedera.com";

#[tokio::test]
#[ignore]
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
    assert!(rates.unwrap().current_rate.is_some());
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
async fn test_network_supply() {
    let client = MirrorNodeClient::new(MAINNET);
    let supply = client.network().supply().await.unwrap();
    assert!(supply.is_some());
}

#[tokio::test]
#[ignore]
async fn test_network_stake() {
    let client = MirrorNodeClient::new(MAINNET);
    let stake = client.network().stake().await.unwrap();
    assert!(stake.is_some());
}

#[tokio::test]
#[ignore]
async fn test_token_lookup() {
    let client = MirrorNodeClient::new(MAINNET);
    let token = client.tokens().find_by_id("0.0.1456986").await.unwrap();
    assert!(token.is_some());
    assert_eq!(token.unwrap().token_id.as_deref(), Some("0.0.1456986"));
}

#[tokio::test]
#[ignore]
async fn test_token_balances() {
    let client = MirrorNodeClient::new(MAINNET);
    let page = client.tokens().get_balances("0.0.1456986").await.unwrap();
    assert!(page.size() > 0);
}

#[tokio::test]
#[ignore]
async fn test_nfts_by_type() {
    let client = MirrorNodeClient::new(MAINNET);
    let page = client.nfts().find_by_type("0.0.1270555").await.unwrap();
    assert!(page.size() > 0);
}

#[tokio::test]
#[ignore]
async fn test_topic_lookup() {
    let client = MirrorNodeClient::new(MAINNET);
    let topic = client.topics().find_by_id("0.0.120438").await.unwrap();
    assert!(topic.is_some());
}

#[tokio::test]
#[ignore]
async fn test_topic_messages() {
    let client = MirrorNodeClient::new(MAINNET);
    let page = client.topics().get_messages("0.0.120438").await.unwrap();
    assert!(page.size() > 0);
}

#[tokio::test]
#[ignore]
async fn test_contracts_list() {
    let client = MirrorNodeClient::new(MAINNET);
    let page = client.contracts().find_all().await.unwrap();
    assert!(page.size() > 0);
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
    if page.has_next() {
        let next = page.next().await.unwrap();
        assert!(next.is_some());
    }
}
