//! Timestamp arithmetic shared by changes and token expiry.

mod common;

use common::constant::*;
use otti_api::Timestamp;

#[test]
fn add_seconds_moves_timestamp_forward() {
    let epoch = Timestamp(time::OffsetDateTime::UNIX_EPOCH);
    assert_eq!(epoch.add_seconds(0), epoch);
    let expected = Timestamp(
        time::OffsetDateTime::from_unix_timestamp(i64::from(TIMESTAMP_ADD_SECONDS))
            .expect("valid expected timestamp"),
    );
    assert_eq!(epoch.add_seconds(TIMESTAMP_ADD_SECONDS), expected);
}
