//! Application directory lookup.

mod common;

use std::ffi::OsStr;

use common::constant::*;
use otti_api::get_app_directories;

#[test]
fn app_directories_use_the_requested_app_name() {
    let directories = get_app_directories(APP_DIRECTORY_TEST_NAME).expect("app directories");
    assert_eq!(
        directories.config_dir.file_name(),
        Some(OsStr::new(APP_DIRECTORY_TEST_NAME))
    );
    assert_eq!(
        directories
            .state_dir
            .as_deref()
            .and_then(|path| path.file_name()),
        Some(OsStr::new(APP_DIRECTORY_TEST_NAME))
    );
}
