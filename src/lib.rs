//! Rust client for the Hiero Mirror Node REST API.
//!
//! Provides typed access to accounts, tokens, NFTs, transactions, topics,
//! contracts, and network data exposed by the mirror node.
//!
//! # Usage
//!
//! ```no_run
//! # async fn example() -> hiero_mirror_node::Result<()> {
//! use hiero_mirror_node::MirrorNodeClient;
//!
//! let client = MirrorNodeClient::new("https://mainnet.mirrornode.hedera.com");
//!
//! if let Some(account) = client.accounts().find_by_id("0.0.2").await? {
//!     println!("balance: {} tinybars", account.balance());
//! }
//! # Ok(())
//! # }
//! ```

mod api;
mod models;

pub mod client;
pub mod error;
pub mod id;
pub mod page;

pub use client::MirrorNodeClient;
pub use error::{MirrorNodeError, Result};
pub use id::{AccountId, ContractId, EntityId, TokenId, TopicId};
pub use models::common::{Key, TimestampRange};
pub use page::Page;

pub use models::account::AccountInfo;
pub use models::balance::TokenDistributionBalance;
pub use models::contract::Contract;
pub use models::fees::{CustomFees, FixedFee, FractionalFee, RoyaltyFee};
pub use models::network::{ExchangeRate, ExchangeRates, NetworkFee, NetworkStake, NetworkSupply};
pub use models::nft::Nft;
pub use models::token::{TokenInfo, TokenRelationship};
pub use models::topic::{Topic, TopicMessage};
pub use models::transaction::{
    NftTransferJson, StakingRewardTransfer, TokenTransferJson, TransactionInfo, TransferJson,
};
