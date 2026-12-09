//! Storage errors.

/// Error returned by the storage adapters.
#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    /// A filesystem operation failed.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    /// The redb database could not be opened or created.
    #[error("database error: {0}")]
    Database(#[from] redb::DatabaseError),
    /// A redb transaction failed.
    #[error("transaction error: {0}")]
    Transaction(#[from] redb::TransactionError),
    /// A redb table operation failed.
    #[error("table error: {0}")]
    Table(#[from] redb::TableError),
    /// A redb commit failed.
    #[error("commit error: {0}")]
    Commit(#[from] redb::CommitError),
    /// A redb storage operation failed.
    #[error("redb storage error: {0}")]
    Redb(#[from] redb::StorageError),
    /// A stored value could not be encoded or decoded.
    #[error("serialization error: {0}")]
    Serde(#[from] serde_json::Error),
    /// Stored data is inconsistent.
    #[error("invalid stored data: {reason}")]
    InvalidData {
        /// Human-readable reason.
        reason: String,
    },
}

impl StorageError {
    /// Creates an invalid-data error.
    pub fn invalid_data(reason: impl Into<String>) -> Self {
        Self::InvalidData {
            reason: reason.into(),
        }
    }
}

impl From<StorageError> for hostmetrics_auth::StoreError {
    fn from(error: StorageError) -> Self {
        hostmetrics_auth::StoreError::backend(error)
    }
}
