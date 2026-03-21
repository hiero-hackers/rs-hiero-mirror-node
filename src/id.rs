//! Hiero entity identifiers in `shard.realm.num` format.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::error::MirrorNodeError;

/// A Hiero entity identifier composed of `shard.realm.num`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EntityId {
    /// Network shard number.
    pub shard: u64,
    /// Network realm number.
    pub realm: u64,
    /// Entity number within the realm.
    pub num: u64,
}

impl EntityId {
    /// Create a new entity ID.
    pub fn new(shard: u64, realm: u64, num: u64) -> Self {
        Self { shard, realm, num }
    }
}

impl fmt::Display for EntityId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.shard, self.realm, self.num)
    }
}

impl FromStr for EntityId {
    type Err = MirrorNodeError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.split('.').collect();
        if parts.len() != 3 {
            return Err(MirrorNodeError::InvalidId(s.to_string()));
        }
        let shard = parts[0]
            .parse::<u64>()
            .map_err(|_| MirrorNodeError::InvalidId(s.to_string()))?;
        let realm = parts[1]
            .parse::<u64>()
            .map_err(|_| MirrorNodeError::InvalidId(s.to_string()))?;
        let num = parts[2]
            .parse::<u64>()
            .map_err(|_| MirrorNodeError::InvalidId(s.to_string()))?;
        Ok(Self { shard, realm, num })
    }
}

impl Serialize for EntityId {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for EntityId {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        EntityId::from_str(&s).map_err(serde::de::Error::custom)
    }
}

macro_rules! typed_id {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub EntityId);

        impl $name {
            /// Create a new typed ID.
            pub fn new(shard: u64, realm: u64, num: u64) -> Self {
                Self(EntityId::new(shard, realm, num))
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(f)
            }
        }

        impl FromStr for $name {
            type Err = MirrorNodeError;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                Ok(Self(EntityId::from_str(s)?))
            }
        }

        impl From<EntityId> for $name {
            fn from(id: EntityId) -> Self {
                Self(id)
            }
        }
    };
}

typed_id!(
    /// A Hiero account identifier.
    AccountId
);
typed_id!(
    /// A Hiero token identifier.
    TokenId
);
typed_id!(
    /// A Hiero consensus topic identifier.
    TopicId
);
typed_id!(
    /// A Hiero smart contract identifier.
    ContractId
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_valid_entity_id() {
        let id: EntityId = "0.0.1234".parse().unwrap();
        assert_eq!(id.shard, 0);
        assert_eq!(id.realm, 0);
        assert_eq!(id.num, 1234);
    }

    #[test]
    fn display_entity_id() {
        let id = EntityId::new(0, 0, 5678);
        assert_eq!(id.to_string(), "0.0.5678");
    }

    #[test]
    fn roundtrip_entity_id() {
        let id = EntityId::new(1, 2, 3);
        let s = id.to_string();
        let parsed: EntityId = s.parse().unwrap();
        assert_eq!(id, parsed);
    }

    #[test]
    fn invalid_entity_id() {
        assert!("0.0".parse::<EntityId>().is_err());
        assert!("0.0.abc".parse::<EntityId>().is_err());
        assert!("0.0.1.2".parse::<EntityId>().is_err());
        assert!("".parse::<EntityId>().is_err());
    }

    #[test]
    fn serde_roundtrip() {
        let id = EntityId::new(0, 0, 42);
        let json = serde_json::to_string(&id).unwrap();
        assert_eq!(json, "\"0.0.42\"");
        let parsed: EntityId = serde_json::from_str(&json).unwrap();
        assert_eq!(id, parsed);
    }

    #[test]
    fn typed_id_parse() {
        let account: AccountId = "0.0.100".parse().unwrap();
        assert_eq!(account.0.num, 100);
        assert_eq!(account.to_string(), "0.0.100");
    }
}
