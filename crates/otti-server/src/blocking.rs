//! Running blocking store calls on the async runtime.

use std::sync::Arc;

use otti_core::store::{Store, StoreError};

use crate::error::ServerError;

/// Runs one blocking store operation on `tokio::task::spawn_blocking`.
pub async fn run_store_operation<Output, Operation>(
    store: Arc<Store>,
    operation: Operation,
) -> Result<Output, ServerError>
where
    Output: Send + 'static,
    Operation: FnOnce(&Store) -> Result<Output, StoreError> + Send + 'static,
{
    let joined = tokio::task::spawn_blocking(move || operation(store.as_ref())).await;
    match joined {
        Ok(result) => result.map_err(ServerError::from),
        Err(error) => Err(ServerError::BlockingTask(error.to_string())),
    }
}
