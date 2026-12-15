//! Blocking store helper runs operations off the async runtime.

use std::sync::Arc;

use otti_core::store::{Store, StoreError};
use otti_server::blocking::run_store_operation;
use otti_server::error::ServerError;

#[tokio::test]
async fn store_operation_returns_output() {
    let store = Arc::new(Store::open_in_memory().expect("open in-memory store"));
    let inputs = run_store_operation(store, |store| store.load())
        .await
        .expect("load inputs");
    assert!(inputs.reports.is_empty());
    assert!(inputs.links.is_empty());
}

#[tokio::test]
async fn store_operation_maps_store_error() {
    let store = Arc::new(Store::open_in_memory().expect("open in-memory store"));
    let result = run_store_operation(store, |_| Err::<(), StoreError>(StoreError::Poisoned)).await;
    assert!(matches!(
        result,
        Err(ServerError::Store(StoreError::Poisoned))
    ));
}
